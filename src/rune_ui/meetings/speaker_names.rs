//! Per-transcript editor. An answer only fills empty drafts, never the store.
use super::*;
use crate::app_settings::MeetingSummaries;
use crate::meeting::SpeakerName;
use crate::meeting::speaker_names::{self as names, Snapshot, Suggestion};
use crate::rune_ui::controls::button_enabled;
use std::sync::{Arc, mpsc};

pub(in crate::rune_ui) struct Editor {
    id: String,
    snapshot: Arc<Snapshot>,
    fields: Vec<TextEdit>,
    suggestions: Vec<Suggestion>,
    pending: Option<mpsc::Receiver<Reply>>,
    saving: bool,
    message: Option<&'static str>,
}

enum Reply {
    Suggestions(Vec<Suggestion>),
    Saved,
    Failed,
}

fn snapshot(meeting: &Meeting) -> Option<&Arc<Snapshot>> {
    match &meeting.transcript {
        Transcript::Loaded { names, .. } => names.as_ref(),
        _ => None,
    }
}

pub(super) fn offered(ui: &Ui, meeting: &Meeting) -> bool {
    crate::labs::Feature::SuggestSpeakerNames.on(&ui.settings)
        && meeting.status == Status::Complete
        && !meeting.notes_running
        && !matches!(
            meeting.again,
            Some(crate::meeting::retranscribe::Progress::Running { .. })
        )
        && snapshot(meeting).is_some()
}

pub(super) fn open(ui: &mut Ui, id: &str) {
    let Some(meeting) = ui.meetings.meeting(id).filter(|m| offered(ui, m)) else {
        return;
    };
    let Some(snapshot) = snapshot(meeting).cloned() else {
        return;
    };
    ui.meetings.tagging = None;
    ui.meetings.again = None;
    ui.meetings.names = Some(Editor {
        id: id.to_string(),
        fields: snapshot
            .voices
            .iter()
            .map(|v| TextEdit::new(v.name.as_ref().map_or("", SpeakerName::as_str)))
            .collect(),
        snapshot,
        suggestions: Vec::new(),
        pending: None,
        saving: false,
        message: None,
    });
}

pub(super) fn close(ui: &mut Ui) {
    if !ui.meetings.names.as_ref().is_some_and(|e| e.saving) {
        ui.meetings.names = None;
    }
}

impl Editor {
    fn values(&self) -> Option<Vec<Option<SpeakerName>>> {
        self.fields
            .iter()
            .map(|field| {
                let value = field.text.trim();
                if value.is_empty() {
                    Some(None)
                } else {
                    SpeakerName::parse(value)
                        .filter(|name| name.as_str() == value)
                        .map(Some)
                }
            })
            .collect()
    }

    fn fill(&mut self, suggestions: Vec<Suggestion>) {
        let mut added = false;
        for s in suggestions {
            if let Some(i) = self
                .snapshot
                .voices
                .iter()
                .position(|v| v.number == s.number && v.name.is_none())
                && self.fields[i].text.trim().is_empty()
            {
                self.fields[i] = TextEdit::new(s.name.as_str());
                self.suggestions.retain(|old| old.number != s.number);
                self.suggestions.push(s);
                added = true;
            }
        }
        self.message = (!added).then(|| tr("No names found"));
    }
}

fn request(ui: &mut Ui, save: bool) {
    if !crate::labs::Feature::SuggestSpeakerNames.on(&ui.settings) {
        return;
    }
    let selected = ui.settings.meetings.summaries;
    let model = ui.settings.meetings.opencode_model.clone();
    let Some(editor) = &mut ui.meetings.names else {
        return;
    };
    if editor.pending.is_some() {
        return;
    }
    let Some(values) = editor.values() else {
        return;
    };
    if ui.host.is_fixture() {
        if save {
            ui.meetings.names = None;
        } else {
            editor.fill(fixture_suggestions());
        }
        return;
    }
    if !names::enabled() {
        return;
    }
    let (tx, rx) = mpsc::sync_channel(1);
    let snapshot = editor.snapshot.clone();
    let id = editor.id.clone();
    let wake = ui.modes.waker.clone();
    editor.saving = save;
    editor.message = None;
    editor.pending = Some(rx);
    if std::thread::Builder::new()
        .name("meeting-speaker-names".into())
        .spawn(move || {
            let outcome = if save {
                snapshot.save(&id, &values).map(|()| Reply::Saved)
            } else {
                snapshot
                    .suggest(&id, selected, model.as_deref())
                    .map(Reply::Suggestions)
            };
            let _ = tx.send(outcome.unwrap_or(Reply::Failed));
            if let Some(wake) = wake {
                wake();
            }
        })
        .is_err()
    {
        editor.saving = false;
        editor.pending = None;
        editor.message = Some(tr("Meeting could not be updated."));
    }
}

