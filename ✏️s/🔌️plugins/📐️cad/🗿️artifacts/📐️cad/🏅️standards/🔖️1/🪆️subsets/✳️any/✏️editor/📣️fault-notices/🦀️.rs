//! 📣️ The bilingual notices of the faults the CAD import routes refuse with. See [`super`].

use semio_plugin::{Fault, FaultCode, FaultOrigin};
use semio_s_artifact_cad_cad_interaction::RefusalReason;
use semio_s_artifact_cad_cad_inferences::linked_edit::{CadLinkedEditOutcome, CadUnlinkWarning};
use semio_ui_locale::LocalizedLabel;
use std::sync::LazyLock;

/// 📣️ `(code, English, German)` of every CAD import notice; `{bytes}`, `{maximum}`, `{received}`, `{format}`, `{qid}`, `{pane}`, `{action}`, `{flag}` and `{revision}` are filled from the fault's params.
pub(crate) const CAD_IMPORT_NOTICE_TEXTS: [(&str, &str, &str); 44] = [
    ("app.history.foreign-step", "This step was made by someone else, so you cannot undo it.", "Dieser Schritt stammt von jemand anderem und kann deshalb nicht rückgängig gemacht werden."),
    ("app.selection.nothing-to-select", "There is nothing to select.", "Es gibt nichts auszuwählen."),
    ("app.history.nothing-to-undo", "Nothing to undo.", "Es gibt nichts rückgängig zu machen."),
    ("app.history.nothing-to-redo", "Nothing to redo.", "Es gibt nichts wiederherzustellen."),
    ("app.command.rejected", "This change was refused, and nothing was changed.", "Diese Änderung wurde abgelehnt, und nichts wurde geändert."),
    ("cad.edit.nothing-selected", "Nothing is selected. Select what to change first.", "Nichts ist ausgewählt. Wähle zuerst aus, was geändert werden soll."),
    ("cad.group.not-grouped", "No selected object belongs to a group.", "Kein ausgewähltes Objekt gehört zu einer Gruppe."),
    ("cad.object.locked", "A locked object cannot be changed. Unlock it first.", "Ein gesperrtes Objekt kann nicht geändert werden. Entsperre es zuerst."),
    ("cad.object.not-a-number", "Enter a number.", "Gib eine Zahl ein."),
    ("cad.document.too-many-objects", "This step creates {created} solids and the document would hold {total}; one step creates at most {step} and a document holds at most {document}. Nothing was changed.", "Dieser Schritt erzeugt {created} Körper und das Dokument enthielte {total}; ein Schritt erzeugt höchstens {step} und ein Dokument enthält höchstens {document}. Nichts wurde geändert."),
    ("cad.import.oversize", "This file holds {bytes} bytes; a CAD import accepts at most {maximum} bytes.", "Diese Datei enthält {bytes} Byte; ein CAD-Import akzeptiert höchstens {maximum} Byte."),
    ("cad.import.unknown-format", "This is not a supported CAD file. Use a STEP, IFC, glTF, GLB, OBJ, STL, PLY, DXF, DWG or spatial scene JSON file.", "Das ist keine unterstützte CAD-Datei. Verwende eine STEP-, IFC-, glTF-, GLB-, OBJ-, STL-, PLY-, DXF-, DWG- oder räumliche JSON-Szenendatei."),
    ("cad.import.unreadable", "This file could not be read as {format}.", "Diese Datei konnte nicht als {format} gelesen werden."),
    ("cad.import.memory", "This file of {bytes} bytes needs more memory than is free. Close other windows or use a smaller file.", "Diese Datei mit {bytes} Byte braucht mehr Speicher, als frei ist. Schließe andere Fenster oder verwende eine kleinere Datei."),
    ("cad.import.truncated", "The file ended after {received} of {bytes} bytes. Pick it again.", "Die Datei endete nach {received} von {bytes} Byte. Wähle sie erneut aus."),
    ("cad.import.stalled", "The import stopped making progress and was ended. Nothing was changed.", "Der Import kam nicht mehr voran und wurde beendet. Nichts wurde geändert."),
    ("cad.import.unknown-version", "This JSON file is version {revision} of the CAD document format, which this editor does not read. Update the application, or export the document again with this one. Nothing was changed.", "Diese JSON-Datei hat die Version {revision} des CAD-Dokumentformats, die dieser Editor nicht liest. Aktualisiere die Anwendung oder exportiere das Dokument erneut mit dieser. Nichts wurde geändert."),
    ("cad.import.nothing", "This file holds nothing to import. Nothing was changed.", "Diese Datei enthält nichts zum Importieren. Nichts wurde geändert."),
    ("cad.import.object-refused", "This object cannot be placed: the addressed pane has no model or already holds this object.", "Dieses Objekt kann nicht platziert werden: Der angesprochene Bereich hat kein Modell oder enthält dieses Objekt bereits."),
    ("cad.media.input-shape", "The geometry must arrive as text or bytes, not as an external address.", "Die Geometrie muss als Text oder Bytes eintreffen, nicht als externe Adresse."),
    ("cad.media.input-capacity", "The geometry file exceeds the CAD import limit.", "Die Geometriedatei überschreitet die Grenze des CAD-Imports."),
    ("cad.apply.transformation-unavailable", "\"{qid}\" cannot be applied: no derivation rule bakes this transformation into a pane model yet.", "\"{qid}\" kann nicht angewendet werden: Noch keine Ableitungsregel überträgt diese Transformation in ein Bereichsmodell."),
    ("cad.object.pane-uncomposed", "Objects cannot be added to the {pane} pane: it holds no model.", "Objekte können dem Bereich {pane} nicht hinzugefügt werden: Er enthält kein Modell."),
    ("cad.child-edit.pane-uncomposed", "This edit cannot be published: the {pane} pane holds no model.", "Diese Änderung kann nicht veröffentlicht werden: Der Bereich {pane} enthält kein Modell."),
    ("cad.child-edit.child-stale", "The {pane} model changed while this edit was being prepared. Repeat the edit.", "Das Modell im Bereich {pane} hat sich geändert, während diese Änderung vorbereitet wurde. Wiederhole die Änderung."),
    ("cad.child-edit.authority-refused", "This edit was not authorised for the {pane} model. Repeat the edit.", "Diese Änderung wurde für das Modell im Bereich {pane} nicht freigegeben. Wiederhole die Änderung."),
    ("cad.action.flag-value-required", "The action \"{action}\" requires the true-or-false value \"{flag}\" that it sets.", "Die Aktion \"{action}\" verlangt den Wahrheitswert \"{flag}\", den sie festlegt."),
    ("cad.link.models-unlinked", "This edit in \"{origin}\" cannot be carried into \"{model}\": the models are no longer linked.", "Diese Änderung in \"{origin}\" kann nicht in \"{model}\" übernommen werden: Die Modelle sind nicht mehr verknüpft."),
    ("cad.link.edit-refused", "This edit cannot be carried out: it names a primitive or a model that the model space does not hold.", "Diese Änderung kann nicht ausgeführt werden: Sie nennt ein Primitiv oder ein Modell, das der Modellraum nicht enthält."),
    ("cad.export.empty-pane", "The current pane has no solid to export.", "Der aktuelle Bereich enthält keinen Volumenkörper zum Exportieren."),
    ("cad.export.empty-selection", "Nothing is selected in this window. Select objects, or export the whole document.", "In diesem Fenster ist nichts ausgewählt. Wähle Objekte aus oder exportiere das ganze Dokument."),
    ("cad.export.unknown-format", "\"{format}\" is not an export format this editor offers. Choose one of the listed formats.", "\"{format}\" ist kein Exportformat, das dieser Editor anbietet. Wähle eines der aufgelisteten Formate."),
    ("cad.export.pdf-unavailable", "PDF export is not available. Export SVG and print it to PDF from your browser or viewer.", "PDF-Export ist nicht verfügbar. Exportiere SVG und drucke es im Browser oder Betrachter als PDF."),
    ("cad.export.drawing-too-large", "This model is too large for one line drawing. Export fewer objects, or export STEP, IFC or glTF.", "Dieses Modell ist für eine einzelne Strichzeichnung zu groß. Exportiere weniger Objekte oder exportiere STEP, IFC oder glTF."),
    ("cad.export.invalid-mode", "This CAD export mode is unavailable.", "Dieser CAD-Exportmodus ist nicht verfügbar."),
    ("cad.export.spatial-unsupported", "The CAD selection contains geometry that this file cannot represent.", "Die CAD-Auswahl enthält Geometrie, die dieses Dateiformat nicht darstellen kann."),
    ("cad.pane.unreadable", "The {pane} pane cannot be read, so nothing is changed or exported. Update the application or restore the pane from history.", "Der Bereich {pane} kann nicht gelesen werden, daher wird nichts geändert oder exportiert. Aktualisiere die Anwendung oder stelle den Bereich aus dem Verlauf wieder her."),
    ("cad.view.selection-required", "Select an object in this window first.", "Wähle zuerst ein Objekt in diesem Fenster aus."),
    ("cad.view.nothing-to-frame", "This window shows no object to frame.", "Dieses Fenster zeigt kein Objekt zum Einpassen."),
    ("cad.view.isolation-too-large", "This window holds too many objects to isolate. Hide objects or use layers instead.", "Dieses Fenster enthält zu viele Objekte zum Isolieren. Blende stattdessen Objekte aus oder nutze Ebenen."),
    ("cad.view.unknown-value", "This view setting does not exist.", "Diese Ansichtseinstellung gibt es nicht."),
    ("cad.clipboard.unportable", "Nothing was copied or removed: the geometry of a selected object cannot be carried on the clipboard.", "Nichts wurde kopiert oder entfernt: Die Geometrie eines ausgewählten Objekts kann nicht in die Zwischenablage übernommen werden."),
    ("cad.clipboard.too-large", "Nothing was copied or removed: the selection is too large for the clipboard. Select fewer objects.", "Nichts wurde kopiert oder entfernt: Die Auswahl ist zu groß für die Zwischenablage. Wähle weniger Objekte aus."),
    ("cad.clipboard.uncomposed", "Nothing was pasted: this pane holds no model.", "Nichts wurde eingefügt: Dieser Bereich enthält kein Modell."),
];

