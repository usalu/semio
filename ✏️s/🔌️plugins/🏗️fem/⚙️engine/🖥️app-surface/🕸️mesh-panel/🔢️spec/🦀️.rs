//! 🔢️ The numeric ranges, defaults and choices of every mesh and solver row, in one table the panel and its tests read.
//!
//! 🔗️ The ranges restate the schema's `violation()` of `FemMeshSettings`, `FemSingularitySettings`, `FemAdaptiveSettings` and `FemAnalysisSettings`; the panel tests of both artifacts pin every bound against those functions, so a drifting table fails there.

//#region 🔖️NumberSpec
/// 🔢️ One numeric row: the command field it edits, its admitted interval, its step and its schema default.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NumberSpec {
    pub field: &'static str,
    pub min: f64,
    pub max: f64,
    pub min_open: bool,
    pub max_open: bool,
    pub step: f64,
    pub default: Option<f64>,
    pub whole: bool,
}

impl NumberSpec {
    #[allow(clippy::too_many_arguments)]
    const fn new(field: &'static str, min: f64, max: f64, min_open: bool, max_open: bool, step: f64, default: Option<f64>, whole: bool) -> Self {
        Self { field, min, max, min_open, max_open, step, default, whole }
    }

    /// ✍️ The control range accepted by the portable editing command.
    pub const fn authoring(self) -> Self {
        if self.whole && self.max > u32::MAX as f64 {
            Self { max: u32::MAX as f64, max_open: false, ..self }
        } else {
            self
        }
    }

    /// 🛡️ Whether the schema admits `value` in this row.
    pub fn admits(&self, value: f64) -> bool {
        value.is_finite() && (if self.min_open { value > self.min } else { value >= self.min }) && (if self.max_open { value < self.max } else { value <= self.max }) && (!self.whole || value.fract() == 0.0)
    }

    /// 📐️ The interval in mathematical notation, `[0, 33]` or `(0, ∞)`.
    pub fn range_text(&self) -> String {
        let open = if self.min_open { '(' } else { '[' };
        if self.max.is_infinite() {
            format!("{open}{}, \u{221e})", number_text(self.min))
        } else {
            format!("{open}{}, {}{}", number_text(self.min), number_text(self.max), if self.max_open { ')' } else { ']' })
        }
    }

    /// 🏷️ The schema default as text, or `None` for a row that has no default value (an automatic size).
    pub fn default_text(&self) -> Option<String> {
        self.default.map(number_text)
    }
}

/// 🔢️ Decodes an unsigned 32-bit count without rounding, clamping, or saturation.
pub fn exact_u32(value: f64) -> Option<u32> {
    if (0.0..=u32::MAX as f64).contains(&value) && value.fract() == 0.0 {
        Some(value as u32)
    } else {
        None
    }
}

/// 🔢️ A number without the trailing `.0` a whole value would carry into an input.
pub fn number_text(value: f64) -> String {
    if value.fract().abs() < f64::EPSILON && value.abs() < 1.0e15 {
        format!("{value:.0}")
    } else {
        format!("{value}")
    }
}
//#endregion 🔖️NumberSpec

//#region 🔖️Tables
const INF: f64 = f64::INFINITY;

pub const GLOBAL_SIZE: NumberSpec = NumberSpec::new("size", 0.0, INF, true, true, 0.05, None, false);
pub const MIN_SIZE: NumberSpec = NumberSpec::new("minSize", 0.0, INF, true, true, 0.001, Some(0.001), false);
pub const MAX_SIZE: NumberSpec = NumberSpec::new("maxSize", 0.0, INF, true, true, 0.5, Some(10.0), false);
pub const GROWTH_RATE: NumberSpec = NumberSpec::new("growthRate", 1.0, INF, false, true, 0.05, Some(1.3), false);
pub const MIN_ANGLE: NumberSpec = NumberSpec::new("minAngle", 0.0, 33.0, false, false, 1.0, Some(25.0), false);
pub const MAX_ELEMENTS: NumberSpec = NumberSpec::new("maxElements", 1.0, INF, false, true, 1000.0, Some(50000.0), true);
pub const SMOOTHING_ITERATIONS: NumberSpec = NumberSpec::new("smoothingIterations", 0.0, 20.0, false, false, 1.0, Some(3.0), true);
pub const CORNER_ANGLE: NumberSpec = NumberSpec::new("singularities.cornerAngle", 180.0, 360.0, true, true, 5.0, Some(200.0), false);
pub const SIZE_RATIO: NumberSpec = NumberSpec::new("singularities.sizeRatio", 0.0, 1.0, true, false, 0.05, Some(0.2), false);
pub const SINGULARITY_RADIUS: NumberSpec = NumberSpec::new("singularities.radius", 0.0, INF, true, true, 0.1, None, false);
pub const TARGET_ERROR: NumberSpec = NumberSpec::new("adaptive.targetError", 0.0, 100.0, true, true, 0.5, Some(5.0), false);
pub const ADAPTIVE_ITERATIONS: NumberSpec = NumberSpec::new("adaptive.maxIterations", 1.0, 10.0, false, false, 1.0, Some(3.0), true);
pub const SINGULAR_REACH: NumberSpec = NumberSpec::new("adaptive.singularReach", 0.5, 10.0, false, false, 0.5, Some(2.0), false);
pub const PASS_GROWTH: NumberSpec = NumberSpec::new("adaptive.passGrowth", 1.0, 64.0, false, false, 0.5, Some(4.0), false);

