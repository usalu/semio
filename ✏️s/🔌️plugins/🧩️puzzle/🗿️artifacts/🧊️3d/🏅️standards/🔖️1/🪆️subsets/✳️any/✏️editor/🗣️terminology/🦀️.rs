//! 📖️ terminology×locale combination is compile-checked by `semio_plugin::app_labels!`
//! 🗣️ Puzzle 3d play app — the complete UI label set: one field per label, so every
//! (see ticket 26/08/03/COMPILE-TIME-CHECKED-UI-LABELS-ACROSS-LOCALE-TERMINOLOGY-AND-BRAND).

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_os_kernel as vcs;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_puzzle_3d_model::BrushSuggestionsRunCounter;

use semio_s_artifact_puzzle_3d_model::BrushSuggestionsRunReason;

use semio_s_artifact_puzzle_3d_model::BrushSuggestionsRunStage;

use semio_s_artifact_puzzle_3d_model::FillRunCounter;

use semio_s_artifact_puzzle_3d_model::FillRunReason;

use semio_s_artifact_puzzle_3d_model::FillRunStage;
use semio_ui_locale::AppLabels;
use semio_ui_locale::LabelText;
use semio_ui_locale::Locale;
use semio_ui_locale::LocalizedLabel;
use semio_ui_locale::Terminology;
use semio_framework_tool_run::ToolRunCounterDefinition;
use semio_framework_tool_run::ToolRunReasonDefinition;
use semio_framework_tool_run::ToolRunStageDefinition;
use semio_framework_tool_run::ToolRunVerdict;

