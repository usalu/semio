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

/// 📥️ A file that could not be opened as a document.
pub const IMPORT_FAILED: LayoutFaultNotice = LayoutFaultNotice { code: "layout.import.failed", token: "layout-import-failed", en: "This file could not be opened as a layout.", de: "Diese Datei konnte nicht als Layout geöffnet werden." };
/// 📤️ A document that could not be written as a file.
pub const EXPORT_FAILED: LayoutFaultNotice = LayoutFaultNotice { code: "layout.export.failed", token: "layout-export-failed", en: "This layout could not be exported.", de: "Dieses Layout konnte nicht exportiert werden." };

/// 🗣️ Every refusal above, for the notice registry.
pub const NOTICES: &[LayoutFaultNotice] = &[WINDOW_REQUIRED, WINDOW_STALE, WINDOW_KIND_REQUIRED, BLUEPRINT_REQUIRED, WINDOW_OPTION_UNSUPPORTED, WINDOW_OPTION_UNKNOWN, PAGE_UNKNOWN, DRAWING_EXISTS, PAGE_REQUIRED, CAMERA_INVALID, SELECTION_REQUIRED, ISSUE_TARGET_UNKNOWN, TRANSFORM_PHASE_INVALID, LAYER_LOCKED, KIND_UNKNOWN, LINK_REQUIRED, CARD_VALUE_INVALID, MEDIA_UNSUPPORTED, IMPORT_FAILED, EXPORT_FAILED];

/// 🚫️ Fault code of a canvas or authoring verb addressed to a window that is no mounted Blueprint.
pub const BLUEPRINT_REQUIRED_FAULT: &str = BLUEPRINT_REQUIRED.code;
