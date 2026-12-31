//! All user-facing text. Every message has a Dutch and an English form, so the
//! compiler rejects a message that lacks a translation.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Nl,
    En,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    Title, Step1, Step2, Step3, DropHint, DropHintOrder, AddVideos, Clear, SaveTo, Change, Fit, Fill,
    Combine, Start, Copy, CheckUpdates, Stop, Ready, StopRequested,
    Language, Remove, Earlier, Later, History, HistoryHint, Play, OpenFolder, Details, DetailsEmpty,
    Skipped(usize), Missing(String),
    Music, ChooseMusic, NoMusic, RemoveMusic, MusicVolume, VideoVolume, MusicHint, AddingMusic,
    MusicFiles, MusicTitle, MusicFailed(String), MusicSet(String),
    OldestFirst, NewestFirst, ByName, Sort, DropHintOwn, PhotoTime, Seconds(u32), Longer, Shorter, AllLonger, AllShorter, DiskFull, Damaged, NoAccess, OpenFailed(String), Unexpected,
    DoneWithErrors { ok: usize, failed: usize },
    Added { total: usize, added: usize },
    NowSize(String), Estimate { size: String, time: String, one: bool }, Measuring { done: usize, total: usize },
    CardEncode, CardEncodeHint, MadeByCard(String), MadeByProcessor, NoCardEncoder, CardEncodeFailed(String), Remaking { i: usize, n: usize },
    Restored(usize), ConfirmClearTitle, ConfirmClear(usize), WhichSkipped, SkippedTitle, SkippedList { names: String, more: usize }, NotFound,
    CombineOn, SelectVideos, VideoFiles, AllFiles, Cleared, ChooseOutput,
    Preparing { i: usize, n: usize, name: String },
    ConvertFailed(String), MergeFailed, Merging, CombinedFile(String), OrderUsed, Item(String),
    NoSelectionTitle, NoSelection, FfmpegMissingTitle, FfmpegMissing, NoOutputTitle, NoOutput,
    OutputUnavailableTitle, OutputUnavailable(String), NoWriteTitle, NoWrite(String),
    NoSourcesTitle, NoSources,
    CombineError(Box<Msg>),
    /// Text from Windows or FFmpeg, shown as it is.
    Raw(String),
    Processing { i: usize, n: usize, name: String },
    ItemError { name: String, error: Box<Msg> },
    Ok(String), OriginalKept(String), SaveError(String),
    CancelledStatus { ok: usize, failed: usize },
    StoppedTitle, Stopped,
    DoneStatus { ok: usize, failed: usize },
    DoneTitle, Done { ok: usize },
    OutputMissing, NoMp4Title, NoMp4(String), UsbTitle, UsbError(String),
    NoDeviceTitle, NoDevice, UseGpu, GpuHint, Stalled, GpuShort, GpuOff, GpuUnavailable(String), GpuFallback { name: String, reason: Box<Msg> }, ConnectHint, BusyHint, SavingHint, DeviceFoundTitle, DeviceFound { label: String, folder: String },
    PickTitle, Pick, Continue, Cancel, Yes, No, Close,
    AllPresentTitle, AllPresent, UnavailableTitle, Unavailable,
    NoSpaceTitle, NoSpace { need: u64, free: u64 },
    ConfirmCopyTitle, ConfirmCopy { n: usize, folder: String, other: usize },
    Subtitle, Format, Adjust, SizeLabel, QualityLabel, SizeName(u32, u32), QualityNormal, QualityHigh, QualityBest,
    FormatBall, FormatOther, BackToBall, Purpose, ForTv, ForPhone,
    PlayFile(String), EnlargeFile(String), Pause, Resume, FinishAndKeep, Finishing, Paused, ConfirmStopTitle, ConfirmStop(usize),
    PartOnly { used: usize, left: usize, last: String }, Took(u64), WithDuration(Box<Msg>, u64),
    Speed { done: usize, total: usize, per_minute: String, left: Option<u64>, busy: u64 }, CannotRead(String), NothingLeft, AskSkipTitle, AskSkip { name: String, reason: Box<Msg> }, Skip, SkipAll,
    DoneSkipped { ok: usize, skipped: Vec<Msg> }, MoreSettings, DropNow, DropNowHint, MusicDrop, Made(usize),
    CopyingTo(String), Copying { i: usize, n: usize, name: String },
    Disconnected, AlreadyExists, Copied(String), SizeMismatch,
    CopyError { name: String, error: Box<Msg> }, CopyCancelled, CopyAborted,
    CopyStatus { ok: usize, failed: usize }, CopyDone { ok: usize, failed: usize },
    CheckingUpdates, LatestStatus(String), Latest(String), NoUpdateTitle, NoInstaller,
    UpdateAvailableTitle, UpdateAvailable { latest: String, current: String }, Downloading,
    DownloadIncomplete, ChecksumWrong, NoChecksum, NoProcessGuard, UpdateFailedStatus, UpdateFailed(String), UpdateFailedTitle,
    BusyTitle, BusyConvert, BusyCopy, FolderError(String),
    TitleFailed(Box<Msg>),
    View, Colour, LikeWindows, Light, Dark, TextSize, Large, ShowFiles, Automatic, AsList, AsPictures, Help,
    Back, YourVideo, Picture, Transition, None, Gentle, OpeningTitle, AddTitle, TitleText, TitleHint, Background,
    Black, FirstPicture, NoTitleChoice, Listen, Turn, HowLong, AllPhotosThisLong, WhichPart, StartsAt, StopsAt,
    Keeping(String), PutBack, SampleTitle, SampleHint, Sample, MakingSample, SampleReady, OtherPlayer, Ready2,
    Making, NewVideo, Select, SelectAll, RemoveChosen(usize), Search, DropHere, OwnFilesSafe, ClickToEdit, Changed, FillHint,
}

