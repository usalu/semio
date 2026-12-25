//! 🎚️ The one table of the reconstruction settings a person can change: which command carries each, its names in both
//! languages and its admissible values. The command forms, the Parameters panel and the tests read it.

use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ReconstructionParams;

/// 🎛️ How one setting is edited.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ParamControl {
    Number { min: f64, max: f64, step: f64, integer: bool },
    Toggle,
    Choice(&'static [ParamChoice]),
}

/// 🔽️ One admissible value of a choice setting: its wire id and its English and German names.
#[derive(Debug, PartialEq)]
pub struct ParamChoice {
    pub id: &'static str,
    pub en: &'static str,
    pub de: &'static str,
}

/// 🏷️ One setting: the argument id of its command, its names and its control.
#[derive(Debug, PartialEq)]
pub struct ParamField {
    pub id: &'static str,
    pub en: &'static str,
    pub de: &'static str,
    pub control: ParamControl,
    pub help_en: &'static str,
    pub help_de: &'static str,
}

/// 🗂️ The settings one command changes, and the key of their record in [`ReconstructionParams`].
#[derive(Debug, PartialEq)]
pub struct ParamGroup {
    pub action: &'static str,
    pub record: &'static str,
    pub en: &'static str,
    pub de: &'static str,
    pub command_en: &'static str,
    pub command_de: &'static str,
    pub fields: &'static [ParamField],
}

const fn integer(min: f64, max: f64) -> ParamControl {
    ParamControl::Number { min, max, step: 1.0, integer: true }
}

const fn real(min: f64, max: f64, step: f64) -> ParamControl {
    ParamControl::Number { min, max, step, integer: false }
}

const fn field(id: &'static str, en: &'static str, de: &'static str, control: ParamControl, help_en: &'static str, help_de: &'static str) -> ParamField {
    ParamField { id, en, de, control, help_en, help_de }
}

const fn choice(id: &'static str, en: &'static str, de: &'static str) -> ParamChoice {
    ParamChoice { id, en, de }
}

