//! 🧭️ Run contract of the reconstruction session: the job kinds and trace lanes, the stage, counter and reason vocabulary and the tool-run definition. See [`super`].

use super::*;

//#region 🔖️Contract
pub const RECONSTRUCTION_RUN_JOB_KIND: &str = "remodeling.reconstruction.run";

pub const RECONSTRUCTION_REVALIDATE_JOB_KIND: &str = "remodeling.reconstruction.revalidate";

/// 🧾️ Most pictures of one kind a quality report names.
pub const REMODELING_FRAME_NOTES_MAX: usize = 256;

pub const RECONSTRUCTION_RUN_SCHEMA: &str = "remodeling.reconstruction.run.v1";

/// 🧊️ The trace mesh lane the Model window publishes first, in this order; `instance3d` records index it.
pub const RECONSTRUCTION_TRACE_MESH_LANE: [&str; 2] = ["remodeling-trace-point", "remodeling-trace-camera"];

pub const RECONSTRUCTION_TRACE_POINT_MESH: u32 = 0;

pub const RECONSTRUCTION_TRACE_CAMERA_MESH: u32 = 1;

pub const RECONSTRUCTION_TRACE_POINT_SCALE: f32 = 0.01;

pub const RECONSTRUCTION_TRACE_CAMERA_SCALE: f32 = 0.05;

/// ☁️ Dense points traced per decision, and the most dense points a run shows.
pub const RECONSTRUCTION_DENSE_TRACE_BATCH: usize = 128;

pub const RECONSTRUCTION_DENSE_TRACE_MAX: usize = 65_536;

/// 📦️ Trace bytes that make a tick full before its interval is over: about a thousand match verdicts, well inside the
/// tool run's tick limit with a whole pair's verdicts to spare.
pub const TICK_FLUSH_BYTES: usize = 64 * 1024;

pub const CHECKPOINT_DECISIONS: u64 = 64;
/// 📣️ Microseconds of the job clock between two previews of a running stage: ten to twenty updates a second are all the
/// display needs, and every preview ends the host's back-to-back driving of the job with a crossing to the page.
pub const PREVIEW_INTERVAL_US: u64 = 50_000;

pub const MAX_STILL_INPUT_BYTES: usize = 1_114_112;

pub const SHARPNESS_PIXELS_PER_UNIT: usize = 4_096;

pub const TERMINAL_CAMERA_WORK: usize = 64;

pub const TERMINAL_POINT_WORK: usize = 256;

pub const TERMINAL_QUALITY_WORK: usize = 256;

pub const TERMINAL_GEO_WORK: usize = 256;

pub const RASTER_CELL_WORK: usize = 4_096;

pub const REMODELING_RECONSTRUCTION_DSM_ASSET_ID: &str = "reconstruction-dsm";
pub const REMODELING_RECONSTRUCTION_TEXTURE_ASSET_ID: &str = "reconstruction-texture";

pub const REMODELING_RECONSTRUCTION_DTM_ASSET_ID: &str = "reconstruction-dtm";

/// 🧭️ Stages of the run as the panel names them. `Ord` follows the pipeline order, which is what
/// keeps the reported stage monotone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReconstructionRunStage {
    Ingest,
    Features,
    Matching,
    Poses,
    Bundle,
    Motion,
    Dense,
    Fusion,
    Surface,
    Texturing,
    Products,
}

impl ReconstructionRunStage {
    pub const ALL: [Self; 11] = [Self::Ingest, Self::Features, Self::Matching, Self::Poses, Self::Bundle, Self::Motion, Self::Dense, Self::Fusion, Self::Surface, Self::Texturing, Self::Products];

