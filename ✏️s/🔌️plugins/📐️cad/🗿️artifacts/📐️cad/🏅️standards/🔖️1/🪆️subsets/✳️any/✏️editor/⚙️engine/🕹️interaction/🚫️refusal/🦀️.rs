//! 🚫️ Why a commit is refused: a closed, typed reason with a stable code and its English and German words, and the
//! one subject those words name.
//! @see [`super::CommitOutcome::Rejected`]

use semio_framework_3d_brep_engine::BrepError;
use semio_ui_locale::{Locale, LocalizedLabel, Terminology};

macro_rules! refusals {
    ($($variant:ident => $code:literal, $en:literal, $de:literal;)+) => {
        /// 🏷️ The reasons a commit is refused for.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum RefusalReason {
            $($variant),+
        }

        impl RefusalReason {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            pub fn code(self) -> &'static str {
                match self {
                    $(Self::$variant => $code),+
                }
            }

            pub fn label(self) -> LocalizedLabel {
                match self {
                    $(Self::$variant => LocalizedLabel::native($en, $de)),+
                }
            }
        }
    };
}

refusals! {
    FlatBase => "flat-base", "the base has no area: click away from both lines of the first corner", "die Grundfläche ist leer: klicke abseits beider Linien der ersten Ecke";
    SamePoint => "same-point", "the same point twice spans nothing: pick another point", "derselbe Punkt zweimal ergibt nichts: wähle einen anderen Punkt";
    ZeroValue => "zero-value", "the value must be more than zero", "der Wert muss größer als null sein";
    EmptyStep => "empty-step", "this leaves nothing to build: give another point or value", "daraus entsteht nichts: wähle einen anderen Punkt oder Wert";
    DegenerateAnnotation => "degenerate-annotation", "the picked points span nothing to dimension", "die gewählten Punkte spannen nichts zum Bemaßen auf";
    DegenerateWorkPlane => "degenerate-work-plane", "the picked points define no plane", "die gewählten Punkte bestimmen keine Ebene";
    NoteNeedsText => "note-needs-text", "type the text of the note", "gib den Text der Notiz ein";
    NothingToCommit => "nothing-to-commit", "nothing to commit", "nichts zu übernehmen";
    NothingToBuild => "nothing-to-build", "there is nothing to build", "es gibt nichts zu bauen";
    InvalidBox => "invalid-box", "every part and opening needs a width, depth and height above zero", "jedes Bauteil und jede Öffnung braucht Breite, Tiefe und Höhe größer als null";
    PickHost => "pick-host", "click a host such as a wall first", "klicke zuerst ein Trägerelement an, etwa eine Wand";
    PickHostPoint => "pick-host-point", "pick a point on the host", "wähle einen Punkt auf dem Trägerelement";
    NotInDocument => "not-in-document", "{subject} is not in the document", "{subject} ist nicht im Dokument";
    NotSolid => "not-solid", "{subject} is not a solid", "{subject} ist kein Volumenkörper";
    NoKernelSolid => "no-kernel-solid", "{subject} has no solid shape to work on", "{subject} hat keine Volumenform zum Bearbeiten";
    OpeningMissesHost => "opening-misses-host", "an opening misses its host", "eine Öffnung liegt außerhalb ihres Trägerelements";
    OpeningOverlaps => "opening-overlaps", "the opening overlaps an existing opening of {subject}", "die Öffnung überschneidet eine vorhandene Öffnung in {subject}";
    OpeningSplitsHost => "opening-splits-host", "the opening would split {subject} into separate bodies", "die Öffnung würde {subject} in getrennte Körper teilen";
    Kernel => "kernel", "this shape cannot be built: change a point or a value", "diese Form lässt sich nicht erzeugen: ändere einen Punkt oder Wert";
    EmptyShape => "empty-shape", "the operation produced an empty shape", "die Operation ergab eine leere Form";
    LostSolid => "lost-solid", "splitting the result lost a solid: try another cut", "beim Aufteilen ging ein Volumenkörper verloren: versuche einen anderen Schnitt";
    UnknownAction => "unknown-action", "unknown commit action {subject}", "unbekannte Abschlussaktion {subject}";
    SelectCurvesOrSolids => "select-curves-or-solids", "select curves or solids", "wähle Kurven oder Volumenkörper";
    MirrorNeedsLine => "mirror-needs-line", "mirroring needs a mirror line and a selection", "Spiegeln braucht eine Spiegelachse und eine Auswahl";
    SelectCurve => "select-curve", "select a curve", "wähle eine Kurve";
    SelectClosedCurve => "select-closed-curve", "select a closed curve", "wähle eine geschlossene Kurve";
    FaceNeedsClosedCurve => "face-needs-closed-curve", "a face needs a closed curve", "eine Fläche braucht eine geschlossene Kurve";
    LoftNeedsTwoCurves => "loft-needs-two-curves", "a loft needs at least two curves", "ein Loft braucht mindestens zwei Kurven";
    NetworkNeedsFourCurves => "network-needs-four-curves", "a network surface needs four boundary curves, got {subject}", "eine Netzfläche braucht vier Randkurven, erhalten: {subject}";
    CurvesNotClosed => "curves-not-closed", "the four curves do not form a closed loop", "die vier Kurven bilden keine geschlossene Schleife";
    ZeroDistance => "zero-distance", "the distance must not be zero", "der Abstand darf nicht null sein";
    ExtrudeUpright => "extrude-upright", "the direction lies in the plane of the profile", "die Richtung liegt in der Ebene des Profils";
    CornerSize => "corner-size", "enter a radius or distance greater than zero", "gib einen Radius oder Abstand größer als null ein";
    ZeroSize => "zero-size", "every side must be greater than zero", "jede Seite muss größer als null sein";
    ZeroRadius => "zero-radius", "the radius must be greater than zero", "der Radius muss größer als null sein";
    ZeroHeight => "zero-height", "the height must not be zero", "die Höhe darf nicht null sein";
    OffsetDistance => "offset-distance", "enter an offset distance", "gib einen Versatzabstand ein";
    SelectSurface => "select-surface", "select a surface", "wähle eine Fläche";
    NotPlaneSurface => "not-plane-surface", "{subject} is not a plane surface", "{subject} ist keine ebene Fläche";
    SelectSolidOperand => "select-solid-operand", "select at least one solid per operand", "wähle je Operand mindestens einen Volumenkörper";
    UnionNeedsTwo => "union-needs-two", "a union needs at least two solids", "eine Vereinigung braucht mindestens zwei Volumenkörper";
    DegeneratePlane => "degenerate-plane", "the cutting plane is degenerate", "die Schnittebene ist entartet";
    NotACutter => "not-a-cutter", "{subject} cannot cut: only planes and curves do", "{subject} kann nicht schneiden: nur Ebenen und Kurven schneiden";
    VerticalCutter => "vertical-cutter", "a vertical curve does not define a cutting plane", "eine senkrechte Kurve bestimmt keine Schnittebene";
    SelectCutter => "select-cutter", "select at least one cutter", "wähle mindestens ein Schneidwerkzeug";
    TargetVanished => "target-vanished", "a selected object is no longer in the document", "ein ausgewähltes Objekt ist nicht mehr im Dokument";
    CuttersMiss => "cutters-miss", "the cutters do not cross the selection", "die Schneidwerkzeuge kreuzen die Auswahl nicht";
    ExplodeNeedsPlanarFaces => "explode-needs-planar-faces", "explode needs planar faces without holes", "Zerlegen braucht ebene Flächen ohne Löcher";
    SelectToExplode => "select-to-explode", "select curves or solids to explode", "wähle Kurven oder Volumenkörper zum Zerlegen";
    SelectToCut => "select-to-cut", "select curves or solids to cut", "wähle Kurven oder Volumenkörper zum Schneiden";
    NoCurveLeft => "no-curve-left", "the edit left no curve", "die Bearbeitung ließ keine Kurve übrig";
    JoinNeedsTwo => "join-needs-two", "join needs at least two curves", "Verbinden braucht mindestens zwei Kurven";
    NoSharedEnd => "no-shared-end", "the curves share no end point", "die Kurven haben keinen gemeinsamen Endpunkt";
    NoCurvePair => "no-curve-pair", "there is no curve pair", "es gibt kein Kurvenpaar";
    ZeroLengthSegment => "zero-length-segment", "a curve meets the corner in a zero-length segment", "eine Kurve trifft die Ecke mit einem Segment der Länge null";
    CurvesParallel => "curves-parallel", "the curves are parallel", "die Kurven sind parallel";
    CurvesNotCoplanar => "curves-not-coplanar", "the curves are not coplanar", "die Kurven liegen nicht in einer Ebene";
    CornerUnreached => "corner-unreached", "the curves do not reach the corner from their near ends", "die Kurven erreichen die Ecke nicht von ihren nahen Enden";
    CornerOnEnd => "corner-on-end", "the corner lies on the far end of a curve", "die Ecke liegt auf dem fernen Ende einer Kurve";
    CurvesCollinear => "curves-collinear", "the curves are collinear", "die Kurven liegen auf einer Geraden";
    TwoDifferentCurves => "two-different-curves", "the corner needs two different curves", "die Ecke braucht zwei verschiedene Kurven";
    CornerTooLarge => "corner-too-large", "the corner size exceeds the curves; the largest that fits is {subject}", "das Eckmaß ist größer als die Kurven; höchstens {subject}";
    DegenerateCorner => "degenerate-corner", "the corner is degenerate", "die Ecke ist entartet";
    PickSolidEdges => "pick-solid-edges", "pick edges of a solid, or a flat face without openings", "wähle Kanten eines Körpers oder eine ebene Fläche ohne Öffnungen";
    EdgesOneSolid => "edges-one-solid", "all edges must belong to one solid", "alle Kanten müssen zum selben Körper gehören";
    NoEdges => "no-edges", "pick at least one edge", "wähle mindestens eine Kante";
    EdgeGone => "edge-gone", "a picked edge is no longer part of the solid", "eine gewählte Kante gehört nicht mehr zum Körper";
    RadiusTooLarge => "radius-too-large", "the size must be at most {subject}", "das Maß darf höchstens {subject} sein";
    EdgeCurved => "edge-curved", "only straight edges and full circles can be blended yet", "bisher lassen sich nur gerade Kanten und volle Kreise runden oder fasen";
    FaceCurved => "face-curved", "only edges between flat faces, or of a cylinder standing square to one, can be blended yet", "bisher lassen sich nur Kanten zwischen ebenen Flächen oder an einem senkrecht stehenden Zylinder runden oder fasen";
    FacesFlat => "faces-flat", "the two faces of this edge are level with each other", "die beiden Flächen dieser Kante liegen in einer Ebene";
    CornerMixed => "corner-mixed", "a corner with inward and outward edges cannot be blended yet", "eine Ecke mit inneren und äußeren Kanten lässt sich noch nicht runden oder fasen";
    CornerUnequal => "corner-unequal", "these two edges meet at different angles: add the third edge or drop one", "diese beiden Kanten treffen unter verschiedenen Winkeln zusammen: nimm die dritte Kante dazu oder eine weg";
    CornerSkewed => "corner-skewed", "this corner is too skewed to blend all three edges", "diese Ecke ist zu schief, um alle drei Kanten zu runden oder zu fasen";
    CornerCrowded => "corner-crowded", "more than three edges meet at a corner", "in einer Ecke treffen mehr als drei Kanten zusammen";
    EdgeHoleRim => "edge-hole-rim", "edges on the rim of an opening cannot be rounded or cut yet", "Kanten am Rand einer Öffnung können noch nicht abgerundet oder gefast werden";
    SelectFace => "select-face", "select a face", "wähle eine Fläche";
    SelectSolid => "select-solid", "select a solid", "wähle einen Volumenkörper";
    VertexNotInDocument => "vertex-not-in-document", "vertex {subject} is not in the document", "Eckpunkt {subject} ist nicht im Dokument";
    SelectToTransform => "select-to-transform", "select objects to transform", "wähle Objekte zum Transformieren";
    CopyCount => "copy-count", "the number of copies must be a whole number from 1 to 256", "die Anzahl der Kopien muss eine ganze Zahl von 1 bis 256 sein";
    InvalidSpacing => "invalid-spacing", "the spacing must be a vector", "der Abstand muss ein Vektor sein";
    InvalidFlag => "invalid-flag", "{subject} must be true or false", "{subject} muss wahr oder falsch sein";
    PositiveFactor => "positive-factor", "the scale factor must be greater than zero", "der Skalierfaktor muss größer als null sein";
    InvalidAxis => "invalid-axis", "the axis must be a unit vector", "die Achse muss ein Einheitsvektor sein";
    InvalidDirection => "invalid-direction", "the direction must be a unit vector", "die Richtung muss ein Einheitsvektor sein";
    DegreeRange => "degree-range", "the degree must be a whole number from 1 to 5", "der Grad muss eine ganze Zahl von 1 bis 5 sein";
    CurveNeedsPoints => "curve-needs-points", "the curve needs at least {subject} points", "die Kurve braucht mindestens {subject} Punkte";
    RepeatedPoint => "repeated-point", "two consecutive points coincide", "zwei aufeinanderfolgende Punkte fallen zusammen";
    LoftNeedsClosedCurves => "loft-needs-closed-curves", "a loft needs closed, unbranched curves", "ein Loft braucht geschlossene, unverzweigte Kurven";
    ClosedLoftNeedsThree => "closed-loft-needs-three", "a closed loft needs at least three curves", "ein geschlossenes Loft braucht mindestens drei Kurven";
    LoftSectionsDiffer => "loft-sections-differ", "all loft curves need the same number of segments", "alle Loft-Kurven brauchen gleich viele Segmente";
    SlopeUnsupported => "slope-unsupported", "{subject} cannot be sloped", "{subject} kann nicht geneigt werden";
    MitreUnsupported => "mitre-unsupported", "{subject} cannot be mitred", "{subject} kann nicht auf Gehrung geschnitten werden";
    OpeningReachesMitre => "opening-reaches-mitre", "an opening reaches into the mitred end of {subject}", "eine Öffnung reicht in das auf Gehrung geschnittene Ende von {subject}";
    CornerNeedsStraightEnds => "corner-needs-straight-ends", "a corner needs straight segments where the curves meet", "eine Ecke braucht gerade Segmente an der Stelle, wo die Kurven zusammentreffen";
    NotAWireRecord => "not-a-wire-record", "select whole curves", "wähle ganze Kurven";
    BrokenCurve => "broken-curve", "the curve must be one connected, unbranched chain", "die Kurve muss eine zusammenhängende, unverzweigte Kette sein";
    SweepOneSection => "sweep-one-section", "a sweep takes exactly one cross section", "ein Sweep braucht genau einen Querschnitt";
    SweepCurvedSection => "sweep-curved-section", "a cross section with arcs can only be swept along one straight rail leaving its plane, or along one circular rail", "ein Querschnitt mit Bögen lässt sich nur entlang einer geraden Leitkurve, die seine Ebene verlässt, oder entlang einer kreisförmigen Leitkurve ziehen";
    SweepCircleRail => "sweep-circle-rail", "along a circular rail the cross section needs straight or circular edges in a plane through the circle axis, on one side of that axis", "entlang einer kreisförmigen Leitkurve braucht der Querschnitt gerade oder kreisförmige Kanten in einer Ebene durch die Kreisachse, auf einer Seite dieser Achse";
    SweepClosedRail => "sweep-closed-rail", "the only closed rail possible is one full circle with a sweep along one rail", "als geschlossene Leitkurve ist nur ein Vollkreis bei einem Sweep entlang einer Leitkurve möglich";
    SectionOffRail => "section-off-rail", "the cross section must sit at an end of the rail", "der Querschnitt muss an einem Ende der Leitkurve liegen";
    NetworkCornersAmbiguous => "network-corners-ambiguous", "the patch corners are ambiguous: select four boundary curves", "die Ecken der Fläche sind mehrdeutig: wähle vier Randkurven";
    MeshCannotMirror => "mesh-cannot-mirror", "the mesh {subject} cannot be mirrored", "das Netz {subject} kann nicht gespiegelt werden";
    PickOneSolid => "pick-one-solid", "pick one solid", "wähle genau einen Volumenkörper";
    PickFlatFaces => "pick-flat-faces", "pick flat faces without openings on one solid", "wähle ebene Flächen ohne Öffnungen an einem Körper";
    WallThickness => "wall-thickness", "enter a wall thickness greater than zero", "gib eine Wandstärke größer als null ein";
    DraftAngle => "draft-angle", "enter a draft angle other than zero, below 89 degrees", "gib einen Schrägungswinkel ungleich null unter 89 Grad ein";
    AxisTooShort => "axis-too-short", "pick two different points for the axis", "wähle zwei verschiedene Punkte für die Achse";
    TurnAngle => "turn-angle", "enter an angle other than zero, at most 360 degrees", "gib einen Winkel ungleich null bis höchstens 360 Grad ein";
    PipeTooThick => "pipe-too-thick", "the pipe radius must be smaller than the bend radius", "der Rohrradius muss kleiner als der Biegeradius sein";
    TubeTooThick => "tube-too-thick", "the tube radius must be smaller than the ring radius", "der Rohrradius muss kleiner als der Ringradius sein";
    SideCount => "side-count", "the number of sides must be a whole number from 3 to 64", "die Seitenzahl muss eine ganze Zahl von 3 bis 64 sein";
    BoreTooWide => "bore-too-wide", "the inner radius must be smaller than the outer radius", "der Innenradius muss kleiner als der Außenradius sein";
    OffsetCollapses => "offset-collapses", "the offset is larger than the curve allows", "der Versatz ist größer, als die Kurve zulässt";
    OffsetFreeform => "offset-freeform", "only lines, arcs and circles can be offset", "nur Linien, Bögen und Kreise lassen sich versetzen";
    HelixPitch => "helix-pitch", "enter a pitch other than zero", "gib eine Steigung ungleich null ein";
    HelixTurns => "helix-turns", "the number of turns must be greater than zero", "die Zahl der Windungen muss größer als null sein";
    MeshCannotShear => "mesh-cannot-shear", "the mesh {subject} cannot be scaled along a slanted axis", "das Netz {subject} kann nicht entlang einer schrägen Achse skaliert werden";
}

