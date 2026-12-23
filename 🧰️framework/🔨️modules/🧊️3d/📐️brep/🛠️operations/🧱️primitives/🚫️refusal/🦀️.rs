//! 🚫️ Typed refusals of the primitive, curve, surface and sweep constructors, each with an English
//! and a German reason. A refusal replaces geometry these constructors cannot build correctly.

use semio_framework_3d_brep_representation::error::KernelError;

/// 🚫️ Why a primitive, curve, surface or sweep was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimitiveRefusal {
    LineLength,
    SizeNotPositive,
    PointNotFinite,
    PointsCoincide,
    PolygonSides,
    SplineDegree,
    SplinePoints,
    SplineControls,
    HelixAxis,
    HelixTurns,
    HelixTooLong,
    FaceDegenerate,
    FaceNotPlanar,
    SweepTooLong,
}

impl PrimitiveRefusal {
    /// 🔖️ Stable language-neutral identifier.
    pub const fn code(self) -> &'static str {
        match self {
            Self::LineLength => "curve.line-length",
            Self::SizeNotPositive => "curve.size-not-positive",
            Self::PointNotFinite => "curve.point-not-finite",
            Self::PointsCoincide => "curve.points-coincide",
            Self::PolygonSides => "curve.polygon-sides",
            Self::SplineDegree => "curve.spline-degree",
            Self::SplinePoints => "curve.spline-points",
            Self::SplineControls => "curve.spline-controls",
            Self::HelixAxis => "curve.helix-axis",
            Self::HelixTurns => "curve.helix-turns",
            Self::HelixTooLong => "curve.helix-too-long",
            Self::FaceDegenerate => "surface.face-degenerate",
            Self::FaceNotPlanar => "surface.face-not-planar",
            Self::SweepTooLong => "sweep.too-long",
        }
    }

    /// 🌍️ The reason in English and German.
    pub const fn text(self) -> (&'static str, &'static str) {
        match self {
            Self::LineLength => ("The line needs two different end points", "Die Linie braucht zwei verschiedene Endpunkte"),
            Self::SizeNotPositive => ("Every radius and semi-axis must be greater than zero", "Jeder Radius und jede Halbachse muss größer als null sein"),
            Self::PointNotFinite => ("Every coordinate must be a finite number", "Jede Koordinate muss eine endliche Zahl sein"),
            Self::PointsCoincide => ("Two neighbouring points coincide", "Zwei benachbarte Punkte fallen zusammen"),
            Self::PolygonSides => ("A regular polygon has from 3 through 65536 sides", "Ein regelmäßiges Vieleck hat 3 bis 65536 Seiten"),
            Self::SplineDegree => ("The spline degree must be a whole number of at least 1", "Der Splinegrad muss eine ganze Zahl von mindestens 1 sein"),
            Self::SplinePoints => ("A spline needs at least 2 different points", "Ein Spline braucht mindestens 2 verschiedene Punkte"),
            Self::SplineControls => ("The control point count must exceed the degree and must not exceed the number of points", "Die Anzahl der Kontrollpunkte muss größer als der Grad sein und darf die Anzahl der Punkte nicht übersteigen"),
            Self::HelixAxis => ("The helix axis must not be the zero vector", "Die Achse der Schraubenlinie darf nicht der Nullvektor sein"),
            Self::HelixTurns => ("The number of turns must not be zero", "Die Windungszahl darf nicht null sein"),
            Self::HelixTooLong => ("The helix has too many turns for its radius", "Die Schraubenlinie hat für ihren Radius zu viele Windungen"),
            Self::FaceDegenerate => ("The boundary encloses no area", "Die Begrenzung umschließt keine Fläche"),
            Self::FaceNotPlanar => ("The boundary points do not lie in one plane", "Die Begrenzungspunkte liegen nicht in einer Ebene"),
            Self::SweepTooLong => ("The sweep has too many turns", "Der Austragungskörper hat zu viele Windungen"),
        }
    }
}

/// 🔧️ What a constructor changed so that ordinary input still has a result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PrimitiveAdjustment {
    SplineDegreeReduced { degree: usize },
    RepeatedPointsMerged { count: usize },
    ProfileTurnedToPath,
    PointsFlattened { deviation: f64 },
    FaceBilinear { deviation: f64 },
    PolygonSidesCapped { sides: usize },
    FlatHelixSingleTurn,
    HelixCoarsened { tolerance: f64 },
}