    pub fn index(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Ingest => "ingest",
            Self::Features => "features",
            Self::Matching => "matching",
            Self::Poses => "poses",
            Self::Bundle => "bundle",
            Self::Motion => "motion",
            Self::Dense => "dense",
            Self::Fusion => "fusion",
            Self::Surface => "surface",
            Self::Texturing => "texturing",
            Self::Products => "products",
        }
    }

    pub fn label(self) -> LocalizedLabel {
        match self {
            Self::Ingest => LocalizedLabel::native("Reading your pictures", "Bilder werden gelesen"),
            Self::Features => LocalizedLabel::native("Finding details in the pictures", "Details in den Bildern werden gesucht"),
            Self::Matching => LocalizedLabel::native("Comparing the pictures", "Bilder werden verglichen"),
            Self::Poses => LocalizedLabel::native("Placing the cameras", "Kameras werden eingeordnet"),
            Self::Bundle => LocalizedLabel::native("Refining the camera positions", "Kamerapositionen werden verfeinert"),
            Self::Motion => LocalizedLabel::native("Tracking motion", "Bewegung wird verfolgt"),
            Self::Dense => LocalizedLabel::native("Measuring depth", "Tiefe wird gemessen"),
            Self::Fusion => LocalizedLabel::native("Combining the depth", "Tiefen werden zusammengefügt"),
            Self::Surface => LocalizedLabel::native("Building the surface", "Oberfläche wird aufgebaut"),
            Self::Texturing => LocalizedLabel::native("Colouring the surface", "Oberfläche wird eingefärbt"),
            Self::Products => LocalizedLabel::native("Saving the result", "Ergebnis wird gespeichert"),
        }
    }

    /// 🧭️ The run stage an engine stage belongs to.
    pub fn of(stage: EngineStage) -> Self {
        match stage {
            EngineStage::Idle => Self::Ingest,
            EngineStage::ExtractingFeatures => Self::Features,
            EngineStage::MatchingFeatures => Self::Matching,
            EngineStage::EstimatingPoses => Self::Poses,
            EngineStage::BundleAdjusting => Self::Bundle,
            EngineStage::TrackingMotion => Self::Motion,
            EngineStage::DenseStereo => Self::Dense,
            EngineStage::FusingVolume => Self::Fusion,
            EngineStage::ExtractingSurface | EngineStage::CleaningMesh => Self::Surface,
            EngineStage::Texturing => Self::Texturing,
            EngineStage::Done | EngineStage::Failed => Self::Products,
        }
    }
}

/// 🔢️ Counters every progress snapshot carries, in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReconstructionRunCounter {
    FramesAccepted,
    FramesRejected,
    Keypoints,
    MatchesAccepted,
    MatchesRejected,
    Cameras,
    SparsePoints,
    DensePoints,
}

impl ReconstructionRunCounter {
    pub const ALL: [Self; 8] = [Self::FramesAccepted, Self::FramesRejected, Self::Keypoints, Self::MatchesAccepted, Self::MatchesRejected, Self::Cameras, Self::SparsePoints, Self::DensePoints];

    pub fn index(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::FramesAccepted => "framesAccepted",
            Self::FramesRejected => "framesRejected",
            Self::Keypoints => "keypoints",
            Self::MatchesAccepted => "matchesAccepted",
            Self::MatchesRejected => "matchesRejected",
            Self::Cameras => "cameras",
            Self::SparsePoints => "sparsePoints",
            Self::DensePoints => "densePoints",
        }
    }

    pub fn label(self) -> LocalizedLabel {
        match self {
            Self::FramesAccepted => LocalizedLabel::native("Frames accepted", "Angenommene Bilder"),
            Self::FramesRejected => LocalizedLabel::native("Frames rejected", "Verworfene Bilder"),
            Self::Keypoints => LocalizedLabel::native("Keypoints", "Schlüsselpunkte"),
            Self::MatchesAccepted => LocalizedLabel::native("Matches accepted", "Angenommene Zuordnungen"),
            Self::MatchesRejected => LocalizedLabel::native("Matches rejected", "Verworfene Zuordnungen"),
            Self::Cameras => LocalizedLabel::native("Cameras registered", "Registrierte Kameras"),
            Self::SparsePoints => LocalizedLabel::native("Sparse points", "Dünne Punkte"),
            Self::DensePoints => LocalizedLabel::native("Dense points", "Dichte Punkte"),
        }
    }
}

