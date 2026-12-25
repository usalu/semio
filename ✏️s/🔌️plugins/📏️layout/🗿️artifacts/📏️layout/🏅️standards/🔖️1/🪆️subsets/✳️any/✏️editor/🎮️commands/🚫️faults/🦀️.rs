//! 🚫️ The coded faults of the layout commands and window actions: every refusal an app command or a window action raises instead of a silent no-op, with the localized notice `fault_notices` registers for it.

use semio_plugin::{Fault, FaultCode, FaultOrigin};

/// 🏷️ One coded refusal: its dotted fault `code`, the stable `token` its message carries and its English and German notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayoutFaultNotice {
    pub code: &'static str,
    pub token: &'static str,
    pub en: &'static str,
    pub de: &'static str,
}

impl LayoutFaultNotice {
    /// 🚨️ The fault this refusal raises.
    pub fn fault(&self) -> Fault {
        Fault::new(FaultOrigin::App, FaultCode::new(self.code), self.token)
    }
}

/// 🪟️ A window action reached the app without an addressed window.
pub const WINDOW_REQUIRED: LayoutFaultNotice = LayoutFaultNotice { code: "layout.window.required", token: "layout-window-required", en: "This action belongs to one window. Run it from the window it should change.", de: "Diese Aktion gehört zu einem Fenster. Führe sie in dem Fenster aus, das sie ändern soll." };
/// 👻️ The addressed window instance no longer exists.
pub const WINDOW_STALE: LayoutFaultNotice = LayoutFaultNotice { code: "layout.window.stale", token: "layout-window-stale", en: "This window is no longer open.", de: "Dieses Fenster ist nicht mehr geöffnet." };
/// 🧩️ The addressed window is neither a Blueprint nor a Preview window.
pub const WINDOW_KIND_REQUIRED: LayoutFaultNotice = LayoutFaultNotice { code: "layout.window.kind-required", token: "layout-window-kind-required", en: "This action needs a Blueprint or Preview window.", de: "Diese Aktion braucht ein Blueprint- oder Vorschaufenster." };
/// 🚫️ A canvas or authoring verb was addressed to a window that is no mounted Blueprint.
pub const BLUEPRINT_REQUIRED: LayoutFaultNotice = LayoutFaultNotice { code: "layout.window.blueprint-required", token: "layout-window-blueprint-required", en: "This action needs a Blueprint window. Open or focus one and try again.", de: "Diese Aktion braucht ein Blueprint-Fenster. Öffne oder fokussiere eines und versuche es erneut." };
/// 🙈️ A chrome option the addressed window kind does not offer.
pub const WINDOW_OPTION_UNSUPPORTED: LayoutFaultNotice = LayoutFaultNotice { code: "layout.window.option-unsupported", token: "layout-window-option-unsupported", en: "This window does not offer this option.", de: "Dieses Fenster bietet diese Option nicht an." };
/// ❓️ A chrome option no window offers.
pub const WINDOW_OPTION_UNKNOWN: LayoutFaultNotice = LayoutFaultNotice { code: "layout.window.option-unknown", token: "layout-window-option-unknown", en: "This window option does not exist.", de: "Diese Fensteroption existiert nicht." };
/// 📄️ A page id the document does not hold.
pub const PAGE_UNKNOWN: LayoutFaultNotice = LayoutFaultNotice { code: "layout.page.unknown", token: "layout-page-unknown", en: "This page does not exist in the document.", de: "Diese Seite existiert im Dokument nicht." };
/// 🖊️ A page that already holds its Drawing.
pub const DRAWING_EXISTS: LayoutFaultNotice = LayoutFaultNotice { code: "layout.page.drawing-exists", token: "layout-page-drawing-exists", en: "This page already has a drawing. Clear it before creating a new one.", de: "Diese Seite hat bereits eine Zeichnung. Entferne sie, bevor du eine neue anlegst." };
/// 📌️ A command that needs a page named none and had none to derive.
pub const PAGE_REQUIRED: LayoutFaultNotice = LayoutFaultNotice { code: "layout.page.required", token: "layout-page-required", en: "Name the page this change applies to.", de: "Nenne die Seite, auf die sich diese Änderung bezieht." };
/// 📷️ A camera with a non-finite coordinate or a non-positive zoom.
pub const CAMERA_INVALID: LayoutFaultNotice = LayoutFaultNotice { code: "layout.camera.invalid", token: "layout-camera-invalid", en: "This camera position is not valid.", de: "Diese Kameraposition ist ungültig." };
/// 🎯️ A command that acts on the selection reached no selection.
pub const SELECTION_REQUIRED: LayoutFaultNotice = LayoutFaultNotice { code: "layout.selection.required", token: "layout-selection-required", en: "Select one or more frames first.", de: "Wähle zuerst einen oder mehrere Rahmen aus." };
/// 🔎️ A preflight issue that names neither a frame nor a page of the document.
pub const ISSUE_TARGET_UNKNOWN: LayoutFaultNotice = LayoutFaultNotice { code: "layout.preflight.issue-unknown", token: "layout-preflight-issue-unknown", en: "This preflight issue no longer points to a frame or page in the document.", de: "Dieses Preflight-Problem verweist auf keinen Rahmen und keine Seite im Dokument mehr." };
/// 🧭️ A transform verb with a gesture phase the app command does not admit.
pub const TRANSFORM_PHASE_INVALID: LayoutFaultNotice = LayoutFaultNotice { code: "layout.transform.phase-invalid", token: "layout-transform-phase-invalid", en: "This transform step is not valid here.", de: "Dieser Transformationsschritt ist hier nicht gültig." };
/// 🔒️ A page whose layers are all locked, so no frame can be added to it.
pub const LAYER_LOCKED: LayoutFaultNotice = LayoutFaultNotice { code: "layout.layer.locked", token: "layout-layer-locked", en: "Every layer of this page is locked. Unlock one first.", de: "Alle Ebenen dieser Seite sind gesperrt. Entsperre zuerst eine." };
/// 🧩️ A frame kind that neither the built-in tools nor the card registry offer.
pub const KIND_UNKNOWN: LayoutFaultNotice = LayoutFaultNotice { code: "layout.frame.kind-unknown", token: "layout-frame-kind-unknown", en: "This kind of frame is not available.", de: "Diese Rahmenart ist nicht verfügbar." };
/// 🔗️ An image frame with no linked asset to show.
pub const LINK_REQUIRED: LayoutFaultNotice = LayoutFaultNotice { code: "layout.frame.link-required", token: "layout-frame-link-required", en: "Choose a picture first; this document has no linked asset.", de: "Wähle zuerst ein Bild; dieses Dokument hat keine verknüpfte Datei." };
/// 🎛️ A card field that does not admit the written value.
pub const CARD_VALUE_INVALID: LayoutFaultNotice = LayoutFaultNotice { code: "layout.card.value-invalid", token: "layout-card-value-invalid", en: "This field does not accept that value.", de: "Dieses Feld nimmt diesen Wert nicht an." };
/// 📎️ A dropped file that no card or frame reads.
pub const MEDIA_UNSUPPORTED: LayoutFaultNotice = LayoutFaultNotice { code: "layout.card.media-unsupported", token: "layout-card-media-unsupported", en: "Layout cannot place this file type.", de: "Layout kann diesen Dateityp nicht platzieren." };
/// 📄️ A document file no importer can read.
pub const IMPORT_REFUSED: LayoutFaultNotice = LayoutFaultNotice { code: "layout.import.refused", token: "layout-import-refused", en: "This file could not be imported. It may be damaged or use something Layout cannot read.", de: "Diese Datei konnte nicht importiert werden. Sie ist möglicherweise beschädigt oder enthält etwas, das Layout nicht lesen kann." };
/// 🐘️ A document file beyond the import limits.
pub const IMPORT_TOO_LARGE: LayoutFaultNotice = LayoutFaultNotice { code: "layout.import.too-large", token: "layout-import-too-large", en: "This file is too large to import.", de: "Diese Datei ist zum Importieren zu groß." };
/// 🛑️ An import the person cancelled.
pub const IMPORT_CANCELLED: LayoutFaultNotice = LayoutFaultNotice { code: "layout.import.cancelled", token: "layout-import-cancelled", en: "The import was cancelled.", de: "Der Import wurde abgebrochen." };