//#region 🔖️Labels
semio_ui_locale::app_labels! {
    /// 🗣️ Complete UI label set for the 3d app; one field per label, all four locale×terminology cells required.
    pub struct Puzzle3dLabels {
        objects: native_en "Objects", native_de "Objekte", reuse_en "Building components", reuse_de "Baukomponenten";
        object: native_en "Object", native_de "Objekt", reuse_en "Building component", reuse_de "Baukomponente";
        representations: native_en "Representations", native_de "Darstellungen", reuse_en "Representations", reuse_de "Darstellungen";
        vortices: native_en "Vortices", native_de "Vortices", reuse_en "Connection points", reuse_de "Verbindungspunkte";
        vortex: native_en "Vortex", native_de "Vortex", reuse_en "Connection point", reuse_de "Verbindungspunkt";
        attractions: native_en "Attractions", native_de "Anziehungen", reuse_en "Connections", reuse_de "Verbindungen";
        attraction: native_en "Attraction", native_de "Anziehung", reuse_en "Connection", reuse_de "Verbindung";
        cables: native_en "Cables", native_de "Kabel", reuse_en "Cables", reuse_de "Kabel";
        references: native_en "References", native_de "Referenzen", reuse_en "References", reuse_de "Referenzen";
        reference: native_en "Reference", native_de "Referenz", reuse_en "Reference", reuse_de "Referenz";
        target_volumes: native_en "Target Volumes", native_de "Zielvolumina", reuse_en "Target Volumes", reuse_de "Zielvolumina";
        target_volume: native_en "Target Volume", native_de "Zielvolumen", reuse_en "Target Volume", reuse_de "Zielvolumen";
        window_main: native_en "Puzzle 3D", native_de "Puzzle 3D", reuse_en "Aggregator", reuse_de "Aggregator";
        example_concrete_forest: native_en "Concrete Forest", native_de "Betonwald", reuse_en "Abbau Aufbau", reuse_de "Abbau Aufbau";
        fill: native_en "Fill", native_de "Füllen", reuse_en "Fill", reuse_de "Füllen";
        count: native_en "Count", native_de "Anzahl", reuse_en "Count", reuse_de "Anzahl";
        brush: native_en "Brush", native_de "Pinsel", reuse_en "Brush", reuse_de "Pinsel";
        move_flag: native_en "Move", native_de "Verschieben", reuse_en "Move", reuse_de "Verschieben";
        rotate_flag: native_en "Rotate", native_de "Drehen", reuse_en "Rotate", reuse_de "Drehen";
        volume_brush: native_en "Volume Brush", native_de "Volumenpinsel", reuse_en "Volume Brush", reuse_de "Volumenpinsel";
        voxel: native_en "Voxel", native_de "Voxel", reuse_en "Voxel", reuse_de "Voxel";
        width: native_en "Width", native_de "Breite", reuse_en "Width", reuse_de "Breite";
        depth: native_en "Depth", native_de "Tiefe", reuse_en "Depth", reuse_de "Tiefe";
        height: native_en "Height", native_de "Höhe", reuse_en "Height", reuse_de "Höhe";
        placement: native_en "Placement", native_de "Platzierung", reuse_en "Placement", reuse_de "Platzierung";
        placement_rejected: native_en "Placement rejected — it cuts into another object deeper than the contact tolerance", native_de "Platzierung abgelehnt — sie dringt tiefer als die Kontakttoleranz in ein anderes Objekt ein", reuse_en "Placement rejected — it cuts into another object deeper than the contact tolerance", reuse_de "Platzierung abgelehnt — sie dringt tiefer als die Kontakttoleranz in ein anderes Objekt ein";
        placement_unavailable: native_en "No placement available here", native_de "Hier ist keine Platzierung möglich", reuse_en "No placement available here", reuse_de "Hier ist keine Platzierung möglich";
        placement_occupied: native_en "That connection point is already taken", native_de "Dieser Verbindungspunkt ist bereits belegt", reuse_en "That connection point is already taken", reuse_de "Dieser Verbindungspunkt ist bereits belegt";
        nothing_selected: native_en "Nothing is selected", native_de "Es ist nichts ausgewählt", reuse_en "Nothing is selected", reuse_de "Es ist nichts ausgewählt";
        selection_locked: native_en "Selection is locked", native_de "Die Auswahl ist gesperrt", reuse_en "Selection is locked", reuse_de "Die Auswahl ist gesperrt";
        target_volume_origin_required: native_en "Point at the ground plane to place a target volume", native_de "Zeigen Sie auf die Bodenebene, um ein Zielvolumen zu platzieren", reuse_en "Point at the ground plane to place a target volume", reuse_de "Zeigen Sie auf die Bodenebene, um ein Zielvolumen zu platzieren";
        import_invalid: native_en "That file is not a puzzle 3D artifact", native_de "Diese Datei ist kein Puzzle-3D-Artefakt", reuse_en "That file is not a puzzle 3D artifact", reuse_de "Diese Datei ist kein Puzzle-3D-Artefakt";
        import_catalog_invalid: native_en "Could not read the Puzzle 3D catalog or its mesh attachments.", native_de "Der Puzzle-3D-Katalog oder seine Mesh-Dateien konnten nicht gelesen werden.", reuse_en "Could not read the Puzzle 3D catalog or its mesh attachments.", reuse_de "Der Puzzle-3D-Katalog oder seine Mesh-Dateien konnten nicht gelesen werden.";
        import_too_large: native_en "That file is larger than one import may carry", native_de "Diese Datei ist größer als ein Import tragen kann", reuse_en "That file is larger than one import may carry", reuse_de "Diese Datei ist größer als ein Import tragen kann";
        export_snapshot: native_en "Export", native_de "Exportieren", reuse_en "Export", reuse_de "Exportieren";
        import_snapshot: native_en "Import", native_de "Importieren", reuse_en "Import", reuse_de "Importieren";
        show: native_en "Show", native_de "Anzeigen", reuse_en "Show", reuse_de "Anzeigen";
        hide: native_en "Hide", native_de "Ausblenden", reuse_en "Hide", reuse_de "Ausblenden";
        lock: native_en "Lock", native_de "Sperren", reuse_en "Lock", reuse_de "Sperren";
        unlock: native_en "Unlock", native_de "Entsperren", reuse_en "Unlock", reuse_de "Entsperren";
        always: native_en "Always", native_de "Immer", reuse_en "Always", reuse_de "Immer";
        selected: native_en "Selected", native_de "Auswahl", reuse_en "Selected", reuse_de "Auswahl";
        selected_count: native_en "selected", native_de "ausgewählt", reuse_en "selected", reuse_de "ausgewählt";
        vortex_show: native_en "Vortex Show", native_de "Vortex-Anzeige", reuse_en "Show connection points", reuse_de "Verbindungspunkte anzeigen";
        outwards: native_en "Outwards", native_de "Auswärts", reuse_en "Outwards", reuse_de "Auswärts";
        inwards: native_en "Inwards", native_de "Einwärts", reuse_en "Inwards", reuse_de "Einwärts";
        vortex_direction: native_en "Vortex Direction", native_de "Vortex-Richtung", reuse_en "Connection point direction", reuse_de "Richtung der Verbindungspunkte";
        distribution: native_en "Distribution", native_de "Verteilung", reuse_en "Distribution", reuse_de "Verteilung";
        suggest_objects: native_en "Suggest objects", native_de "Objekte vorschlagen", reuse_en "Suggest building components", reuse_de "Baukomponenten vorschlagen";
        duplicate: native_en "Duplicate", native_de "Duplizieren", reuse_en "Duplicate", reuse_de "Duplizieren";
        select_same_kind: native_en "Select all of same kind", native_de "Alle gleicher Art auswählen", reuse_en "Select all of same kind", reuse_de "Alle gleicher Art auswählen";
        zoom_to_selection: native_en "Zoom to selection", native_de "Zur Auswahl zoomen", reuse_en "Zoom to selection", reuse_de "Zur Auswahl zoomen";
        delete: native_en "Delete", native_de "Löschen", reuse_en "Delete", reuse_de "Löschen";
        select: native_en "Select", native_de "Auswählen", reuse_en "Select", reuse_de "Auswählen";
        rectangle: native_en "Rectangle", native_de "Rechteck", reuse_en "Rectangle", reuse_de "Rechteck";
        lasso: native_en "Lasso", native_de "Lasso", reuse_en "Lasso", reuse_de "Lasso";
        selective: native_en "Selective", native_de "Selektiv", reuse_en "Selective", reuse_de "Selektiv";
        additive: native_en "Additive", native_de "Additiv", reuse_en "Additive", reuse_de "Additiv";
        subtractive: native_en "Subtractive", native_de "Subtraktiv", reuse_en "Subtractive", reuse_de "Subtraktiv";
        invertive: native_en "Invertive", native_de "Invertierend", reuse_en "Invertive", reuse_de "Invertierend";
        lod: native_en "LOD", native_de "Detailstufe", reuse_en "LOD", reuse_de "Detailstufe";
        auto_zoom: native_en "Auto zoom", native_de "Automatischer Zoom", reuse_en "Auto zoom", reuse_de "Automatischer Zoom";
        depth_variable: native_en "Depth-variable", native_de "Tiefenvariabel", reuse_en "Depth-variable", reuse_de "Tiefenvariabel";
        grid: native_en "Grid", native_de "Raster", reuse_en "Grid", reuse_de "Raster";
        visible: native_en "Visible", native_de "Sichtbar", reuse_en "Visible", reuse_de "Sichtbar";
        snap: native_en "Snap", native_de "Fang", reuse_en "Snap", reuse_de "Fang";
        spacing: native_en "Spacing", native_de "Abstand", reuse_en "Spacing", reuse_de "Abstand";
        contact_tolerance: native_en "Contact tolerance (m)", native_de "Kontakttoleranz (m)", reuse_en "Contact tolerance (m)", reuse_de "Kontakttoleranz (m)";
        id: native_en "Id", native_de "Id", reuse_en "Id", reuse_de "Id";
        label: native_en "Label", native_de "Bezeichnung", reuse_en "Label", reuse_de "Bezeichnung";
        kind: native_en "Kind", native_de "Art", reuse_en "Kind", reuse_de "Art";
        origin: native_en "Origin", native_de "Ursprung", reuse_en "Origin", reuse_de "Ursprung";
        orientation: native_en "Orientation", native_de "Orientierung", reuse_en "Orientation", reuse_de "Orientierung";
        scale: native_en "Scale", native_de "Skalierung", reuse_en "Scale", reuse_de "Skalierung";
        mesh_url: native_en "Mesh Url", native_de "Mesh-URL", reuse_en "Mesh Url", reuse_de "Mesh-URL";
        hidden: native_en "Hidden", native_de "Ausgeblendet", reuse_en "Hidden", reuse_de "Ausgeblendet";
        locked: native_en "Locked", native_de "Gesperrt", reuse_en "Locked", reuse_de "Gesperrt";
        yes: native_en "Yes", native_de "Ja", reuse_en "Yes", reuse_de "Ja";
        no: native_en "No", native_de "Nein", reuse_en "No", reuse_de "Nein";
        full_id: native_en "Full Id", native_de "Vollständige Id", reuse_en "Full Id", reuse_de "Vollständige Id";
        vortex_kind: native_en "Vortex Kind", native_de "Vortex-Art", reuse_en "Connection point kind", reuse_de "Verbindungspunkt-Art";
        position: native_en "Position", native_de "Position", reuse_en "Position", reuse_de "Position";
        direction: native_en "Direction", native_de "Richtung", reuse_en "Direction", reuse_de "Richtung";
        radius: native_en "Radius", native_de "Radius", reuse_en "Radius", reuse_de "Radius";
        attracting: native_en "Attracting", native_de "Anziehend", reuse_en "Host connection point", reuse_de "Wirts-Verbindungspunkt";
        attracted: native_en "Attracted", native_de "Angezogen", reuse_en "Guest connection point", reuse_de "Gast-Verbindungspunkt";
        gap: native_en "Gap", native_de "Spalt", reuse_en "Gap", reuse_de "Spalt";
        shift: native_en "Shift", native_de "Verschiebung", reuse_en "Shift", reuse_de "Verschiebung";
        rise: native_en "Rise", native_de "Anstieg", reuse_en "Rise", reuse_de "Anstieg";
        rotation_deg: native_en "Rotation (°)", native_de "Drehung (°)", reuse_en "Rotation (°)", reuse_de "Drehung (°)";
        turn_deg: native_en "Turn (°)", native_de "Drehung um Achse (°)", reuse_en "Turn (°)", reuse_de "Drehung um Achse (°)";
        tilt_deg: native_en "Tilt (°)", native_de "Neigung (°)", reuse_en "Tilt (°)", reuse_de "Neigung (°)";
        source_url: native_en "Source Url", native_de "Quell-URL", reuse_en "Source Url", reuse_de "Quell-URL";
        media_kind: native_en "Media Kind", native_de "Medienart", reuse_en "Media Kind", reuse_de "Medienart";
        settings: native_en "Settings", native_de "Einstellungen", reuse_en "Settings", reuse_de "Einstellungen";
        selection_mode: native_en "Selection Mode", native_de "Auswahlmodus", reuse_en "Selection Mode", reuse_de "Auswahlmodus";
        proximity_radius: native_en "Proximity Radius", native_de "Näheradius", reuse_en "Proximity Radius", reuse_de "Näheradius";
        chunk_size: native_en "Chunk Size", native_de "Blockgröße", reuse_en "Chunk Size", reuse_de "Blockgröße";
        schema: native_en "Schema", native_de "Schema", reuse_en "Schema", reuse_de "Schema";
        domain: native_en "Domain", native_de "Domäne", reuse_en "Domain", reuse_de "Domäne";
    }
}
//#endregion 🔖️Labels

