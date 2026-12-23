//! 🏄️ Surface/surface intersection of the 3D boundary-representation kernel, with the numeric plumbing and the typed
//! refusals that every intersection kind shares. `semio-framework-3d-brep-intersect` sits on top and re-exports
//! all of it under its own paths.

// #region 🔖️Submodules

#[path = "🤝️intersection-numerics/🦀️.rs"]
pub mod intersection_numerics;
#[path = "🏄️surface-surface/🦀️.rs"]
pub mod surface_surface;

// #endregion 🔖️Submodules

// #region 🔖️Refusals

/// ⚖️ Allocation-free refusal from the bounded linear intersection equations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LineIntersectionRefusal {
    InvalidTolerance,
    InvalidRange,
    InvalidSpline,
    ContactCapacity,
    DegenerateDirection,
    DegenerateConic,
    Infinite,
    NonFinite,
    UnresolvedContact,
}

impl LineIntersectionRefusal {
    pub const fn message(self) -> &'static str {
        match self {
            Self::InvalidTolerance => "tolerance must be positive and finite",
            Self::InvalidRange => "intersection trim must have finite ordered endpoints within the source domain",
            Self::InvalidSpline => "plane intersection requires a continuous spline with finite knots and positive finite weights",
            Self::ContactCapacity => "plane intersection has more than four distinct contacts",
            Self::DegenerateDirection => "zero-length line direction",
            Self::DegenerateConic => "conic intersection requires finite radii larger than tolerance",
            Self::Infinite => "infinitely many intersections",
            Self::NonFinite => "intersection requires finite arithmetic",
            Self::UnresolvedContact => "contact could not be isolated within the admitted precision",
        }
    }
}

impl From<LineIntersectionRefusal> for semio_framework_3d_brep_representation::error::IntersectError {
    fn from(error: LineIntersectionRefusal) -> Self {
        match error {
            LineIntersectionRefusal::Infinite => Self::Tangent,
            _ => Self::Degenerate(error.message().into()),
        }
    }
}

/// 🚫️ Typed refusal of a curve or surface evaluation or trace, with its English and German text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EvaluationRefusal {
    NonFiniteParameter,
    UndefinedTangent,
    UntracedContact,
}

impl EvaluationRefusal {
    /// 🇬️🇧️ English refusal text.
    pub const fn message(self) -> &'static str {
        match self {
            Self::NonFiniteParameter => "evaluation requires finite parameters",
            Self::UndefinedTangent => "curve tangent is undefined where the derivative vanishes",
            Self::UntracedContact => "surfaces meet but no intersection branch could be traced",
        }
    }

    /// 🇩️🇪️ German refusal text.
    pub const fn message_de(self) -> &'static str {
        match self {
            Self::NonFiniteParameter => "Die Auswertung erfordert endliche Parameter",
            Self::UndefinedTangent => "Die Kurventangente ist unbestimmt, wo die Ableitung verschwindet",
            Self::UntracedContact => "Die Flächen treffen sich, aber kein Schnittast ließ sich verfolgen",
        }
    }

    /// 🎚️ The parameter to evaluate for a finite request: the request itself inside `[lo, hi]`, otherwise wrapped
    /// into a periodic direction or moved to the nearest end.
    pub fn admit_parameter(value: f64, (lo, hi): (f64, f64), periodic: bool) -> Result<f64, Self> {
        if !value.is_finite() {
            return Err(Self::NonFiniteParameter);
        }
        let slack = 1e-9 * (1.0 + value.abs());
        if value >= lo - slack && value <= hi + slack {
            return Ok(value);
        }
        Ok(if periodic && (hi - lo).is_finite() && hi > lo { lo + (value - lo).rem_euclid(hi - lo) } else if periodic { value } else { value.max(lo).min(hi) })
    }
}

// #endregion 🔖️Refusals