/// 🎛️ An arrangement value no command offers.
pub const ARRANGEMENT_UNKNOWN: LayoutFaultNotice = LayoutFaultNotice { code: "layout.arrange.unknown", token: "layout-arrange-unknown", en: "This arrangement is not available.", de: "Diese Anordnung ist nicht verfügbar." };
/// ↔️ A distribution with fewer than three frames that may move.
pub const DISTRIBUTE_NEEDS_THREE: LayoutFaultNotice = LayoutFaultNotice { code: "layout.arrange.distribute-three", token: "layout-arrange-distribute-three", en: "Select at least three unlocked, visible frames to distribute.", de: "Wähle zum Verteilen mindestens drei entsperrte, sichtbare Rahmen aus." };
/// 👥️ Grouping needs two things that are not already one.
pub const GROUP_NEEDS_TWO: LayoutFaultNotice = LayoutFaultNotice { code: "layout.group.needs-two", token: "layout-group-needs-two", en: "Select at least two frames or groups to group.", de: "Wähle zum Gruppieren mindestens zwei Rahmen oder Gruppen aus." };
/// 🫧️ Ungrouping and renaming need a group.
pub const GROUP_REQUIRED: LayoutFaultNotice = LayoutFaultNotice { code: "layout.group.required", token: "layout-group-required", en: "Select a group first.", de: "Wähle zuerst eine Gruppe aus." };
/// 📄️ The only page of a document stays.
pub const LAST_PAGE: LayoutFaultNotice = LayoutFaultNotice { code: "layout.page.last", token: "layout-page-last", en: "The last page cannot be deleted.", de: "Die letzte Seite kann nicht gelöscht werden." };
/// ⬆️ The first page cannot move further up.
pub const PAGE_AT_START: LayoutFaultNotice = LayoutFaultNotice { code: "layout.page.at-start", token: "layout-page-at-start", en: "This is already the first page.", de: "Dies ist bereits die erste Seite." };
/// ⬇️ The last page cannot move further down.
pub const PAGE_AT_END: LayoutFaultNotice = LayoutFaultNotice { code: "layout.page.at-end", token: "layout-page-at-end", en: "This is already the last page.", de: "Dies ist bereits die letzte Seite." };

