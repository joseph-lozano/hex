//! Names for numbered meeting speakers. Awaiting native-speaker review.

#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Suggest speaker names", ["Zaproponuj imiona rozmówców", "建议发言人姓名", "話者名を提案", "Sprechernamen vorschlagen", "Sugerir nombres de interlocutores", "Запропонувати імена мовців"]),
    ("Name numbered speakers yourself or ask your summary model for suggestions", ["Nazwij rozmówców z numerami lub poproś model do podsumowań o propozycje", "手动为带编号的发言人命名，或让摘要模型提供建议", "番号付きの話者に自分で名前を付けるか、要約モデルに提案を依頼します", "Nummerierte Sprecher selbst benennen oder das Zusammenfassungsmodell um Vorschläge bitten", "Asigna nombres a los interlocutores numerados o pide sugerencias al modelo de resúmenes", "Назвіть пронумерованих мовців самі або попросіть модель підсумків запропонувати імена"]),
    ("Name speakers…", ["Nazwij rozmówców…", "为发言人命名…", "話者名を設定…", "Sprecher benennen…", "Nombrar interlocutores…", "Назвати мовців…"]),
    ("Suggest names", ["Zaproponuj imiona", "建议姓名", "名前を提案", "Namen vorschlagen", "Sugerir nombres", "Запропонувати імена"]),
    ("No names found", ["Nie znaleziono imion", "未找到姓名", "名前が見つかりません", "Keine Namen gefunden", "No se encontraron nombres", "Імен не знайдено"]),
    ("Could not suggest names", ["Nie udało się zaproponować imion", "无法建议姓名", "名前を提案できませんでした", "Keine Namensvorschläge möglich", "No se pudieron sugerir nombres", "Не вдалося запропонувати імена"]),
    ("Review names before saving. Clear a field to keep the number.", ["Sprawdź imiona przed zapisaniem. Wyczyść pole, aby zachować numer.", "保存前请检查姓名。清空字段即可保留编号。", "保存前に名前を確認してください。番号を残すには欄を空にします。", "Namen vor dem Speichern prüfen. Feld leeren, um die Nummer zu behalten.", "Revisa los nombres antes de guardar. Vacía un campo para conservar el número.", "Перевірте імена перед збереженням. Очистіть поле, щоб залишити номер."]),
    ("Enter a valid name", ["Wpisz prawidłowe imię", "请输入有效的姓名", "有効な名前を入力してください", "Gültigen Namen eingeben", "Introduce un nombre válido", "Введіть коректне ім’я"]),
    ("Sends transcript excerpts to your OpenCode model", ["Wysyła fragmenty transkrypcji do modelu OpenCode", "将转写片段发送给你的 OpenCode 模型", "文字起こしの抜粋を OpenCode モデルに送信します", "Sendet Transkriptauszüge an dein OpenCode-Modell", "Envía fragmentos de la transcripción a tu modelo de OpenCode", "Надсилає уривки транскрипту вашій моделі OpenCode"]),
    ("Uses Apple Intelligence on this Mac", ["Używa Apple Intelligence na tym Macu", "在这台 Mac 上使用 Apple Intelligence", "この Mac の Apple Intelligence を使用します", "Verwendet Apple Intelligence auf diesem Mac", "Usa Apple Intelligence en este Mac", "Використовує Apple Intelligence на цьому Mac"]),
    ("Choose a summary model in Meeting settings for suggestions", ["Aby uzyskać propozycje, wybierz model podsumowań w ustawieniach spotkań", "请在会议设置中选择摘要模型以获取建议", "提案を受けるには会議設定で要約モデルを選びます", "Für Vorschläge ein Zusammenfassungsmodell in den Meeting-Einstellungen auswählen", "Elige un modelo de resúmenes en los ajustes de reuniones para recibir sugerencias", "Для пропозицій виберіть модель підсумків у налаштуваннях зустрічей"]),
    ("Working…", ["Przetwarzanie…", "处理中…", "処理中…", "Wird verarbeitet…", "Procesando…", "Обробка…"]),
];