//#region 🔖️Locale
/// 🚦️ The only label axes this app admits: the four region-tolerant locale tags it has authored an
/// `app_labels!` cell for, crossed with the two terminology ids. Every other tag is refused — per
/// CLAUDE.md this UI has no default language, so an unauthored axis must never fall back to English
/// or to native terminology, and the caller has to surface `ui.localization.unsupported` instead.
pub fn puzzle3d_label_axes(locale_tag: &str, terminology_tag: &str) -> Option<(Locale, Terminology)> {
    match (locale_tag, terminology_tag) {
        ("en" | "en-US", "native") => Some((Locale::En, Terminology::Native)),
        ("en" | "en-US", "reuse") => Some((Locale::En, Terminology::Reuse)),
        ("de" | "de-DE", "native") => Some((Locale::De, Terminology::Native)),
        ("de" | "de-DE", "reuse") => Some((Locale::De, Terminology::Reuse)),
        _ => None,
    }
}

/// 🗣️ Resolves the active label set from the canonical host view axes, failing closed through
/// [`puzzle3d_label_axes`] whenever the host names an axis this app never authored.
pub fn puzzle3d_labels(view_state: &semio_plugin::ViewModel) -> Option<&'static Puzzle3dLabels> {
    let (locale, terminology) = puzzle3d_label_axes(view_state.locale.as_str(), view_state.terminology.as_str())?;
    Some(Puzzle3dLabels::labels(locale, terminology))
}