/// 📋️ Every setting group in pipeline order.
pub static PARAM_GROUPS: &[ParamGroup] = &[
    ParamGroup {
        action: "setIngestParams",
        record: "ingest",
        en: "Ingest",
        de: "Aufnahme",
        command_en: "Set Ingest Params",
        command_de: "Ingest-Parameter festlegen",
        fields: &[
            field("frameSampleStride", "Frame Sample Stride", "Frame-Abtastschrittweite", integer(1.0, 1_000.0), "Takes every n-th video frame. Lower keeps more overlap but takes longer.", "Nimmt jedes n-te Videobild. Kleiner bedeutet mehr Überlappung, aber längere Laufzeit."),
            field("maxFrames", "Max Frames", "Max. Frames", integer(1.0, 10_000.0), "The most pictures one run uses.", "So viele Bilder verwendet ein Lauf höchstens."),
            field("downscaleLongEdgePx", "Downscale Long Edge (px)", "Verkleinerung lange Kante (px)", integer(64.0, 8_192.0), "Video frames are shrunk to this long edge. Larger keeps more detail and needs more memory.", "Videobilder werden auf diese lange Kante verkleinert. Größer behält mehr Details und braucht mehr Speicher."),
            field("minSharpness", "Min Sharpness", "Min. Schärfe", real(0.0, 1.0, 0.05), "Drops blurred frames. Raise it when the video shakes, lower it when too many frames are dropped.", "Verwirft unscharfe Bilder. Höher bei verwackeltem Video, niedriger, wenn zu viele Bilder wegfallen."),
        ],
    },
    ParamGroup {
        action: "setFeatureParams",
        record: "feature",
        en: "Features",
        de: "Merkmale",
        command_en: "Set Feature Params",
        command_de: "Feature-Parameter festlegen",
        fields: &[
            field("detector", "Detector", "Detektor", ParamControl::Choice(&[choice("orb", "ORB", "ORB"), choice("akaze", "AKAZE", "AKAZE"), choice("harris", "Harris", "Harris")]), "How distinctive points are found in each picture. ORB is fast, AKAZE copes better with blur.", "Wie markante Punkte in jedem Bild gefunden werden. ORB ist schnell, AKAZE verträgt Unschärfe besser."),
            field("targetCount", "Target Count", "Ziel-Anzahl", integer(100.0, 20_000.0), "Points searched per picture. More helps on plain surfaces and takes longer.", "Gesuchte Punkte je Bild. Mehr hilft bei glatten Flächen und dauert länger."),
            field("octaves", "Octaves", "Oktaven", integer(1.0, 8.0), "Number of picture sizes searched. More finds points across different distances.", "Anzahl durchsuchter Bildgrößen. Mehr findet Punkte über verschiedene Abstände hinweg."),
            field("edgeThreshold", "Edge Threshold", "Kanten-Schwelle", real(1.0, 50.0, 0.5), "Rejects points that lie on straight edges. Lower is stricter.", "Verwirft Punkte auf geraden Kanten. Niedriger ist strenger."),
        ],
    },
    ParamGroup {
        action: "setMatchParams",
        record: "matching",
        en: "Matching",
        de: "Zuordnung",
        command_en: "Set Match Params",
        command_de: "Match-Parameter festlegen",
        fields: &[
            field("ratioTest", "Ratio Test", "Verhältnistest", real(0.1, 1.0, 0.05), "A match is kept only if it is clearly better than the second best. Lower is stricter.", "Eine Zuordnung bleibt nur, wenn sie klar besser als die zweitbeste ist. Niedriger ist strenger."),
            field("crossCheck", "Cross Check", "Kreuzprüfung", ParamControl::Toggle, "Keeps only matches that agree in both directions.", "Behält nur Zuordnungen, die in beide Richtungen übereinstimmen."),
            field("sequentialWindow", "Sequential Window", "Sequenzielles Fenster", integer(1.0, 64.0), "How many following pictures each picture is compared with.", "Mit wie vielen folgenden Bildern jedes Bild verglichen wird."),
            field("maxPairsPerFrame", "Max Pairs Per Frame", "Max. Paare pro Frame", integer(1.0, 64.0), "The most pictures each picture is compared with in total.", "Mit so vielen Bildern wird jedes Bild insgesamt höchstens verglichen."),
            field("loopClosure", "Loop Closure", "Schleifenschluss", ParamControl::Toggle, "Also compares distant pictures, so a walk around an object closes without a seam.", "Vergleicht auch entfernte Bilder, damit sich eine Runde um ein Objekt ohne Versatz schließt."),
        ],
    },
    ParamGroup {
        action: "setSfmParams",
        record: "sfm",
        en: "Structure from Motion",
        de: "Structure from Motion",
        command_en: "Set SfM Params",
        command_de: "SfM-Parameter festlegen",
        fields: &[
            field("ransacIterations", "RANSAC Iterations", "RANSAC-Iterationen", integer(16.0, 20_000.0), "Attempts to find a camera position despite wrong matches. More is safer and slower.", "Versuche, trotz falscher Zuordnungen eine Kameraposition zu finden. Mehr ist sicherer und langsamer."),
            field("ransacThresholdPx", "RANSAC Threshold (px)", "RANSAC-Schwelle (px)", real(0.1, 10.0, 0.1), "How far a point may miss and still count as correct.", "Wie weit ein Punkt danebenliegen darf und noch als richtig zählt."),
            field("minTrackLength", "Min Track Length", "Min. Spurlänge", integer(2.0, 32.0), "A point must be seen in this many pictures. Higher gives fewer but more reliable points.", "Ein Punkt muss in so vielen Bildern zu sehen sein. Höher ergibt weniger, aber verlässlichere Punkte."),
            field("baMaxIterations", "BA Max Iterations", "BA Max. Iterationen", integer(0.0, 500.0), "Upper limit for the joint refinement of cameras and points.", "Obergrenze für die gemeinsame Verfeinerung von Kameras und Punkten."),
            field("robustLoss", "Robust Loss", "Robuster Verlust", ParamControl::Choice(&[choice("l2", "L2", "L2"), choice("huber", "Huber", "Huber"), choice("cauchy", "Cauchy", "Cauchy")]), "How strongly outliers are ignored during refinement.", "Wie stark Ausreißer bei der Verfeinerung ignoriert werden."),
            field("huberDeltaPx", "Huber Delta (px)", "Huber-Delta (px)", real(0.1, 10.0, 0.1), "Error above which a point counts less.", "Fehler, ab dem ein Punkt weniger zählt."),
        ],
    },
    ParamGroup {
        action: "setDenseParams",
        record: "dense",
        en: "Dense Cloud",
        de: "Dichte Punktwolke",
        command_en: "Set Dense Params",
        command_de: "Dense-Parameter festlegen",
        fields: &[
            field("resolution", "Resolution", "Auflösung", ParamControl::Choice(&[choice("low", "Low", "Niedrig"), choice("medium", "Medium", "Mittel"), choice("high", "High", "Hoch")]), "Picture size used for depth. High gives finer surfaces and takes much longer.", "Bildgröße für die Tiefenberechnung. Hoch ergibt feinere Flächen und dauert deutlich länger."),
            field("windowRadiusPx", "Window Radius (px)", "Fensterradius (px)", integer(1.0, 16.0), "Size of the patch compared for depth. Larger is smoother, smaller keeps edges.", "Größe des verglichenen Ausschnitts. Größer ist glatter, kleiner erhält Kanten."),
            field("minViewConsistency", "Min View Consistency", "Min. Ansichtskonsistenz", integer(1.0, 16.0), "A depth must agree in this many pictures. Higher removes noise and may leave holes.", "Eine Tiefe muss in so vielen Bildern übereinstimmen. Höher entfernt Rauschen und kann Löcher lassen."),
            field("confidenceThreshold", "Confidence Threshold", "Konfidenzschwelle", real(0.0, 1.0, 0.05), "Depths below this confidence are discarded.", "Tiefen unter dieser Konfidenz werden verworfen."),
            field("maxPoints", "Max Points", "Max. Punkte", integer(1_000.0, 5_000_000.0), "The most points of the dense cloud.", "So viele Punkte hat die dichte Punktwolke höchstens."),
        ],
    },
    ParamGroup {
        action: "setMeshParams",
        record: "mesh",
        en: "Mesh",
        de: "Mesh",
        command_en: "Set Mesh Params",
        command_de: "Mesh-Parameter festlegen",
        fields: &[
            field("tsdfVoxelSizeMm", "TSDF Voxel Size (mm)", "TSDF-Voxelgröße (mm)", real(1.0, 20.0, 0.5), "Smallest detail of the surface. Smaller is finer and needs more memory.", "Kleinstes Detail der Oberfläche. Kleiner ist feiner und braucht mehr Speicher."),
            field("tsdfTruncationMm", "TSDF Truncation (mm)", "TSDF-Trunkierung (mm)", real(2.0, 60.0, 0.5), "How thick the band around the surface is. About four times the voxel size.", "Dicke des Bandes um die Oberfläche. Etwa das Vierfache der Voxelgröße."),
            field("decimateTargetTriangles", "Decimate Target Triangles", "Ziel-Dreiecke (Dezimierung)", integer(100.0, 5_000_000.0), "The mesh is simplified to about this many triangles.", "Das Netz wird auf etwa so viele Dreiecke vereinfacht."),
            field("smoothingIterations", "Smoothing Iterations", "Glättungs-Iterationen", integer(0.0, 50.0), "Removes roughness. Too many rounds off edges.", "Entfernt Rauheit. Zu viele Schritte runden Kanten ab."),
            field("textureEnabled", "Texture Enabled", "Textur aktiviert", ParamControl::Toggle, "Projects the pictures onto the mesh.", "Projiziert die Bilder auf das Netz."),
            field("textureSize", "Texture Size", "Texturgröße", ParamControl::Choice(&[choice("1024", "1024", "1024"), choice("2048", "2048", "2048")]), "Largest edge of the texture picture.", "Größte Kante des Texturbildes."),
            field("guaranteeWatertight", "Guarantee Watertight", "Wasserdichtheit garantieren", ParamControl::Toggle, "Closes holes so the mesh can be printed. Closed areas have no picture.", "Schließt Löcher, damit das Netz druckbar ist. Geschlossene Flächen haben kein Bild."),
            field("holeFillMaxBoundaryVerts", "Hole Fill Max Boundary Verts", "Max. Randpunkte für Lochfüllung", integer(0.0, 100_000.0), "Holes with a longer rim stay open.", "Löcher mit längerem Rand bleiben offen."),
            field("selfIntersectionCheck", "Self-Intersection Check", "Selbstüberschneidungsprüfung", ParamControl::Toggle, "Looks for surfaces that cross each other. Slow on large meshes.", "Sucht sich kreuzende Flächen. Bei großen Netzen langsam."),
        ],
    },
    ParamGroup {
        action: "setMotionParams",
        record: "motion",
        en: "Motion",
        de: "Bewegung",
        command_en: "Set Motion Params",
        command_de: "Bewegungs-Parameter festlegen",
        fields: &[
            field("enabled", "Enabled", "Aktiviert", ParamControl::Toggle, "Follows moving things across the frames.", "Verfolgt bewegte Dinge über die Bilder."),
            field("maxTracks", "Max Tracks", "Max. Spuren", integer(1.0, 512.0), "The most moving points followed.", "So viele bewegte Punkte werden höchstens verfolgt."),
            field("trackWindowPx", "Track Window (px)", "Spurfenster (px)", integer(5.0, 63.0), "Size of the patch followed from frame to frame.", "Größe des Ausschnitts, der von Bild zu Bild verfolgt wird."),
            field("minTrackQuality", "Min Track Quality", "Min. Spurqualität", real(0.0, 1.0, 0.05), "Tracks below this quality are dropped.", "Spuren unter dieser Qualität werden verworfen."),
            field("minTrackLengthFrames", "Min Track Length (frames)", "Min. Spurlänge (Frames)", integer(2.0, 120.0), "Shorter tracks are dropped.", "Kürzere Spuren werden verworfen."),
        ],
    },
    ParamGroup {
        action: "setGeoParams",
        record: "geo",
        en: "Georeferencing",
        de: "Georeferenzierung",
        command_en: "Set Geo Params",
        command_de: "Geo-Parameter festlegen",
        fields: &[
            field("enabled", "Enabled", "Aktiviert", ParamControl::Toggle, "Makes height maps and an orthophoto. Needs a real scale.", "Erzeugt Höhenkarten und ein Orthofoto. Braucht einen echten Maßstab."),
            field("dsmCellM", "DSM Cell Size (m)", "DOM-Zellgröße (m)", real(0.01, 5.0, 0.01), "Edge length of one cell of the height map.", "Kantenlänge einer Zelle der Höhenkarte."),
        ],
    },
];