fn mb(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / (1024.0 * 1024.0))
}

impl Msg {
    pub fn text(&self, lang: Lang) -> String {
        use Msg::*;
        macro_rules! t {
            ($nl:literal, $en:literal) => {
                match lang {
                    Lang::Nl => format!($nl),
                    Lang::En => format!($en),
                }
            };
        }
        match self {
            Title => t!("MomentReel", "MomentReel"),
            DropHint => t!("Sleep video's en foto's hierheen, of kies ze met de knop.", "Drag videos and photos here, or pick them with the button."),
            AddVideos => t!("+ Voeg toe", "+ Add"),
            Clear => t!("Lijst leegmaken", "Clear list"),
            SaveTo => t!("Bewaren in:", "Save in:"),
            Step1 => t!("Je video's en foto's", "Your videos and photos"),
            Step2 => t!("2. Instellingen", "2. Settings"),
            Step3 => t!("3. Maak en zet op je bol", "3. Make it and put it on your ball"),
            DropHintOrder => t!("Oudste eerst. Versleep een regel om te wisselen.", "Oldest first. Drag a line to move it."),
            Change => t!("Wijzig", "Change"),
            Language => t!("Taal", "Language"),
            History => t!("Eerder gemaakt", "Made earlier"),
            HistoryHint => t!("Deze video's staan nog in je bewaarmap.", "These videos are still in your save folder."),
            Remove => t!("Uit de lijst halen", "Remove from list"),
            Earlier => t!("Eerder in de video", "Earlier in the video"),
            Later => t!("Later in de video", "Later in the video"),
            Play => t!("Afspelen", "Play"),
            OpenFolder => t!("Map openen", "Open folder"),
            Details => t!("Details", "Details"),
            DetailsEmpty => t!("Nog niets te melden.", "Nothing to report yet."),
            Skipped(n) => t!("{n} bestand(en) overgeslagen. Kan: video's en JPG, PNG, BMP of WEBP (nog geen HEIC).", "{n} file(s) skipped. Supported: videos and JPG, PNG, BMP or WEBP (no HEIC yet)."),
            Missing(name) => t!("Niet gevonden en overgeslagen: {name}", "Not found and skipped: {name}"),
            PlayFile(name) => t!("{name} afspelen", "Play {name}"),
            EnlargeFile(name) => t!("{name} vergroten", "Enlarge {name}"),
            Pause => t!("Pauzeren", "Pause"),
            Resume => t!("Hervatten", "Resume"),
            FinishAndKeep => t!("Stop en bewaar wat klaar is", "Stop and keep what is done"),
            Finishing => t!("Dit bestand wordt afgemaakt, daarna wordt de video opgeslagen...", "Finishing this file, then saving the video..."),
            Paused => t!("Gepauzeerd. Kies Hervatten om door te gaan.", "Paused. Choose Resume to continue."),
            ConfirmStopTitle => t!("Alles annuleren?", "Cancel everything?"),
            ConfirmStop(n) => t!("Er zijn {n} bestanden klaar. Annuleren gooit dat werk weg. Wil je het bewaren, kies dan Nee en daarna Stop en bewaar wat klaar is.\n\nToch annuleren?", "{n} files are done. Cancelling throws that work away. To keep it, choose No and then Stop and keep what is done.\n\nCancel anyway?"),
            PartOnly { used, left, last } => t!("Je video is opgeslagen. Gestopt op jouw verzoek: {used} bestanden verwerkt, tot en met '{last}'. Niet verwerkt: {left}.", "Your video is saved. Stopped as you asked: {used} files processed, up to '{last}'. Not processed: {left}."),
            Took(seconds) => {
                let time = duration(*seconds);
                t!("Duur: {time}.", "Time taken: {time}.")
            }
            WithDuration(body, seconds) => format!("{}\n\n{}", body.text(lang), Took(*seconds).text(lang)),
            Speed { done, total, per_minute, left, busy } => {
                let busy = duration(*busy);
                let speed = if per_minute.is_empty() { String::new() } else { format!(" · {per_minute} {}", if lang == Lang::Nl { "per minuut" } else { "per minute" }) };
                let left = left.map(|s| format!(" · {} {}", if lang == Lang::Nl { "nog ongeveer" } else { "about" }, duration(s) + if lang == Lang::Nl { "" } else { " left" })).unwrap_or_default();
                t!("{done} van {total}{speed}{left} · bezig {busy}", "{done} of {total}{speed}{left} · running {busy}")
            }
            CannotRead(detail) => t!("Kan niet worden gelezen of omgezet.\nTechnische melding: {detail}", "Cannot be read or converted.\nTechnical message: {detail}"),
            NothingLeft => t!("Geen enkel bestand kon worden omgezet, dus er is geen video gemaakt.", "No file could be converted, so no video was made."),
            AskSkipTitle => t!("Bestand overslaan?", "Skip this file?"),
            AskSkip { name, reason } => {
                let reason = reason.text(lang);
                t!("'{name}' kan niet worden omgezet.\n\nReden: {reason}\n\nWil je dit bestand overslaan en doorgaan?", "'{name}' cannot be converted.\n\nReason: {reason}\n\nSkip this file and continue?")
            }
            Skip => t!("Overslaan", "Skip"),
            SkipAll => t!("Alle fouten overslaan", "Skip all failures"),
            DoneSkipped { ok, skipped } => {
                let mut list = skipped.iter().take(5).map(|m| m.text(lang)).collect::<Vec<_>>().join("\n");
                if skipped.len() > 5 {
                    list.push_str("\n…");
                }
                let n = skipped.len();
                t!("Gemaakt: {ok}. Niet meegenomen: {n}.\n\n{list}", "Made: {ok}. Left out: {n}.\n\n{list}")
            }
            DiskFull => t!("De schijf is vol. Maak ruimte vrij en probeer het opnieuw.", "The disk is full. Free up some space and try again."),
            Damaged => t!("Dit bestand is beschadigd of geen echte video of foto.", "This file is damaged or not really a video or photo."),
            NoAccess => t!("Geen toegang tot het bestand of de map.", "No access to the file or folder."),
            OpenFailed(e) => t!("Openen is niet gelukt. Bestaat het bestand nog?\n\nTechnische informatie: {e}", "Could not open it. Does the file still exist?\n\nTechnical details: {e}"),
            Unexpected => t!("Er ging onverwacht iets mis. Je originele video's zijn niet veranderd. Sluit de app en probeer het opnieuw.", "Something went wrong unexpectedly. Your original videos were not changed. Close the app and try again."),
            DoneWithErrors { ok, failed } => t!("Gelukt: {ok}\nNiet gelukt: {failed}\n\nBij Details onderaan staat waarom. Je originelen zijn bewaard.", "Succeeded: {ok}\nFailed: {failed}\n\nSee Details at the bottom for the reason. Your originals are kept."),
            OldestFirst => t!("Oudste eerst", "Oldest first"),
            NewestFirst => t!("Nieuwste eerst", "Newest first"),
            ByName => t!("Op naam", "By name"),
            Sort => t!("Sorteren", "Sort"),
            PhotoTime => t!("Elke foto tonen:", "Show each photo:"),
            Seconds(n) => t!("{n} sec", "{n} sec"),
            Longer => t!("Deze foto langer tonen", "Show this photo longer"),
            Shorter => t!("Deze foto korter tonen", "Show this photo shorter"),
            AllLonger => t!("Alle foto's langer tonen", "Show all photos longer"),
            AllShorter => t!("Alle foto's korter tonen", "Show all photos shorter"),
            DropHintOwn => t!("Zo komt het ook in de video. Sorteren zet alles weer op datum.", "The video follows this order. Sort puts everything back by date."),
            Music => t!("Muziek (optioneel)", "Music (optional)"),
            ChooseMusic => t!("Kies muziek", "Choose music"),
            NoMusic => t!("Geen muziek", "No music"),
            RemoveMusic => t!("Muziek weghalen", "Remove music"),
            MusicVolume => t!("Muziek", "Music"),
            VideoVolume => t!("Geluid van je video's", "Sound of your videos"),
            MusicHint => t!("De muziek herhaalt als hij te kort is en faadt aan het eind weg.", "The music repeats if it is too short and fades out at the end."),
            AddingMusic => t!("Muziek toevoegen...", "Adding the music..."),
            MusicFiles => t!("Muziekbestanden", "Music files"),
            MusicTitle => t!("Muziek", "Music"),
            MusicFailed(name) => t!("De muziek '{name}' kan niet worden gebruikt. Kies een ander bestand (beveiligde muziek van een streamingdienst werkt niet).", "The music '{name}' cannot be used. Choose another file (protected music from a streaming service does not work)."),
            MusicSet(name) => t!("Muziek gekozen: {name}", "Music chosen: {name}"),
            MoreSettings => t!("Meer instellingen", "More settings"),
            DropNow => t!("Laat los om toe te voegen", "Drop to add"),
            DropNowHint => t!("Muziek wordt de achtergrondmuziek.", "Music becomes the background music."),
            MusicDrop => t!("Sleep een nummer in dit venster, of kies er een.", "Drag a song into this window, or pick one."),
            Made(n) => t!("Eerder gemaakt ({n})", "Made earlier ({n})"),
            Fit => t!("Alles zichtbaar", "Show everything"),
            Fill => t!("Scherm vol", "Fill the screen"),
            FillHint => t!("De randen vallen weg.", "The edges are cut off."),
            Combine => t!("Alles in één video", "Everything in one video"),
            Start => t!("Maak video", "Make video"),
            Msg::Copy => t!("Zet op apparaat", "Put on device"),
            CheckUpdates => t!("Zoek naar updates", "Check for updates"),
            Stop => t!("Stoppen", "Stop"),
            Ready => t!("Voeg video's of foto's toe om te beginnen.", "Add videos or photos to get started."),
            StopRequested => t!("Bezig met stoppen...", "Stopping..."),
            Added { total, .. } => t!("In de lijst: {total}", "In the list: {total}"),
            NowSize(size) => t!("nu samen {size}", "{size} now"),
            Estimate { size, time, one: true } => t!("Je video: ongeveer {size}, speelduur {time}", "Your video: about {size}, running time {time}"),
            Estimate { size, time, one: false } => t!("Je video's samen: ongeveer {size}, speelduur {time}", "Your videos together: about {size}, running time {time}"),
            Measuring { done, total } => t!("Grootte berekenen: {done} van {total}", "Working out the size: {done} of {total}"),
            CardEncode => t!("Video ook maken met de videokaart (proef)", "Also make the video with the graphics card (trial)"),
            CardEncodeHint => t!("Kan sneller zijn. Speelt je memory ball het resultaat niet goed af, zet dit dan uit.", "Can be faster. If your memory ball does not play the result well, turn this off."),
            MadeByCard(name) => t!("Gemaakt door de videokaart ({name})", "Made by the graphics card ({name})"),
            MadeByProcessor => t!("Gemaakt door de processor", "Made by the processor"),
            NoCardEncoder => t!("Geen videokaart gevonden die deze video kan maken. De processor doet het.", "No graphics card found that can make this video. The processor does it."),
            CardEncodeFailed(name) => t!("Bij '{name}' lukte de videokaart niet. De processor doet de rest.", "The graphics card failed at '{name}'. The processor does the rest."),
            Remaking { i, n } => t!("Opnieuw maken met de processor: {i} van {n}", "Making again with the processor: {i} of {n}"),
            Restored(n) => t!("Je vorige lijst staat klaar ({n} bestanden).", "Your previous list is back ({n} files)."),
            ConfirmClearTitle => t!("Lijst leegmaken?", "Clear the list?"),
            ConfirmClear(n) => t!("{n} bestand(en) gaan uit de lijst, met je volgorde en aanpassingen. De bestanden zelf blijven op je computer staan.", "{n} file(s) leave the list, with your order and changes. The files themselves stay on your computer."),
            WhichSkipped => t!("Welke bestanden?", "Which files?"),
            SkippedTitle => t!("Overgeslagen", "Skipped"),
            SkippedList { names, more: 0 } => t!("{names}", "{names}"),
            SkippedList { names, more } => t!("{names}\nen nog {more}", "{names}\nand {more} more"),
            NotFound => t!("niet gevonden", "not found"),
            CombineOn => t!("Alles wordt één video, in de volgorde van de lijst.", "Everything becomes one video, in the order of the list."),
            SelectVideos => t!("Selecteer video's en foto's", "Select videos and photos"),
            VideoFiles => t!("Video's en foto's", "Videos and photos"),
            AllFiles => t!("Alle bestanden", "All files"),
            Cleared => t!("De lijst is leeg. Je bestanden zijn niet verwijderd.", "The list is empty. No files were deleted."),
            ChooseOutput => t!("Kies de map waarin de omgezette video's worden opgeslagen", "Choose the folder where converted videos will be saved"),
            Preparing { i, n, name } => t!("Voorbereiden {i} van {n}: {name}", "Preparing {i} of {n}: {name}"),
            ConvertFailed(name) => t!("'{name}' kon niet worden omgezet. Haal deze uit de lijst en probeer het opnieuw.", "'{name}' could not be converted. Remove it from the list and try again."),
            MergeFailed => t!("De video's konden niet tot één worden samengevoegd.", "The videos could not be joined into one."),
            Merging => t!("Alle video's samenvoegen tot één filmpje...", "Combining all videos into one movie..."),
            CombinedFile(p) => t!("Samengevoegd bestand: {p}", "Combined file: {p}"),
            OrderUsed => t!("Gebruikte volgorde:", "Order used:"),
            Item(name) => t!(" - {name}", " - {name}"),
            NoSelectionTitle => t!("Nog niets gekozen", "Nothing chosen yet"),
            NoSelection => t!("Voeg eerst een video of foto toe.", "First add a video or photo."),
            FfmpegMissingTitle => t!("Er ontbreekt een onderdeel", "A part is missing"),
            FfmpegMissing => t!("Installeer de app opnieuw.", "Please install the app again."),
            NoOutputTitle => t!("Opslagmap ontbreekt", "Output folder missing"),
            NoOutput => t!("Kies eerst een opslagmap.", "Choose an output folder first."),
            OutputUnavailableTitle => t!("Uitvoermap niet beschikbaar", "Output folder unavailable"),
            OutputUnavailable(e) => t!("De uitvoermap kan niet worden aangemaakt:\n{e}", "The output folder could not be created:\n{e}"),
            NoWriteTitle => t!("Geen schrijfrechten", "No write permission"),
            NoWrite(d) => t!("Er kan niet naar deze map worden geschreven:\n{d}\n\nKies een andere map of controleer de toegangsrechten.", "Cannot write to this folder:\n{d}\n\nChoose another folder or check your permissions."),
            NoSourcesTitle => t!("Bronbestanden ontbreken", "Source files missing"),
            NoSources => t!("Geen van de gekozen bestanden bestaat nog. Voeg ze opnieuw toe.", "None of the chosen files can be found. Add them again."),
            CombineError(e) => {
                let e = e.text(lang);
                t!("FOUT bij samenvoegen: {e}", "ERROR while combining: {e}")
            }
            Raw(text) => text.clone(),
            Processing { i, n, name } => t!("Bezig met {i} van {n}: {name}", "Processing {i} of {n}: {name}"),
            ItemError { name, error } => {
                let error = error.text(lang);
                t!("Niet gelukt: {name}. {error} (origineel bewaard)", "Failed: {name}. {error} (original kept)")
            }
            Msg::Ok(name) => t!("Klaar: {name}", "Done: {name}"),
            OriginalKept(name) => t!("Origineel behouden: {name}", "Original kept: {name}"),
            SaveError(e) => t!("FOUT: resultaat kon niet definitief worden opgeslagen; origineel behouden: {e}", "ERROR: could not save the final result; original kept: {e}"),
            CancelledStatus { ok, failed } => t!("Geannuleerd. Gelukt: {ok} | Mislukt: {failed}", "Cancelled. Successful: {ok} | Failed: {failed}"),
            StoppedTitle => t!("Verwerking gestopt", "Processing stopped"),
            Stopped => t!("De verwerking is gestopt. Voltooide resultaten zijn bewaard; tijdelijke bestanden zijn opgeruimd. Originelen zijn behouden.", "Processing stopped. Completed results have been kept; temporary files were cleaned up. Original files are kept."),
            DoneStatus { ok, failed } => t!("Klaar. Gelukt: {ok} | Mislukt: {failed}", "Done. Successful: {ok} | Failed: {failed}"),
            DoneTitle => t!("Klaar", "Done"),
            Done { ok } => t!("Je video is klaar! Sluit je bol aan en kies Zet op apparaat.\n\nGemaakt: {ok}. Je originelen zijn bewaard.", "Your video is ready! Connect your ball and choose Put on device.\n\nMade: {ok}. Your originals are kept."),
            OutputMissing => t!("De gekozen uitvoermap bestaat niet. Kies eerst een geldige map.", "The selected output folder does not exist. Choose a valid folder first."),
            NoMp4Title => t!("Geen video's gevonden", "No videos found"),
            NoMp4(d) => t!("Er staan nog geen MP4-video's in:\n{d}", "There are no MP4 videos in:\n{d}"),
            UsbTitle => t!("USB-detectie", "USB detection"),
            UsbError(e) => t!("De aangesloten apparaten konden niet worden gecontroleerd: {e}", "Connected devices could not be checked: {e}"),
            UseGpu => t!("Videokaart gebruiken", "Use the graphics card"),
            GpuHint => t!("Sneller inlezen van video's. Lukt dat niet, dan neemt de processor het over.", "Reads videos faster. If that fails, the processor takes over."),
            Stalled => t!("geen voortgang meer", "no more progress"),
            GpuShort => t!("de video was onvolledig", "the video was incomplete"),
            GpuOff => t!("De videokaart lukte drie keer achter elkaar niet. De rest gaat via de processor.", "The graphics card failed three times in a row. The processor does the rest."),
            GpuUnavailable(name) => t!("'{name}': de videokaart was niet te gebruiken, de processor heeft het gedaan.", "'{name}': the graphics card could not be used, the processor did it."),
            GpuFallback { name, reason } => {
                let reason = reason.text(lang);
                t!("'{name}': de processor heeft het overgenomen van de videokaart ({reason}).", "'{name}': the processor took over from the graphics card ({reason}).")
            }
            ConnectHint => t!("Zet op apparaat is grijs: sluit je bol met map VIDEO aan met USB.", "Put on device is grey: connect your ball with a VIDEO folder by USB."),
            BusyHint => t!("Lijst, instellingen en andere knoppen zijn grijs zolang de app bezig is.", "The list, settings and other buttons are greyed out while the app is busy."),
            SavingHint => t!("Alle bestanden zijn al klaar; de video wordt nu opgeslagen.", "All files are done; the video is being saved now."),
            NoDeviceTitle => t!("We zien je bol nog niet", "We can't see your ball yet"),
            NoDevice => t!("Sluit de bol aan met de USB-kabel en probeer het nog eens.\\n\\nOp de bol moet een map VIDEO staan, direct op de schijf.", "Connect the ball with the USB cable and try again.\\n\\nThe ball needs a folder called VIDEO, directly on the drive."),
            DeviceFoundTitle => t!("Apparaat gevonden", "Device found"),
            DeviceFound { label, folder } => t!("Ik heb dit apparaat gevonden:\n\n{label}\n\nKopiëren naar {folder}?", "This device was found:\n\n{label}\n\nCopy to {folder}?"),
            PickTitle => t!("Kies je memory ball", "Select your memory ball"),
            Pick => t!("Er zijn meerdere stations met een map VIDEO gevonden. Kies het juiste apparaat:", "Multiple drives with a VIDEO folder were found. Select the correct device:"),
            Continue => t!("Doorgaan", "Continue"),
            Cancel => t!("Annuleren", "Cancel"),
            Yes => t!("Ja", "Yes"),
            No => t!("Nee", "No"),
            Close => t!("OK", "OK"),
            AllPresentTitle => t!("Alles is al aanwezig", "Everything is already there"),
            AllPresent => t!("Alle video's staan al op je memory ball. Er is niets gekopieerd.", "All videos are already on your memory ball. Nothing was copied."),
            UnavailableTitle => t!("Apparaat niet beschikbaar", "Device unavailable"),
            Unavailable => t!("De VIDEO-map is niet meer bereikbaar. Controleer de USB-verbinding en probeer opnieuw.", "The VIDEO folder is no longer accessible. Check the USB connection and try again."),
            NoSpaceTitle => t!("Onvoldoende opslagruimte", "Not enough storage space"),
            NoSpace { need, free } => {
                let (need, free) = (mb(*need), mb(*free));
                t!("Waarschijnlijk onvoldoende vrije ruimte op je memory ball.\nNodig: {need} MB\nVrij: {free} MB\n\nMaak ruimte vrij of kies minder video's.", "Probably not enough free space on your memory ball.\nRequired: {need} MB\nAvailable: {free} MB\n\nFree up space or select fewer videos.")
            }
            ConfirmCopyTitle => t!("Kopiëren bevestigen", "Confirm copy"),
            ConfirmCopy { n, folder, other } => {
                let warning = match (*other, lang) {
                    (0, _) => String::new(),
                    (k, Lang::Nl) => format!("Let op: {k} daarvan heeft een ander formaat dan die van een memory ball en speelt misschien niet.\n\n"),
                    (k, Lang::En) => format!("Note: {k} of these is not in the memory ball format and may not play.\n\n"),
                };
                t!("{n} nieuwe video('s) worden gekopieerd naar:\n{folder}\n\n{warning}Bestaande bestanden blijven staan. Doorgaan?", "{n} new video(s) will be copied to:\n{folder}\n\n{warning}Existing files will be kept. Continue?")
            }
            Subtitle => t!("Video's, foto's en muziek in één filmpje, voor tv, telefoon of memory ball.", "Videos, photos and music in one movie, for TV, phone or memory ball."),
            Format => t!("Formaat en kwaliteit:", "Format and quality:"),
            Adjust => t!("Aanpassen", "Adjust"),
            SizeLabel => t!("Formaat", "Size"),
            QualityLabel => t!("Kwaliteit", "Quality"),
            SizeName(w, h) => match (*w, *h) {
                (1080, 1350) => t!("Staand 4:5 (1080 × 1350)", "Portrait 4:5 (1080 × 1350)"),
                (1440, 1800) => t!("Staand 4:5 (1440 × 1800)", "Portrait 4:5 (1440 × 1800)"),
                (1440, 2560) => t!("Staand (1440 × 2560)", "Portrait (1440 × 2560)"),
                (480, 480) => t!("Memory ball (480 × 480)", "Memory ball (480 × 480)"),
                (720, 720) => t!("Vierkant (720 × 720)", "Square (720 × 720)"),
                (1080, 1080) => t!("Vierkant (1080 × 1080)", "Square (1080 × 1080)"),
                (1280, 720) => t!("Liggend HD (1280 × 720)", "Landscape HD (1280 × 720)"),
                (1920, 1080) => t!("Liggend Full HD (1920 × 1080)", "Landscape Full HD (1920 × 1080)"),
                (1080, 1920) => t!("Staand (1080 × 1920)", "Portrait (1080 × 1920)"),
                _ => format!("{w} × {h}"),
            },
            Purpose => t!("Waarvoor?", "What is it for?"),
            ForTv => t!("Tv", "TV"),
            ForPhone => t!("Telefoon", "Phone"),
            QualityNormal => t!("Normaal", "Normal"),
            QualityHigh => t!("Hoog (groter bestand)", "High (larger file)"),
            QualityBest => t!("Hoogste (grootste bestand)", "Highest (largest file)"),
            FormatBall => t!("Goed voor je memory ball", "Right for your memory ball"),
            FormatOther => t!("Aangepast: dit speelt misschien niet op een memory ball.", "Changed: this may not play on a memory ball."),
            BackToBall => t!("Terug naar memory ball", "Back to memory ball"),
            CopyingTo(f) => t!("Kopiëren naar {f}", "Copying to {f}"),
            Copying { i, n, name } => t!("Kopiëren {i} van {n}: {name}", "Copying {i} of {n}: {name}"),
            Disconnected => t!("De VIDEO-map is niet meer bereikbaar. Is je memory ball losgekoppeld?", "The VIDEO folder is no longer accessible. Has your memory ball been disconnected?"),
            AlreadyExists => t!("Er bestaat inmiddels al een bestand met deze naam. Het bestaande bestand is niet overschreven.", "A file with this name already exists. The existing file was not overwritten."),
            Copied(name) => t!("Gekopieerd en gecontroleerd: {name}", "Copied and verified: {name}"),
            SizeMismatch => t!("Bestandsgrootte wijkt af na kopiëren; het onvolledige bestand wordt verwijderd.", "File size differs after copying; the incomplete file will be deleted."),
            CopyError { name, error } => {
                let error = error.text(lang);
                t!("FOUT bij {name}: {error}", "ERROR for {name}: {error}")
            }
            CopyCancelled => t!("Kopiëren gestopt.", "Copying stopped."),
            CopyAborted => t!("Apparaat niet meer bereikbaar; overige kopieeracties worden gestopt.", "Device is no longer accessible; remaining copy operations will be stopped."),
            CopyStatus { ok, failed } => t!("Kopiëren klaar. Gelukt: {ok} | Mislukt: {failed}", "Copy complete. Successful: {ok} | Failed: {failed}"),
            CopyDone { ok, failed } => t!("Kopiëren afgerond.\nGelukt: {ok}\nMislukt: {failed}\n\nBestaande video's zijn niet overschreven.", "Copy complete.\nSuccessful: {ok}\nFailed: {failed}\n\nExisting videos were not overwritten."),
            CheckingUpdates => t!("Controleren op updates...", "Checking for updates..."),
            LatestStatus(v) => t!("Je gebruikt de nieuwste versie ({v}).", "You are using the latest version ({v})."),
            Latest(v) => t!("Je gebruikt al de nieuwste versie ({v}).", "You are already using the latest version ({v})."),
            NoUpdateTitle => t!("Geen update beschikbaar", "No update available"),
            NoInstaller => t!("De nieuwste GitHub-release bevat geen installerbestand.", "The latest GitHub release does not contain an installer file."),
            UpdateAvailableTitle => t!("Update beschikbaar", "Update available"),
            UpdateAvailable { latest, current } => t!("Versie {latest} is beschikbaar. Je huidige versie is {current}. Wil je nu bijwerken? De app sluit even.", "Version {latest} is available. Your current version is {current}. Update now? The app will close."),
            Downloading => t!("Update downloaden...", "Downloading update..."),
            ChecksumWrong => t!("De controle van de download is mislukt: het bestand is niet hetzelfde als op GitHub. Er is niets geïnstalleerd.", "The download check failed: the file differs from the one on GitHub. Nothing was installed."),
            NoChecksum => t!("GitHub geeft geen controlegetal voor de installer, dus er is niets geïnstalleerd. Download hem zelf van de releasepagina.", "GitHub lists no checksum for the installer, so nothing was installed. Download it from the releases page."),
            NoProcessGuard => t!("Let op: Windows kon FFmpeg niet aan de app koppelen. Sluit je de app tijdens het omzetten, dan kan FFmpeg doorlopen.", "Note: Windows could not tie FFmpeg to the app. If you close the app while converting, FFmpeg may keep running."),
            DownloadIncomplete => t!("De installerdownload lijkt onvolledig.", "The installer download appears to be incomplete."),
            UpdateFailedStatus => t!("Bijwerken niet gelukt.", "Update not successful."),
            UpdateFailed(e) => t!("Controleer je internetverbinding en probeer het later opnieuw. Downloaden kan ook via GitHub Releases.\\n\\nTechnische informatie: {e}", "Check your internet connection and try again later. You can also download from GitHub Releases.\\n\\nTechnical details: {e}"),
            UpdateFailedTitle => t!("Bijwerken niet gelukt", "Update not successful"),
            BusyTitle => t!("Bezig", "Busy"),
            BusyConvert => t!("Er is nog een conversie bezig. Wil je die stoppen en de app afsluiten? Voltooide video's blijven bewaard.", "A conversion is still running. Do you want to stop it and close the app? Completed videos are kept."),
            BusyCopy => t!("Er wordt nog gekopieerd. Wil je dat stoppen en de app afsluiten? Volledig gekopieerde video's blijven staan.", "Videos are still being copied. Do you want to stop and close the app? Fully copied videos are kept."),
            TitleFailed(e) => {
                let e = e.text(lang);
                t!("De titel kon niet worden gemaakt, de video is zonder titel. {e}", "The title could not be made, the video has no title. {e}")
            }
            View => t!("Weergave", "View"),
            Colour => t!("Kleur", "Colour"),
            LikeWindows => t!("Zoals Windows", "Like Windows"),
            Light => t!("Licht", "Light"),
            Dark => t!("Donker", "Dark"),
            TextSize => t!("Tekst", "Text"),
            Large => t!("Groot", "Large"),
            ShowFiles => t!("Bestanden tonen als", "Show files as"),
            Automatic => t!("Vanzelf", "Automatic"),
            AsList => t!("Lijst", "List"),
            AsPictures => t!("Plaatjes", "Pictures"),
            Help => t!("Meer", "More"),
            Back => t!("‹ Terug", "‹ Back"),
            YourVideo => t!("Zo wordt je video", "Your video"),
            Picture => t!("Beeld", "Picture"),
            Transition => t!("Overgang", "Transition"),
            Msg::None => t!("Geen", "None"),
            Gentle => t!("Rustig (via zwart)", "Gentle (through black)"),
            OpeningTitle => t!("Titel aan het begin", "Title at the start"),
            AddTitle => t!("Titel toevoegen", "Add a title"),
            TitleText => t!("Wat moet er staan?", "What should it say?"),
            TitleHint => t!("Maximaal 40 tekens. De titel staat 3 seconden in beeld.", "At most 40 characters. The title is shown for 3 seconds."),
            Background => t!("Achtergrond", "Background"),
            Black => t!("Zwart", "Black"),
            FirstPicture => t!("Eerste beeld", "First picture"),
            NoTitleChoice => t!("Geen titel", "No title"),
            Listen => t!("Luister", "Listen"),
            Turn => t!("Draai een kwartslag", "Turn a quarter"),
            HowLong => t!("Hoe lang in beeld?", "How long on screen?"),
            AllPhotosThisLong => t!("Geef alle foto's deze tijd", "Give all photos this time"),
            WhichPart => t!("Welk stuk wil je houden?", "Which part do you want to keep?"),
            StartsAt => t!("Begint bij", "Starts at"),
            StopsAt => t!("Stopt bij", "Stops at"),
            Keeping(time) => t!("Je houdt {time} over.", "You keep {time}."),
            PutBack => t!("Zet terug zoals het was", "Put back as it was"),
            SampleTitle => t!("Proefje", "Sample"),
            SampleHint => t!("Alleen het begin, om te zien hoe het wordt. Er is niets opgeslagen.", "Only the start, to see what you get. Nothing was saved."),
            Sample => t!("Bekijk een proefje", "Watch a sample"),
            MakingSample => t!("Demo maken...", "Making the demo..."),
            SampleReady => t!("De demo staat klaar.", "The demo is ready."),
            OtherPlayer => t!("Open in je videospeler", "Open in your video player"),
            Ready2 => t!("Klaar", "Done"),
            Making => t!("Je video wordt gemaakt", "Making your video"),
            NewVideo => t!("Nieuwe video", "New video"),
            Select => t!("Selecteer", "Select"),
            SelectAll => t!("Alles", "All"),
            RemoveChosen(n) => t!("Haal {n} uit de lijst", "Remove {n} from the list"),
            Search => t!("Zoeken", "Search"),
            DropHere => t!("Sleep hier je video's en foto's", "Drop your videos and photos here"),
            OwnFilesSafe => t!("Je eigen bestanden veranderen nooit.", "Your own files are never changed."),
            ClickToEdit => t!("Klik op een bestand om het te bewerken.", "Click a file to edit it."),
            Changed => t!("aangepast", "changed"),
            FolderError(e) => t!("De gebruikersmappen konden niet worden aangemaakt. Controleer de toegangsrechten.\n{e}", "The user folders could not be created. Check your permissions.\n{e}"),
        }
    }
}

/// "45 sec", "12 min" or "1 u 05 min".
fn duration(seconds: u64) -> String {
    match seconds {
        0..=59 => format!("{seconds} sec"),
        60..=3599 => format!("{} min", (seconds + 30) / 60),
        _ => format!("{} u {:02} min", seconds / 3600, seconds % 3600 / 60),
    }
}