/// 🗺️ Builds a full locale×terminology `LocalizedLabel` from one `Puzzle3dLabels` field, reusing the
/// field's own terminology-aware text instead of re-authoring it at the manifest call site (e.g. the
/// "Puzzle 3D"/"Aggregator" window title, or the "Concrete Forest"/"Abbau Aufbau" example name).
pub fn puzzle3d_localized(field: impl Fn(&Puzzle3dLabels) -> LabelText) -> LocalizedLabel {
    LocalizedLabel::from_fn(move |terminology, locale| field(Puzzle3dLabels::labels(locale, terminology)).as_str().to_string())
}

/// 🗺️ Builds a full locale×terminology `LocalizedLabel` whose English/German manifest phrasing wraps
/// one terminology-aware `Puzzle3dLabels` word (e.g. "Add {object}" / "{object} hinzufügen").
pub fn puzzle3d_localized_phrase(field: impl Fn(&Puzzle3dLabels) -> LabelText, en: impl Fn(&str) -> String + 'static, de: impl Fn(&str) -> String + 'static) -> LocalizedLabel {
    LocalizedLabel::from_fn(move |terminology, locale| {
        let word = field(Puzzle3dLabels::labels(locale, terminology)).as_str();
        match locale {
            Locale::En => en(word),
            Locale::De => de(word),
        }
    })
}
//#endregion 🔖️Locale