/// 🗒️ Trace and step reasons; codes are ordinals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReconstructionRunReason {
    FrameAccepted,
    FrameSkipped,
    FrameBlurred,
    FrameUnreadable,
    FeaturesExtracted,
    MatchAccepted,
    MatchAmbiguous,
    MatchAsymmetric,
    PairMatched,
    TracksBuilt,
    CameraRegistered,
    CameraRejected,
    PointsTriangulated,
    PointsPruned,
    DepthMapEstimated,
    DenseCloudFused,
    DenseTraceCapped,
    MeshExtracted,
    MeshOutsideEnvelope,
    SparseCapped,
    ContentPrepared,
    ResultReady,
    TooFewFrames,
    PipelineFailed,
    RasterFailed,
    Resuming,
    InputsChanged,
    /// 🧭️ Matches of a pair dropped by the geometric verification (appended last: codes are ordinals).
    PairGeometryRejected,
    /// 🌱️ No adjacent pair of frames could be solved for a relative pose; the run has no cameras.
    SeedPairFailed,
    MotionFrameTracked,
    MotionTracksClassified,
    /// 🧱️ The finished mesh cannot be held by the document; the run faults instead of completing.
    MeshNotStored,
    SurfaceLattice,
    MeshEmpty,
    ResultWithoutMesh,
    FeaturesCapped,
    MatchTraceCapped,
    FrameReduced,
    FrameUnusable,
    SurfaceFailed,
    /// 📉️ One iteration of a global bundle adjustment and the error it reached.
    BundleIteration,
    NoCameraRegistered,
    FewCamerasPlaced,
    TooManyFrames,
    DenseCloudThinned,
    DenseViewsChosen,
    /// 🧍️ A frame without movement against the kept one of its stream.
    FrameStill,
    StillFramesSkipped,
    /// 🧠️ The worker could not give the memory the next step needs.
    NotEnoughMemory,
    /// 🛑️ The worker's memory reached the share of its grant past which it starts no further work.
    MemoryCeiling,
    FixedPosesUnsupported,
    /// 📦️ A result exceeds the published operation envelope.
    OutputTooLarge,
    /// 📷️ Two original photos have the same stream and frame coordinate.
    DuplicateFrameIndices,
    /// 📋️ The input frame coordinates are being checked.
    ValidatingFrameIndices,
}

impl ReconstructionRunReason {
    pub const ALL: [Self; 54] = [
        Self::FrameAccepted,
        Self::FrameSkipped,
        Self::FrameBlurred,
        Self::FrameUnreadable,
        Self::FeaturesExtracted,
        Self::MatchAccepted,
        Self::MatchAmbiguous,
        Self::MatchAsymmetric,
        Self::PairMatched,
        Self::TracksBuilt,
        Self::CameraRegistered,
        Self::CameraRejected,
        Self::PointsTriangulated,
        Self::PointsPruned,
        Self::DepthMapEstimated,
        Self::DenseCloudFused,
        Self::DenseTraceCapped,
        Self::MeshExtracted,
        Self::MeshOutsideEnvelope,
        Self::SparseCapped,
        Self::ContentPrepared,
        Self::ResultReady,
        Self::TooFewFrames,
        Self::PipelineFailed,
        Self::RasterFailed,
        Self::Resuming,
        Self::InputsChanged,
        Self::PairGeometryRejected,
        Self::SeedPairFailed,
        Self::MotionFrameTracked,
        Self::MotionTracksClassified,
        Self::MeshNotStored,
        Self::SurfaceLattice,
        Self::MeshEmpty,
        Self::ResultWithoutMesh,
        Self::FeaturesCapped,
        Self::MatchTraceCapped,
        Self::FrameReduced,
        Self::FrameUnusable,
        Self::SurfaceFailed,
        Self::BundleIteration,
        Self::NoCameraRegistered,
        Self::FewCamerasPlaced,
        Self::TooManyFrames,
        Self::DenseCloudThinned,
        Self::DenseViewsChosen,
        Self::FrameStill,
        Self::StillFramesSkipped,
        Self::NotEnoughMemory,
        Self::MemoryCeiling,
        Self::FixedPosesUnsupported,
        Self::OutputTooLarge,
        Self::DuplicateFrameIndices,
        Self::ValidatingFrameIndices,
    ];