#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Suggest speaker names", "Suggérer les noms des intervenants"),
    ("Name numbered speakers yourself or ask your summary model for suggestions", "Nommez les intervenants numérotés ou demandez des suggestions au modèle de résumé"),
    ("Name speakers…", "Nommer les intervenants…"),
    ("Suggest names", "Suggérer des noms"),
    ("No names found", "Aucun nom trouvé"),
    ("Could not suggest names", "Impossible de suggérer des noms"),
    ("Review names before saving. Clear a field to keep the number.", "Vérifiez les noms avant d’enregistrer. Videz un champ pour garder le numéro."),
    ("Enter a valid name", "Saisissez un nom valide"),
    ("Sends transcript excerpts to your OpenCode model", "Envoie des extraits de la transcription à votre modèle OpenCode"),
    ("Uses Apple Intelligence on this Mac", "Utilise Apple Intelligence sur ce Mac"),
    ("Choose a summary model in Meeting settings for suggestions", "Choisissez un modèle de résumé dans les réglages des réunions pour obtenir des suggestions"),
    ("Working…", "Traitement…"),
];

#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Suggest speaker names", "Sugerir nomes dos participantes"),
    ("Name numbered speakers yourself or ask your summary model for suggestions", "Nomeie os participantes numerados ou peça sugestões ao modelo de resumos"),
    ("Name speakers…", "Nomear participantes…"),
    ("Suggest names", "Sugerir nomes"),
    ("No names found", "Nenhum nome encontrado"),
    ("Could not suggest names", "Não foi possível sugerir nomes"),
    ("Review names before saving. Clear a field to keep the number.", "Revise os nomes antes de salvar. Limpe o campo para manter o número."),
    ("Enter a valid name", "Insira um nome válido"),
    ("Sends transcript excerpts to your OpenCode model", "Envia trechos da transcrição ao seu modelo do OpenCode"),
    ("Uses Apple Intelligence on this Mac", "Usa a Apple Intelligence neste Mac"),
    ("Choose a summary model in Meeting settings for suggestions", "Para receber sugestões, escolha um modelo de resumos nas configurações de reuniões"),
    ("Working…", "Processando…"),
];

#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Suggest speaker names", "Предлагать имена говорящих"),
    ("Name numbered speakers yourself or ask your summary model for suggestions", "Назовите говорящих с номерами сами или попросите модель сводок предложить имена"),
    ("Name speakers…", "Указать имена…"),
    ("Suggest names", "Предложить имена"),
    ("No names found", "Имена не найдены"),
    ("Could not suggest names", "Не удалось предложить имена"),
    ("Review names before saving. Clear a field to keep the number.", "Проверьте имена перед сохранением. Очистите поле, чтобы оставить номер."),
    ("Enter a valid name", "Введите допустимое имя"),
    ("Sends transcript excerpts to your OpenCode model", "Отправляет фрагменты расшифровки вашей модели OpenCode"),
    ("Uses Apple Intelligence on this Mac", "Использует Apple Intelligence на этом Mac"),
    ("Choose a summary model in Meeting settings for suggestions", "Для подсказок выберите модель сводок в настройках встреч"),
    ("Working…", "Обработка…"),
];

#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Suggest speaker names", "Beszélőnevek javaslata"),
    ("Name numbered speakers yourself or ask your summary model for suggestions", "Adjon nevet a számozott beszélőknek, vagy kérjen javaslatot az összefoglaló modelltől"),
    ("Name speakers…", "Beszélők elnevezése…"),
    ("Suggest names", "Nevek javaslata"),
    ("No names found", "Nem található név"),
    ("Could not suggest names", "Nem sikerült neveket javasolni"),
    ("Review names before saving. Clear a field to keep the number.", "Mentés előtt ellenőrizze a neveket. A szám megtartásához törölje a mező tartalmát."),
    ("Enter a valid name", "Adjon meg érvényes nevet"),
    ("Sends transcript excerpts to your OpenCode model", "Az átirat részleteit az OpenCode-modellnek küldi"),
    ("Uses Apple Intelligence on this Mac", "Az Apple Intelligence szolgáltatást használja ezen a Macen"),
    ("Choose a summary model in Meeting settings for suggestions", "A javaslatokhoz válasszon összefoglaló modellt az értekezlet beállításaiban"),
    ("Working…", "Feldolgozás…"),
];