/// 🚫️ One refused commit: its reason and the subject (an id, a count, or a diagnostic detail the words do not show).
#[derive(Clone, Debug, PartialEq)]
pub struct CommitRefusal {
    pub reason: RefusalReason,
    pub subject: Option<String>,
}

impl RefusalReason {
    /// 🎯️ This reason about `subject`.
    pub fn of(self, subject: impl ToString) -> CommitRefusal {
        CommitRefusal { reason: self, subject: Some(subject.to_string()) }
    }
}

impl CommitRefusal {
    /// 🗣️ The words shown to the user, a measured subject with the locale's decimal separator.
    pub fn text(&self, terminology: Terminology, locale: Locale) -> String {
        let mut subject = self.subject.clone().unwrap_or_default();
        if matches!((self.reason, locale), (RefusalReason::CornerTooLarge | RefusalReason::RadiusTooLarge, Locale::De)) {
            subject = subject.replace('.', ",");
        }
        self.reason.label().resolve(terminology, locale).replace("{subject}", &subject)
    }

    /// 🔑️ The stored form: `code`, or `code:subject`.
    pub fn key(&self) -> String {
        match &self.subject {
            Some(subject) => format!("{}:{subject}", self.reason.code()),
            None => self.reason.code().into(),
        }
    }

    /// 🔎️ Reads [`CommitRefusal::key`] back.
    pub fn parse(key: &str) -> Option<Self> {
        let (code, subject) = key.split_once(':').map_or((key, None), |(code, subject)| (code, Some(subject.to_string())));
        RefusalReason::ALL.iter().find(|reason| reason.code() == code).map(|reason| Self { reason: *reason, subject })
    }
}

impl From<RefusalReason> for CommitRefusal {
    fn from(reason: RefusalReason) -> Self {
        Self { reason, subject: None }
    }
}

impl From<BrepError> for CommitRefusal {
    fn from(error: BrepError) -> Self {
        match error {
            BrepError::EmptyResult => RefusalReason::EmptyShape.into(),
            other => RefusalReason::Kernel.of(other),
        }
    }
}