    pub fn code(self) -> u16 {
        self as u16
    }

    pub fn from_code(code: u16) -> Option<Self> {
        Self::ALL.get(usize::from(code)).copied()
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::FrameAccepted => "frameAccepted",
            Self::FrameSkipped => "frameSkipped",
            Self::FrameBlurred => "frameBlurred",
            Self::FrameUnreadable => "frameUnreadable",
            Self::FeaturesExtracted => "featuresExtracted",
            Self::MatchAccepted => "matchAccepted",
            Self::MatchAmbiguous => "matchAmbiguous",
            Self::MatchAsymmetric => "matchAsymmetric",
            Self::PairMatched => "pairMatched",
            Self::TracksBuilt => "tracksBuilt",
            Self::CameraRegistered => "cameraRegistered",
            Self::CameraRejected => "cameraRejected",
            Self::PointsTriangulated => "pointsTriangulated",
            Self::PointsPruned => "pointsPruned",
            Self::DepthMapEstimated => "depthMapEstimated",
            Self::DenseCloudFused => "denseCloudFused",
            Self::DenseTraceCapped => "denseTraceCapped",
            Self::MeshExtracted => "meshExtracted",
            Self::MeshOutsideEnvelope => "meshOutsideEnvelope",
            Self::SparseCapped => "sparseCapped",
            Self::ContentPrepared => "contentPrepared",
            Self::ResultReady => "resultReady",
            Self::TooFewFrames => "tooFewFrames",
            Self::PipelineFailed => "pipelineFailed",
            Self::RasterFailed => "rasterFailed",
            Self::Resuming => "resuming",
            Self::InputsChanged => "inputsChanged",
            Self::PairGeometryRejected => "pairGeometryRejected",
            Self::SeedPairFailed => "seedPairFailed",
            Self::MotionFrameTracked => "motionFrameTracked",
            Self::MotionTracksClassified => "motionTracksClassified",
            Self::BundleIteration => "bundleIteration",
            Self::MeshNotStored => "meshNotStored",
            Self::SurfaceLattice => "surfaceLattice",
            Self::MeshEmpty => "meshEmpty",
            Self::ResultWithoutMesh => "resultWithoutMesh",
            Self::FeaturesCapped => "featuresCapped",
            Self::MatchTraceCapped => "matchTraceCapped",
            Self::FrameReduced => "frameReduced",
            Self::FrameUnusable => "frameUnusable",
            Self::SurfaceFailed => "surfaceFailed",
            Self::NoCameraRegistered => "noCameraRegistered",
            Self::FewCamerasPlaced => "fewCamerasPlaced",
            Self::TooManyFrames => "tooManyFrames",
            Self::DenseCloudThinned => "denseCloudThinned",
            Self::DenseViewsChosen => "denseViewsChosen",
            Self::FrameStill => "frameStill",
            Self::StillFramesSkipped => "stillFramesSkipped",
            Self::NotEnoughMemory => "notEnoughMemory",
            Self::MemoryCeiling => "memoryCeiling",
            Self::FixedPosesUnsupported => "fixedPosesUnsupported",
            Self::OutputTooLarge => "outputTooLarge",
            Self::DuplicateFrameIndices => "duplicateFrameIndices",
            Self::ValidatingFrameIndices => "validatingFrameIndices",
        }
    }

    pub fn verdict(self) -> ToolRunVerdict {
        match self {
            Self::FrameSkipped | Self::FrameBlurred | Self::MatchAmbiguous | Self::CameraRejected | Self::DenseTraceCapped | Self::MeshOutsideEnvelope | Self::SparseCapped | Self::PairGeometryRejected | Self::SeedPairFailed | Self::FeaturesCapped | Self::MatchTraceCapped | Self::FrameReduced | Self::FewCamerasPlaced | Self::DenseCloudThinned | Self::DenseViewsChosen | Self::FrameStill | Self::StillFramesSkipped => ToolRunVerdict::Warning,
            Self::FrameUnreadable | Self::MatchAsymmetric | Self::PointsPruned | Self::TooFewFrames | Self::PipelineFailed | Self::NotEnoughMemory | Self::MemoryCeiling | Self::FixedPosesUnsupported | Self::OutputTooLarge | Self::DuplicateFrameIndices | Self::RasterFailed | Self::InputsChanged | Self::MeshNotStored | Self::MeshEmpty | Self::FrameUnusable | Self::SurfaceFailed | Self::NoCameraRegistered | Self::ResultWithoutMesh | Self::TooManyFrames => ToolRunVerdict::Danger,
            _ => ToolRunVerdict::Success,
        }
    }

    pub fn step_kind(self) -> ToolRunStepKind {
        if matches!(self, Self::ValidatingFrameIndices) { return ToolRunStepKind::Info; }
        match self.verdict() {
            ToolRunVerdict::Warning => ToolRunStepKind::Warning,
            ToolRunVerdict::Danger => ToolRunStepKind::Danger,
            ToolRunVerdict::Testing => ToolRunStepKind::Info,
            ToolRunVerdict::Success => ToolRunStepKind::Success,
        }
    }

    pub fn template(self) -> LocalizedLabel {
        match self {
            Self::FrameAccepted => LocalizedLabel::native("Frame[ {0}] accepted", "Bild[ {0}] angenommen"),
            Self::FrameSkipped => LocalizedLabel::native("Frame[ {0}] skipped by the sampling stride or frame limit", "Bild[ {0}] durch Abtastschritt oder Bildgrenze übersprungen"),
            Self::FrameBlurred => LocalizedLabel::native("Frame[ {0}] rejected as too blurred", "Bild[ {0}] als zu unscharf verworfen"),
            Self::FrameUnreadable => LocalizedLabel::native("Frame[ {0}] could not be decoded", "Bild[ {0}] konnte nicht dekodiert werden"),
            Self::FeaturesExtracted => LocalizedLabel::native("Details found[ in picture {0}: {1}]", "Details gefunden[ in Bild {0}: {1}]"),
            Self::MatchAccepted => LocalizedLabel::native("Match[ between frames {0} and {1}] accepted", "Zuordnung[ zwischen Bild {0} und {1}] angenommen"),
            Self::MatchAmbiguous => LocalizedLabel::native("Match[ between frames {0} and {1}] dropped as ambiguous", "Zuordnung[ zwischen Bild {0} und {1}] als mehrdeutig verworfen"),
            Self::MatchAsymmetric => LocalizedLabel::native("Match[ between frames {0} and {1}] dropped as one-sided", "Zuordnung[ zwischen Bild {0} und {1}] als einseitig verworfen"),
            Self::PairMatched => LocalizedLabel::native("Frames {0} and {1}: {2} matches", "Bilder {0} und {1}: {2} Zuordnungen"),
            Self::TracksBuilt => LocalizedLabel::native("{0} details followed across pictures", "{0} Details über mehrere Bilder verfolgt"),
            Self::CameraRegistered => LocalizedLabel::native("Camera[ of frame {0}] registered", "Kamera[ von Bild {0}] registriert"),
            Self::CameraRejected => LocalizedLabel::native("Camera[ of frame {0}] could not be registered", "Kamera[ von Bild {0}] konnte nicht registriert werden"),
            Self::PointsTriangulated => LocalizedLabel::native("Points located[: {0}]", "Punkte bestimmt[: {0}]"),
            Self::PointsPruned => LocalizedLabel::native("Inaccurate points removed[: {0}]", "Ungenaue Punkte entfernt[: {0}]"),
            Self::DepthMapEstimated => LocalizedLabel::native("Depth map {0}: {1} valid samples", "Tiefenkarte {0}: {1} gültige Stichproben"),
            Self::DenseCloudFused => LocalizedLabel::native("Surface points combined[: {0}]", "Oberflächenpunkte zusammengefügt[: {0}]"),
            Self::DenseTraceCapped => LocalizedLabel::native("Showing {0} of {1} dense points", "{0} von {1} dichten Punkten werden gezeigt"),
            Self::MeshExtracted => LocalizedLabel::native("Mesh with {0} vertices and {1} triangles extracted", "Netz mit {0} Eckpunkten und {1} Dreiecken extrahiert"),
            Self::MeshOutsideEnvelope => LocalizedLabel::native("Mesh with {0} vertices and {1} triangles exceeds the storable envelope", "Netz mit {0} Eckpunkten und {1} Dreiecken überschreitet die speicherbare Grenze"),
            Self::SparseCapped => LocalizedLabel::native("Keeping {0} of {1} sparse points", "{0} von {1} dünnen Punkten werden behalten"),
            Self::ContentPrepared => LocalizedLabel::native("Result data prepared ({0} parts, {1} bytes)", "Ergebnisdaten vorbereitet ({0} Teile, {1} Bytes)"),
            Self::ResultReady => LocalizedLabel::native("Result ready: {0} changes", "Ergebnis bereit: {0} Änderungen"),
            Self::TooFewFrames => LocalizedLabel::native("Only {0} frames accepted; at least 2 are needed", "Nur {0} Bilder angenommen; mindestens 2 werden benötigt"),
            Self::PipelineFailed => LocalizedLabel::native("Reconstruction failed in stage {0}", "Rekonstruktion in Stufe {0} fehlgeschlagen"),
            Self::RasterFailed => LocalizedLabel::native("A terrain raster could not be encoded", "Ein Geländeraster konnte nicht kodiert werden"),
            Self::Resuming => LocalizedLabel::native("Resumed; decisions so far: {0}", "Fortgesetzt; bisherige Entscheidungen: {0}"),
            Self::InputsChanged => LocalizedLabel::native("Frames, parameters or calibration changed since the run started; {0} provisional changes withdrawn", "Bilder, Parameter oder Kalibrierung haben sich seit dem Start geändert; {0} vorläufige Änderungen zurückgezogen"),
            Self::PairGeometryRejected => LocalizedLabel::native("Pictures {0} and {1}: {2} matches that do not fit together dropped", "Bilder {0} und {1}: {2} unpassende Zuordnungen verworfen"),
            Self::SeedPairFailed => LocalizedLabel::native("No adjacent frames share enough consistent matches to solve a first camera pair; the run registers no cameras", "Keine benachbarten Bilder teilen genug konsistente Zuordnungen für ein erstes Kamerapaar; der Lauf registriert keine Kameras"),
            Self::MotionFrameTracked => LocalizedLabel::native("Frame {0}: {1} points tracked", "Bild {0}: {1} Punkte verfolgt"),
            Self::MotionTracksClassified => LocalizedLabel::native("{0} motion tracks, {1} moving", "{0} Bewegungsspuren, davon {1} bewegt"),
            Self::BundleIteration => LocalizedLabel::native("Camera positions refined, pass {0}, round {1}: average error {2} px", "Kamerapositionen verfeinert, Durchgang {0}, Runde {1}: mittlerer Fehler {2} px"),
            Self::MeshNotStored => LocalizedLabel::native("The mesh could not be stored in the document; the run failed", "Das Netz konnte nicht im Dokument gespeichert werden; der Lauf ist fehlgeschlagen"),
            Self::SurfaceLattice => LocalizedLabel::native("Surface detail: {0} steps across the object (asked for: {1})", "Oberflächendetail: {0} Schritte quer über das Objekt (verlangt: {1})"),
            Self::MeshEmpty => LocalizedLabel::native("No surface could be built from {0} dense points; take more overlapping, sharp photos of a textured object", "Aus {0} dichten Punkten ließ sich keine Oberfläche bilden; mehr überlappende, scharfe Fotos eines strukturierten Objekts aufnehmen"),
            Self::ResultWithoutMesh => LocalizedLabel::native("No mesh: the run failed and its {0} provisional changes were discarded", "Kein Netz: Der Lauf ist fehlgeschlagen, seine {0} vorläufigen Änderungen wurden verworfen"),
            Self::FeaturesCapped => LocalizedLabel::native("Keeping {0} instead of {1} keypoints per frame to fit this many frames", "{0} statt {1} Schlüsselpunkte je Bild werden behalten, damit so viele Bilder passen"),
            Self::MatchTraceCapped => LocalizedLabel::native("Showing the first {0} match verdicts; all of them are counted", "Die ersten {0} Zuordnungsurteile werden gezeigt; gezählt werden alle"),
            Self::FrameReduced => LocalizedLabel::native("Frame {0} reduced to {1}×{2} pixels to fit memory", "Bild {0} auf {1}×{2} Pixel verkleinert, damit es in den Speicher passt"),
            Self::FrameUnusable => LocalizedLabel::native("Frame {0} has unusable pixel data; remove it and run again", "Bild {0} hat unbrauchbare Bilddaten; bitte entfernen und erneut starten"),
            Self::SurfaceFailed => LocalizedLabel::native("The surface could not be built from {0} dense points; raise the voxel size or lower the dense resolution", "Die Oberfläche ließ sich aus {0} dichten Punkten nicht bilden; Voxelgröße erhöhen oder dichte Auflösung senken"),
            Self::NoCameraRegistered => LocalizedLabel::native("No camera could be placed: {0} photos share too few recognisable points; photograph textured surfaces sharply and with overlapping views", "Keine Kamera ließ sich einordnen: {0} Fotos teilen zu wenige wiedererkennbare Punkte; strukturierte Flächen scharf und mit überlappenden Ansichten fotografieren"),
            Self::FewCamerasPlaced => LocalizedLabel::native("Only {0} of {1} photos could be placed; sharper photos with more overlap are needed", "Nur {0} von {1} Fotos ließen sich einordnen; nötig sind schärfere Fotos mit mehr Überlappung"),
            Self::TooManyFrames => LocalizedLabel::native("{0} photos do not fit in memory; at most {1} can be reconstructed at this feature count, so remove photos or lower the features per photo", "{0} Fotos passen nicht in den Speicher; bei dieser Merkmalszahl sind höchstens {1} möglich, daher Fotos entfernen oder die Merkmale je Foto verringern"),
            Self::DenseCloudThinned => LocalizedLabel::native("Dense cloud thinned to {0} of {1} points (maximum points setting)", "Dichte Wolke auf {0} von {1} Punkten ausgedünnt (Einstellung maximale Punkte)"),
            Self::DenseViewsChosen => LocalizedLabel::native("Depth from {0} of {1} photos", "Tiefe aus {0} von {1} Fotos"),
            Self::FrameStill => LocalizedLabel::native("Frame[ {0}] skipped: no movement", "Bild[ {0}] übersprungen: keine Bewegung"),
            Self::StillFramesSkipped => LocalizedLabel::native("{0} frames without movement skipped", "{0} Bilder ohne Bewegung übersprungen"),
            Self::NotEnoughMemory => LocalizedLabel::native("Not enough memory: the next step needs {0} MB more. Use fewer photos or a smaller image size.", "Nicht genügend Arbeitsspeicher: Der nächste Schritt braucht {0} MB mehr. Weniger Fotos oder eine kleinere Bildgröße verwenden."),
            Self::MemoryCeiling => LocalizedLabel::native("Stopped: {0} of {1} MB of memory are in use, too much to go on. Nothing was changed. Reload the page, then use fewer photos or a smaller image size.", "Angehalten: {0} von {1} MB Arbeitsspeicher sind belegt, zu viel zum Weiterrechnen. Nichts wurde geändert. Die Seite neu laden, dann weniger Fotos oder eine kleinere Bildgröße verwenden."),
            Self::FixedPosesUnsupported => LocalizedLabel::native("Fixed camera constraints could not be satisfied by one model transform within 1 mm, or a fixed camera was not placed. Partial fixed rotations are not yet supported; nothing was changed.", "Feste Kamerabedingungen konnten nicht durch eine Modelltransformation innerhalb von 1 mm erfüllt werden oder eine feste Kamera wurde nicht platziert. Teilweise feste Drehungen werden noch nicht unterstützt; nichts wurde geändert."),
            Self::OutputTooLarge => LocalizedLabel::native("The reconstruction result is too large to publish. Use fewer photos or shorter photo identifiers; nothing was changed.", "Das Rekonstruktionsergebnis ist zu groß zum Veröffentlichen. Weniger Fotos oder kürzere Fotokennungen verwenden; es wurde nichts geändert."),
            Self::DuplicateFrameIndices => LocalizedLabel::native("Two photos in one stream share a frame index. Give each photo a unique frame index; nothing was changed.", "Zwei Fotos in einem Stream teilen denselben Bildindex. Jedem Foto einen eindeutigen Bildindex zuweisen; es wurde nichts geändert."),
            Self::ValidatingFrameIndices => LocalizedLabel::native("Checking photo frame indices", "Bildindizes der Fotos werden geprüft"),
        }
    }
}