//#region 🔖️FillRun
/// 🧮️ What one fill run counts its progress in: placed objects of the requested count.
pub fn puzzle3d_fill_run_unit() -> LocalizedLabel {
    LocalizedLabel::native("objects", "Objekte")
}

/// 🧭️ The fill run's stages, in `FillRunStage::ALL` order (`$defs.Puzzle3dFillRun`).
pub fn puzzle3d_fill_run_stages() -> Vec<ToolRunStageDefinition> {
    vec![
        ToolRunStageDefinition { id: FillRunStage::Prepare.id().into(), label: LocalizedLabel::native("Preparing", "Vorbereiten") },
        ToolRunStageDefinition { id: FillRunStage::Search.id().into(), label: LocalizedLabel::native("Choosing vortex and object", "Vortex und Objekt wählen") },
        ToolRunStageDefinition { id: FillRunStage::Test.id().into(), label: LocalizedLabel::native("Testing collision", "Kollision prüfen") },
        ToolRunStageDefinition { id: FillRunStage::Lock.id().into(), label: LocalizedLabel::native("Placing", "Platzieren") },
        ToolRunStageDefinition { id: FillRunStage::Retract.id().into(), label: LocalizedLabel::native("Retracting", "Zurücknehmen") },
    ]
}

/// 🔢️ The fill run's counters, in `FillRunCounter::ALL` order.
pub fn puzzle3d_fill_run_counters() -> Vec<ToolRunCounterDefinition> {
    vec![
        ToolRunCounterDefinition { id: FillRunCounter::Tested.id().into(), label: LocalizedLabel::native("Tested", "Getestet") },
        ToolRunCounterDefinition { id: FillRunCounter::Locked.id().into(), label: LocalizedLabel::native("Placed", "Platziert") },
        ToolRunCounterDefinition { id: FillRunCounter::Collisions.id().into(), label: LocalizedLabel::native("Collisions", "Kollisionen") },
        ToolRunCounterDefinition { id: FillRunCounter::Rejected.id().into(), label: LocalizedLabel::native("Rejected", "Abgelehnt") },
        ToolRunCounterDefinition { id: FillRunCounter::Marked.id().into(), label: LocalizedLabel::native("Marked vortices", "Markierte Vortices") },
    ]
}