/// ⏭️ A page without an unlocked, visible frame to walk to.
pub const NOTHING_SELECTABLE: LayoutFaultNotice = LayoutFaultNotice { code: "layout.page.nothing-selectable", token: "layout-page-nothing-selectable", en: "This page has no unlocked, visible frame to select.", de: "Diese Seite hat keinen entsperrten, sichtbaren Rahmen zum Auswählen." };
/// 🧱️ A property the addressed frame kind does not have.
pub const FRAME_KIND_MISMATCH: LayoutFaultNotice = LayoutFaultNotice { code: "layout.frame.kind-mismatch", token: "layout-frame-kind-mismatch", en: "This property does not apply to this kind of frame.", de: "Diese Eigenschaft gilt nicht für diese Rahmenart." };
/// 🔢️ Text that is no number in the range the field admits.
pub const NUMBER_INVALID: LayoutFaultNotice = LayoutFaultNotice { code: "layout.value.number-invalid", token: "layout-value-number-invalid", en: "Enter a valid number within the range of this field.", de: "Gib eine gültige Zahl im Bereich dieses Felds ein." };
/// 📕️ A story id the document does not hold.
pub const STORY_UNKNOWN: LayoutFaultNotice = LayoutFaultNotice { code: "layout.story.unknown", token: "layout-story-unknown", en: "This story does not exist in the document.", de: "Diesen Textfluss gibt es im Dokument nicht." };
/// 🧵️ A next frame that would break the text flow.
pub const THREAD_INVALID: LayoutFaultNotice = LayoutFaultNotice { code: "layout.story.thread-invalid", token: "layout-story-thread-invalid", en: "Text can only flow on to another text frame of the same story that nothing else flows into, without loops.", de: "Text kann nur in einen anderen Textrahmen desselben Textflusses weiterlaufen, in den noch nichts läuft, und ohne Schleifen." };
/// 🔤️ A wrap mode layout does not support.
pub const WRAP_MODE_INVALID: LayoutFaultNotice = LayoutFaultNotice { code: "layout.frame.wrap-mode-invalid", token: "layout-frame-wrap-mode-invalid", en: "This text wrap mode is not supported.", de: "Dieser Umfließmodus wird nicht unterstützt." };
/// 🗄️ A parent page id the document does not hold.
pub const PARENT_UNKNOWN: LayoutFaultNotice = LayoutFaultNotice { code: "layout.page.parent-unknown", token: "layout-page-parent-unknown", en: "This parent page does not exist in the document.", de: "Diese Vorlagenseite gibt es im Dokument nicht." };
/// ⛓️ A link id the document does not hold.
pub const LINK_UNKNOWN: LayoutFaultNotice = LayoutFaultNotice { code: "layout.link.unknown", token: "layout-link-unknown", en: "This linked file does not exist in the document.", de: "Diese verknüpfte Datei gibt es im Dokument nicht." };
/// 📌️ A link a frame still shows.
pub const LINK_IN_USE: LayoutFaultNotice = LayoutFaultNotice { code: "layout.link.in-use", token: "layout-link-in-use", en: "A frame still uses this linked file.", de: "Ein Rahmen verwendet diese verknüpfte Datei noch." };
/// 📖️ A page-local edit of an inherited frame that only the shared controls make.
pub const PARENT_FRAME_SCOPE: LayoutFaultNotice = LayoutFaultNotice { code: "layout.parent-frame.scope", token: "layout-parent-frame-scope", en: "Use the shared parent-frame controls for this property.", de: "Verwende für diese Eigenschaft die Bedienelemente des gemeinsamen Vorlagenrahmens." };
/// 🗂️ A shared parent-frame field that does not admit the written value.
pub const PARENT_FRAME_INVALID: LayoutFaultNotice = LayoutFaultNotice { code: "layout.parent-frame.invalid", token: "layout-parent-frame-invalid", en: "The parent-frame field does not accept this value.", de: "Das Feld des Vorlagenrahmens nimmt diesen Wert nicht an." };
/// ⏳️ A draft of a text span whose content changed meanwhile.
pub const CHUNK_STALE: LayoutFaultNotice = LayoutFaultNotice { code: "layout.chunk.stale", token: "layout-chunk-stale", en: "Content changed after this part of the text was displayed. Refresh the editor and retry your change.", de: "Der Inhalt hat sich geändert, seit dieser Abschnitt angezeigt wurde. Lade den Editor neu und wiederhole die Änderung." };
/// ✂️ An editing span outside the content or off a character boundary.
pub const CHUNK_INVALID: LayoutFaultNotice = LayoutFaultNotice { code: "layout.chunk.invalid", token: "layout-chunk-invalid", en: "The editing span is invalid. Refresh the editor and retry.", de: "Der Bearbeitungsabschnitt ist ungültig. Lade den Editor neu und versuche es erneut." };
/// 🧾️ A data field that does not admit the written value.
pub const DICTIONARY_INVALID: LayoutFaultNotice = LayoutFaultNotice { code: "layout.dictionary.invalid", token: "layout-dictionary-invalid", en: "The data field does not accept this value.", de: "Das Datenfeld nimmt diesen Wert nicht an." };
/// 🧮️ A byte draft that is no sequence of hexadecimal pairs.
pub const BYTES_INVALID: LayoutFaultNotice = LayoutFaultNotice { code: "layout.bytes.invalid", token: "layout-bytes-invalid", en: "A byte draft must consist of complete hexadecimal byte pairs.", de: "Ein Byte-Entwurf besteht aus vollständigen hexadezimalen Bytepaaren." };
/// 🕳️ A catalogue drop whose source link the document does not hold.
pub const SOURCE_MISSING: LayoutFaultNotice = LayoutFaultNotice { code: "layout.catalogue.source-missing", token: "layout-catalogue-source-missing", en: "The source link is unavailable in this Layout document.", de: "Die Quellverknüpfung ist in diesem Layout-Dokument nicht verfügbar." };
/// 🎨️ A Drawing child change sent as a plain page field.
pub const DRAWING_CHILD_ROUTE: LayoutFaultNotice = LayoutFaultNotice { code: "layout.page.drawing-child-route", token: "layout-page-drawing-child-route", en: "This drawing is changed through its own drawing commands, not as a page field.", de: "Diese Zeichnung wird über ihre eigenen Zeichnungsbefehle geändert, nicht als Seitenfeld." };