#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Suggest speaker names", "Konuşmacı adları öner"),
    ("Name numbered speakers yourself or ask your summary model for suggestions", "Numaralı konuşmacılara ad verin veya özet modelinizden öneri isteyin"),
    ("Name speakers…", "Konuşmacıları adlandır…"),
    ("Suggest names", "Ad öner"),
    ("No names found", "Ad bulunamadı"),
    ("Could not suggest names", "Ad önerilemedi"),
    ("Review names before saving. Clear a field to keep the number.", "Kaydetmeden önce adları kontrol edin. Numarayı korumak için alanı temizleyin."),
    ("Enter a valid name", "Geçerli bir ad girin"),
    ("Sends transcript excerpts to your OpenCode model", "Dökümden alıntıları OpenCode modelinize gönderir"),
    ("Uses Apple Intelligence on this Mac", "Bu Mac’te Apple Intelligence kullanır"),
    ("Choose a summary model in Meeting settings for suggestions", "Öneriler için toplantı ayarlarında bir özet modeli seçin"),
    ("Working…", "İşleniyor…"),
];

#[rustfmt::skip]
pub(super) const DUTCH: &[(&str, &str)] = &[
    ("Suggest speaker names", "Sprekersnamen voorstellen"),
    ("Name numbered speakers yourself or ask your summary model for suggestions", "Geef genummerde sprekers zelf een naam of vraag uw samenvattingsmodel om suggesties"),
    ("Name speakers…", "Sprekers benoemen…"),
    ("Suggest names", "Namen voorstellen"),
    ("No names found", "Geen namen gevonden"),
    ("Could not suggest names", "Kon geen namen voorstellen"),
    ("Review names before saving. Clear a field to keep the number.", "Controleer de namen voor het opslaan. Maak een veld leeg om het nummer te behouden."),
    ("Enter a valid name", "Voer een geldige naam in"),
    ("Sends transcript excerpts to your OpenCode model", "Stuurt fragmenten uit het transcript naar uw OpenCode-model"),
    ("Uses Apple Intelligence on this Mac", "Gebruikt Apple Intelligence op deze Mac"),
    ("Choose a summary model in Meeting settings for suggestions", "Kies voor suggesties een samenvattingsmodel in de vergaderinstellingen"),
    ("Working…", "Bezig…"),
];

#[rustfmt::skip]
pub(super) const ITALIAN: &[(&str, &str)] = &[
    ("Suggest speaker names", "Suggerisci nomi degli interlocutori"),
    ("Name numbered speakers yourself or ask your summary model for suggestions", "Assegna un nome agli interlocutori numerati o chiedi suggerimenti al modello di riepilogo"),
    ("Name speakers…", "Assegna nomi agli interlocutori…"),
    ("Suggest names", "Suggerisci nomi"),
    ("No names found", "Nessun nome trovato"),
    ("Could not suggest names", "Impossibile suggerire nomi"),
    ("Review names before saving. Clear a field to keep the number.", "Controlla i nomi prima di salvare. Svuota un campo per mantenere il numero."),
    ("Enter a valid name", "Inserisci un nome valido"),
    ("Sends transcript excerpts to your OpenCode model", "Invia estratti della trascrizione al tuo modello OpenCode"),
    ("Uses Apple Intelligence on this Mac", "Usa Apple Intelligence su questo Mac"),
    ("Choose a summary model in Meeting settings for suggestions", "Per i suggerimenti scegli un modello di riepilogo nelle impostazioni delle riunioni"),
    ("Working…", "Elaborazione…"),
];