pub const LOCAL_SIZE: NumberSpec = NumberSpec::new("size", 0.0, INF, true, true, 0.05, None, false);
pub const LOCAL_RADIUS: NumberSpec = NumberSpec::new("radius", 0.0, INF, true, true, 0.1, None, false);

pub const MODAL_COUNT: NumberSpec = NumberSpec::new("modalCount", 0.0, INF, false, true, 1.0, None, true);
pub const BUCKLING_COUNT: NumberSpec = NumberSpec::new("bucklingCount", 0.0, INF, false, true, 1.0, None, true);
pub const TOLERANCE: NumberSpec = NumberSpec::new("tolerance", 0.0, INF, true, true, 1.0e-9, Some(1.0e-8), false);
pub const SOLVER_ITERATIONS: NumberSpec = NumberSpec::new("maxIterations", 1.0, INF, false, true, 100.0, Some(10000.0), true);
pub const RESIDUAL_LIMIT: NumberSpec = NumberSpec::new("residualLimit", 0.0, INF, true, true, 1.0e-7, Some(1.0e-6), false);
pub const EIGEN_TOLERANCE: NumberSpec = NumberSpec::new("eigenTolerance", 0.0, INF, true, true, 1.0e-7, Some(1.0e-6), false);
pub const EIGEN_ITERATIONS: NumberSpec = NumberSpec::new("eigenMaxIterations", 1.0, INF, false, true, 10.0, Some(200.0), true);

/// 🔢️ Every number row of the mesh panel's settings, in display order.
pub const MESH_NUMBER_SPECS: [NumberSpec; 14] = [GLOBAL_SIZE, MIN_SIZE, MAX_SIZE, GROWTH_RATE, MIN_ANGLE, MAX_ELEMENTS, SMOOTHING_ITERATIONS, CORNER_ANGLE, SIZE_RATIO, SINGULARITY_RADIUS, TARGET_ERROR, ADAPTIVE_ITERATIONS, SINGULAR_REACH, PASS_GROWTH];

/// 🔢️ Every number row of the solver settings, in display order.
pub const SOLVER_NUMBER_SPECS: [NumberSpec; 5] = [TOLERANCE, SOLVER_ITERATIONS, RESIDUAL_LIMIT, EIGEN_TOLERANCE, EIGEN_ITERATIONS];

/// 🔘️ The element orders the schema knows, as the `setMeshSettings` `order` field spells them.
pub const ORDER_KEYS: [&str; 2] = ["linear", "quadratic"];
/// 🌀️ The singularity modes, as `singularities.mode` spells them.
pub const SINGULARITY_MODE_KEYS: [&str; 3] = ["off", "detect", "refine"];
/// 🧮️ The solver families, as `solver` spells them.
pub const SOLVER_KEYS: [&str; 2] = ["direct", "iterative"];
/// 🎛️ The preconditioners, as `preconditioner` spells them.
pub const PRECONDITIONER_KEYS: [&str; 2] = ["jacobi", "ssor"];
/// 🧱️ The plane formulations, as `formulation` spells them.
pub const FORMULATION_KEYS: [&str; 2] = ["planeStress", "planeStrain"];
//#endregion 🔖️Tables

//#region 🔖️Range
/// 🛡️ The interval a typed `value` of the named mesh row leaves, as the row writes it (`[1, 10]`, whole rows `[1, 10] ∩ ℤ`), or `None` when the row admits it or no number row carries `field`.
pub fn mesh_range_violation(field: &str, value: f64) -> Option<String> {
    range_violation(&MESH_NUMBER_SPECS, field, value)
}

/// 🛡️ The interval a typed `value` of the named solver row leaves, or `None`.
pub fn solver_range_violation(field: &str, value: f64) -> Option<String> {
    range_violation(&SOLVER_NUMBER_SPECS, field, value)
}

fn range_violation(specs: &[NumberSpec], field: &str, value: f64) -> Option<String> {
    specs.iter().find(|spec| spec.field == field).filter(|spec| !spec.admits(value)).map(|spec| if spec.whole { format!("{} \u{2229} \u{2124}", spec.range_text()) } else { spec.range_text() })
}
//#endregion 🔖️Range

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editable_counts_use_portable_command_bounds() {
        let max = u32::MAX as f64;
        for spec in [MAX_ELEMENTS, MODAL_COUNT, BUCKLING_COUNT, SOLVER_ITERATIONS, EIGEN_ITERATIONS] {
            let authoring = spec.authoring();
            assert!(authoring.admits(max), "{}", spec.field);
            assert!(!authoring.admits(max + 1.0), "{}", spec.field);
            assert!(!authoring.admits(2.5), "{}", spec.field);
            assert!(spec.admits(max + 1.0), "{}", spec.field);
        }
        assert_eq!(ADAPTIVE_ITERATIONS.authoring(), ADAPTIVE_ITERATIONS);
        assert_eq!(SMOOTHING_ITERATIONS.authoring(), SMOOTHING_ITERATIONS);
        assert_eq!(EIGEN_TOLERANCE.authoring(), EIGEN_TOLERANCE);
    }
}
