//! 🚫️ Coded, localized refusals of Terrain commands, window settings and workflow inputs.

use semio_plugin::{Fault, FaultCode, FaultOrigin};
use semio_ui_locale::LocalizedLabel;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Refusal { GridInput, GridBounds, ElevationInput, ElevationStroke, ElevationStrokeLimit, ElevationCancelled, ElevationRejected, ElevationSampleMissing, ElevationSourceRequired, GradingRegionRequired, GradingHeight, GradingRegionMissing, GradingRegionInvalid, GradingRegionSize, GradingPoint, CommandSize, Example, MediaElevation, MediaMap, MediaInput, Camera, Action }

use Refusal::*;

const TABLE: [(Refusal, &str, &str, &str); 22] = [
    (GridInput, "gis.terrain.grid.input", "Check the grid bounds, the sizes from 2 to 129 and the initial height.", "Prüfe die Rastergrenzen, die Größen von 2 bis 129 und die Starthöhe."),
    (GridBounds, "gis.terrain.grid.bounds", "The west edge must lie west of the east edge and the south edge below the north edge, inside WGS84.", "Der westliche Rand muss westlich des östlichen Randes liegen, der südliche unterhalb des nördlichen, innerhalb von WGS84."),
    (ElevationInput, "gis.terrain.elevation.input", "Check the elevation edit values.", "Prüfe die Werte der Höhenbearbeitung."),
    (ElevationStroke, "gis.terrain.elevation.stroke", "The brush stroke is invalid.", "Der Pinselstrich ist ungültig."),
    (ElevationStrokeLimit, "gis.terrain.elevation.stroke-limit", "The brush stroke is too large. Use a smaller radius or a shorter stroke.", "Der Pinselstrich ist zu groß. Verwende einen kleineren Radius oder einen kürzeren Strich."),
    (ElevationCancelled, "gis.terrain.elevation.cancelled", "The brush stroke was cancelled.", "Der Pinselstrich wurde abgebrochen."),
    (ElevationRejected, "gis.terrain.elevation.rejected", "The elevation grid cannot take this edit. Check the position, radius and value.", "Das Höhenraster kann diese Bearbeitung nicht übernehmen. Prüfe Position, Radius und Wert."),
    (ElevationSampleMissing, "gis.terrain.elevation.sample-missing", "This sample has no height. Fill the missing samples first.", "Dieser Rasterpunkt hat keine Höhe. Fülle zuerst die fehlenden Rasterpunkte."),
    (ElevationSourceRequired, "gis.terrain.elevation.source-required", "Create or import an elevation grid first.", "Erstelle oder importiere zuerst ein Höhenraster."),
    (GradingRegionRequired, "gis.terrain.grading.region-required", "Choose a region to grade.", "Wähle eine Region zum Nivellieren."),
    (GradingHeight, "gis.terrain.grading.height", "Enter a target height in metres.", "Gib eine Zielhöhe in Metern ein."),
    (GradingRegionMissing, "gis.terrain.grading.region-missing", "The region was not found.", "Die Region wurde nicht gefunden."),
    (GradingRegionInvalid, "gis.terrain.grading.region-invalid", "The region has no usable outline.", "Die Region hat keinen verwendbaren Umriss."),
    (GradingRegionSize, "gis.terrain.grading.region-size", "The region has more than 512 vertices.", "Die Region hat mehr als 512 Stützpunkte."),
    (GradingPoint, "gis.terrain.grading.point", "Click a stored height inside a region, or drag from a stored height across regions.", "Klicke auf einen gespeicherten Höhenpunkt innerhalb einer Region oder ziehe von einem gespeicherten Höhenpunkt über Regionen."),
    (CommandSize, "gis.terrain.command.size", "The input is too large.", "Die Eingabe ist zu groß."),
    (Example, "gis.terrain.example.unknown", "This example is not available.", "Dieses Beispiel ist nicht verfügbar."),
    (MediaElevation, "gis.terrain.media.elevation", "The incoming elevation source does not fit the terrain grid.", "Die eingehende Höhenquelle passt nicht zum Geländeraster."),
    (MediaMap, "gis.terrain.media.map", "The incoming map cannot be read.", "Die eingehende Karte kann nicht gelesen werden."),
    (MediaInput, "gis.terrain.media.input", "The terrain accepts only elevation and map inputs.", "Das Gelände nimmt nur Höhen- und Karteneingänge an."),
    (Camera, "gis.terrain.camera.invalid", "The camera position is invalid.", "Die Kameraposition ist ungültig."),
    (Action, "gis.terrain.action.unknown", "This action is not available for the terrain.", "Diese Aktion ist für das Gelände nicht verfügbar."),
];

impl Refusal {
    /// 🩹️ The localized refusal of an elevation edit the grid turned down.
    pub(crate) fn elevation(error: semio_framework_value::ValueError) -> Fault {
        let refusal = if error.message == "gis-terrain-elevation-sample-is-missing" { ElevationSampleMissing } else { ElevationRejected };
        refusal.fault().with_param("detail", error.message.into_owned())
    }

    pub(crate) fn fault(self) -> Fault {
        let (_, code, en, _) = TABLE[self as usize];
        Fault::new(FaultOrigin::App, FaultCode::new(code), en)
    }
}

/// 🔔️ Registers every refusal in both supported locales.
pub(crate) fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<[(&'static str, LocalizedLabel); 22]> = std::sync::LazyLock::new(|| TABLE.map(|(_, code, en, de)| (code, LocalizedLabel::native(en, de))));
    NOTICES.as_slice()
}