impl PrimitiveAdjustment {
    /// 🔖️ Stable language-neutral identifier.
    pub const fn code(self) -> &'static str {
        match self {
            Self::SplineDegreeReduced { .. } => "curve.spline-degree-reduced",
            Self::RepeatedPointsMerged { .. } => "curve.repeated-points-merged",
            Self::ProfileTurnedToPath => "sweep.profile-turned-to-path",
            Self::PointsFlattened { .. } => "surface.points-flattened",
            Self::FaceBilinear { .. } => "surface.face-bilinear",
            Self::PolygonSidesCapped { .. } => "curve.polygon-sides-capped",
            Self::FlatHelixSingleTurn => "curve.helix-single-turn",
            Self::HelixCoarsened { .. } => "curve.helix-coarsened",
        }
    }

    /// 🌍️ What was adjusted, in English and German.
    pub fn text(self) -> (String, String) {
        let mut texts = (String::new(), String::new());
        let _ = self.write_text(false, &mut texts.0);
        let _ = self.write_text(true, &mut texts.1);
        texts
    }

    /// ✍️ Writes the sentence of one language without allocating; `german` selects German, otherwise English.
    pub fn write_text(self, german: bool, out: &mut dyn std::fmt::Write) -> std::fmt::Result {
        match self {
            Self::SplineDegreeReduced { degree } => if german { write!(out, "Zu wenige Punkte für den Splinegrad: Grad {degree} wurde verwendet") } else { write!(out, "Too few points for the spline degree: degree {degree} was used") },
            Self::RepeatedPointsMerged { count } => if german { write!(out, "Wiederholte Nachbarpunkte nur einmal verwendet: {count} ausgelassen") } else { write!(out, "Repeated neighbouring points used once: {count} left out") },
            Self::ProfileTurnedToPath => if german { out.write_str("Der Pfad beginnt in der Profilebene: Das Profil wurde senkrecht zum Pfad gedreht") } else { out.write_str("The path starts in the profile plane: the profile was turned perpendicular to the path") },
            Self::PointsFlattened { deviation } => if german { write!(out, "Die Punkte wurden auf ihre Ausgleichsebene verschoben, höchstens um {deviation:.3e}") } else { write!(out, "The points were moved onto their best-fit plane, by at most {deviation:.3e}") },
            Self::FaceBilinear { deviation } => if german { write!(out, "Die vier Punkte liegen nicht in einer Ebene (größter Abstand {deviation:.3e}): Eine bilineare Fläche durch sie wurde erzeugt") } else { write!(out, "The four points are not in one plane (largest distance {deviation:.3e}): a bilinear face through them was built") },
            Self::PolygonSidesCapped { sides } => if german { write!(out, "Zu viele Seiten: {sides} wurden verwendet") } else { write!(out, "Too many sides: {sides} were used") },
            Self::FlatHelixSingleTurn => if german { out.write_str("Eine Schraubenlinie ohne Steigung überdeckt sich nach einer Windung selbst: Eine volle Windung wurde erzeugt") } else { out.write_str("A helix without pitch overlaps itself after one turn: one full turn was built") },
            Self::HelixCoarsened { tolerance } => if german { write!(out, "Die Schraubenlinie hat viele Windungen: Sie folgt der wahren Schraubenlinie auf {tolerance:.3e} genau") } else { write!(out, "The helix has many turns: it follows the true helix within {tolerance:.3e}") },
        }
    }

    /// 🏷️ The name of the one value the sentences state, if they state one.
    pub const fn parameter_name(self) -> Option<&'static str> {
        match self {
            Self::SplineDegreeReduced { .. } => Some("degree"),
            Self::RepeatedPointsMerged { .. } => Some("count"),
            Self::PointsFlattened { .. } | Self::FaceBilinear { .. } => Some("deviation"),
            Self::PolygonSidesCapped { .. } => Some("sides"),
            Self::HelixCoarsened { .. } => Some("tolerance"),
            Self::ProfileTurnedToPath | Self::FlatHelixSingleTurn => None,
        }
    }

    /// 🔢️ Writes the value named by [`Self::parameter_name`] without allocating.
    pub fn write_parameter(self, out: &mut dyn std::fmt::Write) -> std::fmt::Result {
        match self {
            Self::SplineDegreeReduced { degree: number } | Self::RepeatedPointsMerged { count: number } | Self::PolygonSidesCapped { sides: number } => write!(out, "{number}"),
            Self::PointsFlattened { deviation: value } | Self::FaceBilinear { deviation: value } | Self::HelixCoarsened { tolerance: value } => write!(out, "{value}"),
            Self::ProfileTurnedToPath | Self::FlatHelixSingleTurn => Ok(()),
        }
    }
}

impl std::fmt::Display for PrimitiveAdjustment {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (english, german) = self.text();
        write!(formatter, "{}: {english} / {german}", self.code())
    }
}

impl std::fmt::Display for PrimitiveRefusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (english, german) = self.text();
        write!(formatter, "{}: {english} / {german}", self.code())
    }
}

impl From<PrimitiveRefusal> for KernelError {
    fn from(refusal: PrimitiveRefusal) -> Self {
        KernelError::InvalidInput(refusal.to_string())
    }
}

impl PrimitiveAdjustment {
    /// 📣️ This adjustment as a result notice.
    pub fn notice(self) -> semio_framework_diagnostic::notice::Notice {
        let (english, german) = self.text();
        let params: Vec<(&str, String)> = self.parameter_name().map(|name| {
            let mut value = String::new();
            let _ = self.write_parameter(&mut value);
            (name, value)
        }).into_iter().collect();
        semio_framework_diagnostic::notice::Notice::new(self.code(), &params, english, german)
    }
}