/// 🏷️ Every fill run reason with its verdict and localized template, in `FillRunReason::ALL` order. Trace
/// records render the template as is; steps substitute `{0}` with their first argument (the placement
/// count, or the refused capacity).
pub fn puzzle3d_fill_run_reasons() -> Vec<ToolRunReasonDefinition> {
    let reason = |reason: FillRunReason, verdict: ToolRunVerdict, en: &str, de: &str| ToolRunReasonDefinition { code: reason.code(), id: reason.id().into(), verdict, template: LocalizedLabel::native(en, de) };
    vec![
        ToolRunReasonDefinition { code: FillRunReason::Fits.code(), id: FillRunReason::Fits.id().into(), verdict: ToolRunVerdict::Success, template: LocalizedLabel::native("Fits", "Passt") },
        ToolRunReasonDefinition { code: FillRunReason::SolidOverlap.code(), id: FillRunReason::SolidOverlap.id().into(), verdict: ToolRunVerdict::Danger, template: LocalizedLabel::native("Collides with a placed object", "Kollidiert mit einem platzierten Objekt") },
        ToolRunReasonDefinition { code: FillRunReason::OutsideTargetVolume.code(), id: FillRunReason::OutsideTargetVolume.id().into(), verdict: ToolRunVerdict::Warning, template: LocalizedLabel::native("Outside the target volume", "Außerhalb des Zielvolumens") },
        reason(FillRunReason::MeshUnavailable, ToolRunVerdict::Warning, "Mesh geometry unavailable", "Mesh-Geometrie nicht verfügbar"),
        reason(FillRunReason::MissingPreview, ToolRunVerdict::Warning, "Candidate pose missing", "Kandidatenpose fehlt"),
        reason(FillRunReason::MissingTarget, ToolRunVerdict::Warning, "Target vortex missing", "Zielvortex fehlt"),
        reason(FillRunReason::BroadPhaseEntryMissing, ToolRunVerdict::Warning, "Broad-phase entry missing", "Grobphasen-Eintrag fehlt"),
        reason(FillRunReason::PlacedMeshUnavailable, ToolRunVerdict::Warning, "Mesh of a placed object unavailable", "Mesh eines platzierten Objekts nicht verfügbar"),
        reason(FillRunReason::StaleSpatialQuery, ToolRunVerdict::Warning, "Spatial query outdated", "Räumliche Abfrage veraltet"),
        reason(FillRunReason::PlacementKindMissing, ToolRunVerdict::Warning, "Object kind missing", "Objektart fehlt"),
        reason(FillRunReason::PlacementVortexMissing, ToolRunVerdict::Warning, "Vortex missing", "Vortex fehlt"),
        reason(FillRunReason::PlacementMeshMissing, ToolRunVerdict::Warning, "Placement mesh missing", "Platzierungs-Mesh fehlt"),
        reason(FillRunReason::PlacementRejected, ToolRunVerdict::Warning, "Placement rejected", "Platzierung abgelehnt"),
        reason(FillRunReason::PlacementStateMissing, ToolRunVerdict::Warning, "Placement state missing", "Platzierungszustand fehlt"),
        reason(FillRunReason::PlacementSpatialStateMissing, ToolRunVerdict::Warning, "Spatial placement state missing", "Räumlicher Platzierungszustand fehlt"),
        reason(FillRunReason::StaleSpatialMutation, ToolRunVerdict::Warning, "Spatial update outdated", "Räumliche Aktualisierung veraltet"),
        reason(FillRunReason::Rejected, ToolRunVerdict::Warning, "Rejected", "Abgelehnt"),
        reason(FillRunReason::NoOpenVortex, ToolRunVerdict::Warning, "Stopped after {0}: no open vortex", "Nach {0} angehalten: kein offener Vortex"),
        reason(FillRunReason::NoCompatibleKind, ToolRunVerdict::Warning, "Stopped after {0}: no compatible kind", "Nach {0} angehalten: keine passende Art"),
        reason(FillRunReason::NoFreePlacement, ToolRunVerdict::Warning, "Stopped after {0}: no free placement", "Nach {0} angehalten: kein freier Platz"),
        reason(FillRunReason::ArtifactCapacity, ToolRunVerdict::Warning, "Artifact capacity reached at {0}", "Artefaktkapazität bei {0} erreicht"),
        reason(FillRunReason::RequestedReached, ToolRunVerdict::Success, "Placed all {0} requested objects", "Alle {0} angeforderten Objekte platziert"),
        reason(FillRunReason::Retracted, ToolRunVerdict::Testing, "Retracted placements above the new count", "Platzierungen über der neuen Anzahl zurückgenommen"),
        reason(FillRunReason::VortexExhausted, ToolRunVerdict::Danger, "No collision-free candidate at this vortex", "Kein kollisionsfreier Kandidat an diesem Vortex"),
    ]
}
//#endregion 🔖️FillRun

