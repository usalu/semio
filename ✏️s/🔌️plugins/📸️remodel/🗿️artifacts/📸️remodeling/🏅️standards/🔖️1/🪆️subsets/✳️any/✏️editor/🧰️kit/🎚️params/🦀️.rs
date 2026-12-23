//! 🎚️ The one table of the reconstruction settings a person can change: which command carries each, its names in both
//! languages and its admissible values. The command forms, the Parameters panel and the tests read it.

use semio_framework_value::{DslValue, ToValue};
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

const fn field(id: &'static str, en: &'static str, de: &'static str, control: ParamControl) -> ParamField {
    ParamField { id, en, de, control }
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
            field("frameSampleStride", "Frame Sample Stride", "Frame-Abtastschrittweite", integer(1.0, 1_000.0)),
            field("maxFrames", "Max Frames", "Max. Frames", integer(1.0, 10_000.0)),
            field("downscaleLongEdgePx", "Downscale Long Edge (px)", "Verkleinerung lange Kante (px)", integer(64.0, 8_192.0)),
            field("minSharpness", "Min Sharpness", "Min. Schärfe", real(0.0, 1.0, 0.05)),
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
            field("detector", "Detector", "Detektor", ParamControl::Choice(&[choice("orb", "ORB", "ORB"), choice("akaze", "AKAZE", "AKAZE"), choice("harris", "Harris", "Harris")])),
            field("targetCount", "Target Count", "Ziel-Anzahl", integer(100.0, 20_000.0)),
            field("octaves", "Octaves", "Oktaven", integer(1.0, 8.0)),
            field("edgeThreshold", "Edge Threshold", "Kanten-Schwelle", real(1.0, 50.0, 0.5)),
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
            field("ratioTest", "Ratio Test", "Verhältnistest", real(0.1, 1.0, 0.05)),
            field("crossCheck", "Cross Check", "Kreuzprüfung", ParamControl::Toggle),
            field("sequentialWindow", "Sequential Window", "Sequenzielles Fenster", integer(1.0, 64.0)),
            field("maxPairsPerFrame", "Max Pairs Per Frame", "Max. Paare pro Frame", integer(1.0, 64.0)),
            field("loopClosure", "Loop Closure", "Schleifenschluss", ParamControl::Toggle),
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
            field("ransacIterations", "RANSAC Iterations", "RANSAC-Iterationen", integer(16.0, 20_000.0)),
            field("ransacThresholdPx", "RANSAC Threshold (px)", "RANSAC-Schwelle (px)", real(0.1, 10.0, 0.1)),
            field("minTrackLength", "Min Track Length", "Min. Spurlänge", integer(2.0, 32.0)),
            field("baMaxIterations", "BA Max Iterations", "BA Max. Iterationen", integer(0.0, 500.0)),
            field("robustLoss", "Robust Loss", "Robuster Verlust", ParamControl::Choice(&[choice("l2", "L2", "L2"), choice("huber", "Huber", "Huber"), choice("cauchy", "Cauchy", "Cauchy")])),
            field("huberDeltaPx", "Huber Delta (px)", "Huber-Delta (px)", real(0.1, 10.0, 0.1)),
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
            field("resolution", "Resolution", "Auflösung", ParamControl::Choice(&[choice("low", "Low", "Niedrig"), choice("medium", "Medium", "Mittel"), choice("high", "High", "Hoch")])),
            field("windowRadiusPx", "Window Radius (px)", "Fensterradius (px)", integer(1.0, 16.0)),
            field("minViewConsistency", "Min View Consistency", "Min. Ansichtskonsistenz", integer(1.0, 16.0)),
            field("confidenceThreshold", "Confidence Threshold", "Konfidenzschwelle", real(0.0, 1.0, 0.05)),
            field("maxPoints", "Max Points", "Max. Punkte", integer(1_000.0, 5_000_000.0)),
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
            field("tsdfVoxelSizeMm", "TSDF Voxel Size (mm)", "TSDF-Voxelgröße (mm)", real(1.0, 20.0, 0.5)),
            field("tsdfTruncationMm", "TSDF Truncation (mm)", "TSDF-Trunkierung (mm)", real(2.0, 60.0, 0.5)),
            field("decimateTargetTriangles", "Decimate Target Triangles", "Ziel-Dreiecke (Dezimierung)", integer(100.0, 5_000_000.0)),
            field("smoothingIterations", "Smoothing Iterations", "Glättungs-Iterationen", integer(0.0, 50.0)),
            field("textureEnabled", "Texture Enabled", "Textur aktiviert", ParamControl::Toggle),
            field("textureSize", "Texture Size", "Texturgröße", ParamControl::Choice(&[choice("1024", "1024", "1024"), choice("2048", "2048", "2048")])),
            field("guaranteeWatertight", "Guarantee Watertight", "Wasserdichtheit garantieren", ParamControl::Toggle),
            field("holeFillMaxBoundaryVerts", "Hole Fill Max Boundary Verts", "Max. Randpunkte für Lochfüllung", integer(0.0, 100_000.0)),
            field("selfIntersectionCheck", "Self-Intersection Check", "Selbstüberschneidungsprüfung", ParamControl::Toggle),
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
            field("enabled", "Enabled", "Aktiviert", ParamControl::Toggle),
            field("maxTracks", "Max Tracks", "Max. Spuren", integer(1.0, 512.0)),
            field("trackWindowPx", "Track Window (px)", "Spurfenster (px)", integer(5.0, 63.0)),
            field("minTrackQuality", "Min Track Quality", "Min. Spurqualität", real(0.0, 1.0, 0.05)),
            field("minTrackLengthFrames", "Min Track Length (frames)", "Min. Spurlänge (Frames)", integer(2.0, 120.0)),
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
            field("enabled", "Enabled", "Aktiviert", ParamControl::Toggle),
            field("dsmCellM", "DSM Cell Size (m)", "DOM-Zellgröße (m)", real(0.01, 5.0, 0.01)),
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