/// 🔢️ A finite number, else {@link NUMBER_INVALID}.
pub fn number(value: &str) -> Result<f64, Fault> {
    value.trim().parse::<f64>().ok().filter(|number| number.is_finite()).ok_or_else(|| NUMBER_INVALID.fault())
}

/// 📏️ A finite number of at least `minimum`.
pub fn at_least(value: &str, minimum: f64) -> Result<f64, Fault> {
    number(value).and_then(|number| if number >= minimum { Ok(number) } else { Err(NUMBER_INVALID.fault()) })
}

/// ➕️ A finite number above zero.
pub fn positive(value: &str) -> Result<f64, Fault> {
    number(value).and_then(|number| if number > 0.0 { Ok(number) } else { Err(NUMBER_INVALID.fault()) })
}

/// 🧮️ A whole number from `minimum` up to `u32::MAX`.
pub fn whole(value: &str, minimum: u32) -> Result<u32, Fault> {
    at_least(value, f64::from(minimum)).and_then(|number| if number.fract() == 0.0 && number <= f64::from(u32::MAX) { Ok(number as u32) } else { Err(NUMBER_INVALID.fault()) })
}

/// 📥️ A file that could not be opened as a document.
pub const IMPORT_FAILED: LayoutFaultNotice = LayoutFaultNotice { code: "layout.import.failed", token: "layout-import-failed", en: "This file could not be opened as a layout.", de: "Diese Datei konnte nicht als Layout geöffnet werden." };
/// 📤️ A document that could not be written as a file.
pub const EXPORT_FAILED: LayoutFaultNotice = LayoutFaultNotice { code: "layout.export.failed", token: "layout-export-failed", en: "This layout could not be exported.", de: "Dieses Layout konnte nicht exportiert werden." };