//#region 🔖️BrushSuggestionsRun
/// 🧮️ What one brush suggestions run counts its progress in: the candidates of the target vortex.
pub fn puzzle3d_brush_suggestions_run_unit() -> LocalizedLabel {
    LocalizedLabel::native("candidates", "Kandidaten")
}

/// 🧭️ The brush suggestions run's stages, in `BrushSuggestionsRunStage::ALL` order (`$defs.Puzzle3dBrushSuggestionsRun`).
pub fn puzzle3d_brush_suggestions_run_stages() -> Vec<ToolRunStageDefinition> {
    let stage = |stage: BrushSuggestionsRunStage, en: &str, de: &str| ToolRunStageDefinition { id: stage.id().into(), label: LocalizedLabel::native(en, de) };
    vec![
        stage(BrushSuggestionsRunStage::Prepare, "Preparing", "Vorbereiten"),
        stage(BrushSuggestionsRunStage::Target, "Listing compatible objects", "Passende Objekte auflisten"),
        stage(BrushSuggestionsRunStage::Test, "Testing collision", "Kollision prüfen"),
        stage(BrushSuggestionsRunStage::Idle, "Waiting for a vortex", "Auf einen Vortex warten"),
    ]
}

/// 🔢️ The brush suggestions run's counters, in `BrushSuggestionsRunCounter::ALL` order.
pub fn puzzle3d_brush_suggestions_run_counters() -> Vec<ToolRunCounterDefinition> {
    let counter = |counter: BrushSuggestionsRunCounter, en: &str, de: &str| ToolRunCounterDefinition { id: counter.id().into(), label: LocalizedLabel::native(en, de) };
    vec![counter(BrushSuggestionsRunCounter::Tested, "Tested", "Getestet"), counter(BrushSuggestionsRunCounter::Free, "Free", "Frei"), counter(BrushSuggestionsRunCounter::Collisions, "Collisions", "Kollisionen")]
}

/// 🏷️ Every brush suggestions reason with its verdict and localized template, in `BrushSuggestionsRunReason::ALL`
/// order. The completion step substitutes `{0}` with the free and `{1}` with the tested candidates.
pub fn puzzle3d_brush_suggestions_run_reasons() -> Vec<ToolRunReasonDefinition> {
    let reason = |reason: BrushSuggestionsRunReason, en: &str, de: &str| ToolRunReasonDefinition { code: reason.code(), id: reason.id().into(), verdict: reason.verdict(), template: LocalizedLabel::native(en, de) };
    vec![
        reason(BrushSuggestionsRunReason::Free, "Free to place", "Frei platzierbar"),
        reason(BrushSuggestionsRunReason::Collision, "Collides with a placed object", "Kollidiert mit einem platzierten Objekt"),
        reason(BrushSuggestionsRunReason::PoseUnavailable, "Placement pose unavailable", "Platzierungspose nicht verfügbar"),
        reason(BrushSuggestionsRunReason::TargetMissing, "Target vortex missing", "Zielvortex fehlt"),
        reason(BrushSuggestionsRunReason::SuggestionsBlocked, "No suggestions for this vortex kind", "Keine Vorschläge für diese Vortexart"),
        reason(BrushSuggestionsRunReason::SearchComplete, "{0} of {1} candidates are free", "{0} von {1} Kandidaten sind frei"),
    ]
}
//#endregion 🔖️BrushSuggestionsRun

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