pub(super) fn poll(ui: &mut Ui) -> bool {
    let Some(editor) = ui.meetings.names.as_ref() else {
        return false;
    };
    if !editor.saving
        && (!crate::labs::Feature::SuggestSpeakerNames.on(&ui.settings)
            || ui.meetings.meeting(&editor.id).and_then(snapshot) != Some(&editor.snapshot))
    {
        ui.meetings.names = None;
        return true;
    }
    let Some(editor) = &mut ui.meetings.names else {
        return false;
    };
    let Some(pending) = &editor.pending else {
        return false;
    };
    let answer = match pending.try_recv() {
        Err(mpsc::TryRecvError::Empty) => return false,
        Err(mpsc::TryRecvError::Disconnected) => Reply::Failed,
        Ok(reply) => reply,
    };
    editor.pending = None;
    match answer {
        Reply::Saved => ui.meetings.names = None,
        Reply::Suggestions(suggestions) => editor.fill(suggestions),
        Reply::Failed => {
            editor.message = Some(if editor.saving {
                tr("Meeting could not be updated.")
            } else {
                tr("Could not suggest names")
            });
            editor.saving = false;
        }
    }
    true
}

pub(super) fn panel(ui: &Ui, p: Paint, meeting: &Meeting) -> Option<El> {
    let editor = ui.meetings.names.as_ref().filter(|e| e.id == meeting.id)?;
    let busy = editor.pending.is_some();
    let values = editor.values();
    let changed = values.as_ref().is_some_and(|values| {
        values
            .iter()
            .ne(editor.snapshot.voices.iter().map(|v| &v.name))
    });
    let hint = |key: &str, label: &str| {
        text(label)
            .key(key)
            .font(p.description())
            .color(p.muted())
            .wrap()
    };
    let mut body = col()
        .key("names-body")
        .gap(12.0)
        .pt(4.0)
        .pb(16.0)
        .child(ld::card_title(p, shown_title(meeting)))
        .child(hint(
            "names-hint",
            tr("Review names before saving. Clear a field to keep the number."),
        ));
    let mut speakers = col().key("names-rows").gap(8.0);
    for (i, (v, field)) in editor
        .snapshot
        .voices
        .iter()
        .zip(&editor.fields)
        .enumerate()
    {
        let label = tr_fill("Speaker {}", &v.number.to_string());
        let input = row()
            .key(format!("names-input-{i}"))
            .center_y()
            .gap(8.0)
            .child(
                body_heading(p, &format!("names-label-{i}"), &label)
                    .w(METRICS.fact_label_w)
                    .wrap(),
            )
            .child(
                TextInput::new(field)
                    .label(&label)
                    .width(Some(180.0))
                    .height(24.0)
                    .disabled(editor.saving)
                    .on_edit_opt(move |ui: &mut Ui| ui.meetings.names.as_mut()?.fields.get_mut(i))
                    .build(p.k)
                    .shrink()
                    .min_w(0.0)
                    .key(format!("names-field-{i}")),
            );
        let mut group = col().key(format!("names-row-{i}")).gap(2.0).child(input);
        if let Some(s) = editor
            .suggestions
            .iter()
            .find(|s| s.number == v.number && field.text == s.name.as_str())
        {
            group = group.child(hint(&format!("names-evidence-{i}"), &s.evidence));
        }
        speakers = speakers.child(group);
    }
    body = body.child(speakers);
    if let Some(message) = editor.message {
        body = body.child(hint("names-feedback", message));
    }
    if values.is_none() {
        body = body.child(hint("names-invalid", tr("Enter a valid name")));
    }
    let selected = ui.settings.meetings.summaries;
    let can_suggest = editor
        .snapshot
        .voices
        .iter()
        .zip(&editor.fields)
        .any(|(v, f)| v.name.is_none() && f.text.trim().is_empty());
    if (can_suggest || busy) && !editor.saving {
        let selected = match selected {
            MeetingSummaries::Mac if !apple_intelligence_here(ui) => MeetingSummaries::Off,
            MeetingSummaries::OpenCode
                if crate::policy::Policy::current()
                    .locks(crate::policy::Lock::OpenCodeProcessing) =>
            {
                MeetingSummaries::Off
            }
            other => other,
        };
        let label = match selected {
            MeetingSummaries::OpenCode => tr("Sends transcript excerpts to your OpenCode model"),
            MeetingSummaries::Mac => tr("Uses Apple Intelligence on this Mac"),
            MeetingSummaries::Off => {
                tr("Choose a summary model in Meeting settings for suggestions")
            }
        };
        let mut block = col()
            .key("names-provider")
            .gap(8.0)
            .child(hint("names-privacy", label));
        if selected != MeetingSummaries::Off {
            block = block.child(row().key("names-suggest-row").child(button_enabled(
                p,
                "names-suggest",
                if busy {
                    tr("Working…")
                } else {
                    tr("Suggest names")
                },
                ButtonKind::Secondary,
                !busy && values.is_some(),
                |ui, _| request(ui, false),
            )));
        }
        body = body.child(block);
    }
    body = body
        .child(body_heading(p, "names-transcript", tr("Transcript")))
        .child(transcript(ui, p, meeting, false, false));
    let actions = vec![
        button_enabled(
            p,
            "names-cancel",
            tr("Cancel"),
            ButtonKind::Secondary,
            !editor.saving,
            |ui, _| close(ui),
        ),
        button_enabled(
            p,
            "names-save",
            tr("Save"),
            ButtonKind::Primary,
            changed && !busy,
            |ui, _| request(ui, true),
        ),
    ];
    Some(
        col()
            .key("meeting-detail")
            .grow(1.0)
            .shrink()
            .child(ld::utility_bar(
                vec![body_heading(p, "names-heading", tr("Speaker names"))],
                actions,
            ))
            .child(ld::card_scroll(p, "names-scroll", body)),
    )
}