/// 🧵️ The reasons a trace row may carry: a row has no arguments, so their templates read complete without any.
pub const RECONSTRUCTION_TRACED_REASONS: [ReconstructionRunReason; 14] = [
    ReconstructionRunReason::FrameAccepted,
    ReconstructionRunReason::FrameSkipped,
    ReconstructionRunReason::FrameBlurred,
    ReconstructionRunReason::FrameUnreadable,
    ReconstructionRunReason::FrameStill,
    ReconstructionRunReason::FeaturesExtracted,
    ReconstructionRunReason::MatchAccepted,
    ReconstructionRunReason::MatchAmbiguous,
    ReconstructionRunReason::MatchAsymmetric,
    ReconstructionRunReason::CameraRegistered,
    ReconstructionRunReason::CameraRejected,
    ReconstructionRunReason::PointsTriangulated,
    ReconstructionRunReason::PointsPruned,
    ReconstructionRunReason::DenseCloudFused,
];

/// ⏯️ The reconstruction run declaration. `mutating`: its result is document content. `rebase: revalidate`:
/// an unrelated concurrent edit keeps the provisional result, and finalize re-checks that frames, parameters
/// and calibration still equal the run's inputs. `settings` reads nothing: every run input is document
/// state, so no config or window-config publication reconfigures it. `reconfigure: resume` therefore only
/// governs a rebuilt job, which replays deterministically to its last checkpoint without re-emitting anything.
pub fn reconstruction_run_definition() -> ToolRunDefinition {
    ToolRunDefinition { receiving: semio_framework_tool_run::ToolRunReceivingLimits::REPORTS,
        mutating: true,
        finalization: semio_framework_tool_run::ToolRunFinalization::Automatic,
        surface: semio_framework_tool_run::ToolRunSurface::Windows,
        rebase: ToolRunRebasePolicy::Revalidate,
        reconfigure: ToolRunReconfigurePolicy::Resume,
        unit: LocalizedLabel::native("decisions", "Entscheidungen"),
        stages: ReconstructionRunStage::ALL.iter().map(|stage| ToolRunStageDefinition { id: stage.id().into(), label: stage.label() }).collect(),
        counters: ReconstructionRunCounter::ALL.iter().map(|counter| ToolRunCounterDefinition { id: counter.id().into(), label: counter.label() }).chain([("elapsedSeconds", LocalizedLabel::native("Seconds elapsed", "Vergangene Sekunden")), ("percent", LocalizedLabel::native("Percent done", "Prozent erledigt"))].map(|(id, label)| ToolRunCounterDefinition { id: id.into(), label })).collect(),
        reasons: ReconstructionRunReason::ALL.iter().map(|reason| ToolRunReasonDefinition { code: reason.code(), id: reason.id().into(), verdict: reason.verdict(), template: reason.template() }).collect(),
        trace: ToolRunTraceKind::Instance3d,
        run_job: JobKindId::new(RECONSTRUCTION_RUN_JOB_KIND),
        revalidate_job: Some(JobKindId::new(RECONSTRUCTION_REVALIDATE_JOB_KIND)),
        settings: ToolRunSettingsReads::default(),
        windows: vec!["remodeling-main".into(), "remodeling-frames".into()],
        member: None,
    }
}
//#endregion 🔖️Contract