/// 🔍️ The value the document holds for `field` of `group`, as its wire value rounded to six decimals; `Null` when unset.
pub fn param_value(params: &ReconstructionParams, group: &ParamGroup, field: &ParamField) -> DslValue {
    let record = params.to_value().get(group.record).and_then(|record| record.get(field.id)).cloned().unwrap_or(DslValue::Null);
    match (field.control, record.as_f64()) {
        (ParamControl::Number { integer: false, .. }, Some(number)) => DslValue::float((number * 1_000_000.0).round() / 1_000_000.0),
        _ => record,
    }
}

/// 🎛️ A named bundle of settings for one purpose, read from [`PRESETS_JSON`].
#[derive(Clone, Debug, PartialEq)]
pub struct Preset {
    pub id: String,
    pub en: String,
    pub de: String,
    pub help_en: String,
    pub help_de: String,
    pub settings: DslValue,
}

/// 📄️ The language-neutral preset table (schema `🎛️presets/🧬️schema/🔣️.json`).
pub const PRESETS_JSON: &str = include_str!("🎛️presets/🔣️.json");

/// 📋️ The presets in offering order; empty only when the committed table does not parse, which its law forbids.
pub fn presets() -> Vec<Preset> {
    let Ok(table) = semio_framework_pack_json::from_json_str::<DslValue>(PRESETS_JSON, semio_framework_pack_json::JsonMemberPolicy::Reject) else { return Vec::new() };
    let text = |row: &DslValue, key: &str| row.get(key).and_then(DslValue::as_str).unwrap_or_default().to_string();
    table.get("presets").and_then(DslValue::as_array).map(|rows| rows.iter().map(|row| Preset { id: text(row, "id"), en: text(row, "en"), de: text(row, "de"), help_en: text(row, "helpEn"), help_de: text(row, "helpDe"), settings: row.get("settings").cloned().unwrap_or(DslValue::Null) }).collect()).unwrap_or_default()
}

/// 🎚️ `params` with the preset's settings laid over it; settings the preset does not name keep their value.
pub fn apply_preset(params: &ReconstructionParams, preset: &Preset) -> Option<ReconstructionParams> {
    let overlay = |target: &DslValue, patch: &DslValue| -> DslValue {
        let patch = patch.as_object().unwrap_or_default();
        DslValue::object(target.as_object().unwrap_or_default().iter().map(|(key, value)| (key.clone(), patch.iter().find(|(name, _)| name == key).map_or_else(|| value.clone(), |(_, new)| new.clone()))))
    };
    let current = params.to_value();
    let records = current.as_object()?.iter().map(|(name, record)| (name.clone(), preset.settings.get(name).map_or_else(|| record.clone(), |patch| overlay(record, patch))));
    ReconstructionParams::from_value(DslValue::object(records)).ok()
}

/// 🔎️ The preset whose every setting the document already holds.
pub fn matching_preset(params: &ReconstructionParams) -> Option<Preset> {
    presets().into_iter().find(|preset| apply_preset(params, preset).as_ref() == Some(params))
}

#[cfg(test)]
#[path = "🧪️tests/🎛️presets/🦀️.rs"]
mod preset_tests;
