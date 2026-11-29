//! 📣️ The bilingual notices of the faults the CAD import routes refuse with. See [`super`].

use semio_ui_locale::LocalizedLabel;
use std::sync::LazyLock;

/// 📣️ `(code, English, German)` of every CAD import notice; `{name}`, `{bytes}`, `{maximum}`, `{format}`, `{qid}`, `{pane}`, `{action}` and `{flag}` are filled from the fault's params.
pub(crate) const CAD_IMPORT_NOTICE_TEXTS: [(&str, &str, &str); 10] = [
    ("cad.import.oversize", "\"{name}\" holds {bytes} bytes; a CAD import accepts at most {maximum} bytes.", "\"{name}\" enthält {bytes} Byte; ein CAD-Import akzeptiert höchstens {maximum} Byte."),
    ("cad.import.unknown-format", "\"{name}\" is not a supported CAD file. Use a STEP, OBJ, STL, GLB, DWG or spatial scene JSON file.", "\"{name}\" ist keine unterstützte CAD-Datei. Verwende eine STEP-, OBJ-, STL-, GLB-, DWG- oder räumliche JSON-Szenendatei."),
    ("cad.import.unreadable", "\"{name}\" could not be read as {format}.", "\"{name}\" konnte nicht als {format} gelesen werden."),
    ("cad.import.object-refused", "\"{name}\" cannot be placed: the addressed pane has no model or already holds this object.", "\"{name}\" kann nicht platziert werden: Der angesprochene Bereich hat kein Modell oder enthält dieses Objekt bereits."),
    ("cad.media.input-shape", "The geometry must arrive as text or bytes, not as an external address.", "Die Geometrie muss als Text oder Bytes eintreffen, nicht als externe Adresse."),
    ("cad.media.input-capacity", "The geometry file exceeds the CAD import limit.", "Die Geometriedatei überschreitet die Grenze des CAD-Imports."),
    ("cad.apply.transformation-unavailable", "\"{qid}\" cannot be applied: no derivation rule bakes this transformation into a pane model yet.", "\"{qid}\" kann nicht angewendet werden: Noch keine Ableitungsregel überträgt diese Transformation in ein Bereichsmodell."),
    ("cad.object.pane-uncomposed", "Objects cannot be added to the {pane} pane: it holds no model.", "Objekte können dem Bereich {pane} nicht hinzugefügt werden: Er enthält kein Modell."),
    ("cad.action.flag-value-required", "The action \"{action}\" requires the true-or-false value \"{flag}\" that it sets.", "Die Aktion \"{action}\" verlangt den Wahrheitswert \"{flag}\", den sie festlegt."),
    ("cad.export.empty-pane", "The current pane has no solid to export.", "Der aktuelle Bereich enthält keinen Volumenkörper zum Exportieren."),
];

static NOTICES: LazyLock<Vec<(&'static str, LocalizedLabel)>> = LazyLock::new(|| CAD_IMPORT_NOTICE_TEXTS.iter().map(|(code, en, de)| (*code, LocalizedLabel::native(*en, *de))).collect());

pub(crate) fn cad_fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    &NOTICES
}