/// 📏️ A page format or orientation no page takes.
pub const PAGE_FORMAT_UNKNOWN: LayoutFaultNotice = LayoutFaultNotice { code: "layout.page.format-unknown", token: "layout-page-format-unknown", en: "This page format or orientation does not exist.", de: "Dieses Seitenformat oder diese Ausrichtung gibt es nicht." };
/// 🔎️ A search without a text to look for.
pub const FIND_QUERY_REQUIRED: LayoutFaultNotice = LayoutFaultNotice { code: "layout.find.query-required", token: "layout-find-query-required", en: "Enter the text to find first.", de: "Gib zuerst den gesuchten Text ein." };

/// 🔎️ A search field the Find panel does not have.
pub const FIND_FIELD_UNKNOWN: LayoutFaultNotice = LayoutFaultNotice { code: "layout.find.field-unknown", token: "layout-find-field-unknown", en: "This search option does not exist.", de: "Diese Suchoption gibt es nicht." };

/// 🗣️ Every refusal above, for the notice registry.
pub const NOTICES: &[LayoutFaultNotice] = &[PAGE_FORMAT_UNKNOWN, FIND_QUERY_REQUIRED, FIND_FIELD_UNKNOWN, WINDOW_REQUIRED, WINDOW_STALE, WINDOW_KIND_REQUIRED, BLUEPRINT_REQUIRED, WINDOW_OPTION_UNSUPPORTED, WINDOW_OPTION_UNKNOWN, PAGE_UNKNOWN, DRAWING_EXISTS, PAGE_REQUIRED, CAMERA_INVALID, SELECTION_REQUIRED, ISSUE_TARGET_UNKNOWN, TRANSFORM_PHASE_INVALID, LAYER_LOCKED, KIND_UNKNOWN, LINK_REQUIRED, CARD_VALUE_INVALID, MEDIA_UNSUPPORTED, IMPORT_REFUSED, IMPORT_TOO_LARGE, IMPORT_CANCELLED, ARRANGEMENT_UNKNOWN, DISTRIBUTE_NEEDS_THREE, LAST_PAGE, PAGE_AT_START, PAGE_AT_END, NOTHING_SELECTABLE, FRAME_KIND_MISMATCH, NUMBER_INVALID, STORY_UNKNOWN, THREAD_INVALID, WRAP_MODE_INVALID, PARENT_UNKNOWN, LINK_UNKNOWN, LINK_IN_USE, PARENT_FRAME_SCOPE, PARENT_FRAME_INVALID, CHUNK_STALE, CHUNK_INVALID, DICTIONARY_INVALID, BYTES_INVALID, SOURCE_MISSING, DRAWING_CHILD_ROUTE, IMPORT_FAILED, EXPORT_FAILED];

/// 🚫️ Fault code of a canvas or authoring verb addressed to a window that is no mounted Blueprint.
pub const BLUEPRINT_REQUIRED_FAULT: &str = BLUEPRINT_REQUIRED.code;