// The numbered speakers answer these questions in the preview transcript.
const QUESTIONS: [(u32, u64, &str, &str); 3] = [
    (1, 9_000, "Jay", "how many games are we planning?"),
    (2, 31_000, "Dax", "how should we prototype it?"),
    (
        3,
        95_000,
        "Adam",
        "can you review the build screen proposal?",
    ),
];

fn fixture_suggestions() -> Vec<Suggestion> {
    QUESTIONS
        .into_iter()
        .map(|(number, ms, name, question)| Suggestion {
            number,
            name: SpeakerName::parse(name).unwrap(),
            evidence: format!(
                "{} · {name}, {question}",
                crate::meeting::format_duration(ms)
            ),
        })
        .collect()
}

pub(in crate::rune_ui) fn scene(ui: &mut Ui) {
    use crate::meeting::{MeetingSource, Speakers, TranscriptEntry, VoiceCluster};
    ui.settings.labs.suggest_speaker_names = true;
    ui.settings.meetings.summaries = MeetingSummaries::OpenCode;
    let id = "preview-notes";
    let meeting = ui
        .meetings
        .meetings
        .iter_mut()
        .find(|m| m.id == id)
        .unwrap();
    let mut speakers = Speakers::default();
    let entries = QUESTIONS.map(|(number, ..)| {
        let mut entry = TranscriptEntry::new(MeetingSource::System, 0, 1000, "");
        entry.speaker = Some(speakers.add_voice(VoiceCluster::numbered(number).unwrap()));
        entry
    });
    if let Transcript::Loaded { turns, .. } = &meeting.transcript {
        let mut turns = turns.to_vec();
        let mut speaker = 1;
        for turn in &mut turns {
            if let Some(&(number, _, name, question)) =
                QUESTIONS.iter().find(|q| q.1 == turn.start_ms)
            {
                turn.text = format!("{name}, {question}");
                speaker = number;
            } else if !turn.mine {
                turn.voice = VoiceCluster::numbered(speaker);
            }
        }
        meeting.transcript = Transcript::loaded(turns);
        if let Transcript::Loaded { names, .. } = &mut meeting.transcript {
            *names = Snapshot::new(&speakers, &entries).map(Arc::new);
        }
    }
    open(ui, id);
    request(ui, false);
}