/// 🎛️ The refused parameter edits say what the tool that builds the shape says: one `cad.shape.<reason>` notice each.
static NOTICES: LazyLock<Vec<(&'static str, LocalizedLabel)>> = LazyLock::new(|| {
    let shapes = RefusalReason::ALL.iter().map(|reason| (&*Box::leak(format!("cad.shape.{}", reason.code()).into_boxed_str()), reason.label()));
    CAD_IMPORT_NOTICE_TEXTS.iter().map(|(code, en, de)| (*code, LocalizedLabel::native(*en, *de))).chain(shapes).collect()
});

pub fn cad_fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    &NOTICES
}

/// 🔗️ The typed fault a linked edit raises for a model it could not carry the edit into; its `{origin}` and `{model}` fill the bilingual notice `cad.link.models-unlinked`.
pub fn cad_unlink_fault(warning: &CadUnlinkWarning) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(warning.code), format!("{}: the edit in {} cannot reach {}", warning.code, warning.origin_model_id, warning.model_id))
        .with_param("origin", warning.origin_model_id.as_str())
        .with_param("model", warning.model_id.as_str())
}

/// 🔗️ One [`cad_unlink_fault`] per model the linked edit could not be carried into, in outcome order.
pub fn cad_unlink_faults(outcome: &CadLinkedEditOutcome) -> Vec<Fault> {
    outcome.warnings.iter().map(cad_unlink_fault).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlink_fault_carries_notice_code_and_both_models() {
        let warning = CadUnlinkWarning { code: "cad.link.models-unlinked", origin_model_id: "shape".into(), model_id: "energy".into(), primitive_ids: vec![] };
        let fault = cad_unlink_fault(&warning);
        let (_, en, de) = CAD_IMPORT_NOTICE_TEXTS.iter().find(|(code, _, _)| *code == warning.code).expect("notice registered");
        assert!(en.contains("{origin}") && en.contains("{model}") && de.contains("{origin}") && de.contains("{model}"));
        assert!(cad_fault_notices().iter().any(|(code, _)| *code == warning.code));
        assert!(format!("{fault:?}").contains("energy") && format!("{fault:?}").contains("shape"));
        let outcome = CadLinkedEditOutcome { edited: Vec::new(), warnings: vec![warning.clone(), warning] };
        assert_eq!(cad_unlink_faults(&outcome).len(), 2);
        assert!(CAD_IMPORT_NOTICE_TEXTS.iter().any(|(code, _, _)| *code == "cad.link.edit-refused"));
    }
}
