//! 🌡️ Local thermal comfort design limits from DIN EN 16798-1:2022-03 Table NA.4.

use super::{ComfortCategory, part_1};
use semio_s_plugin_norm_compliance::{AnnexChoice, ndp_cell};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalComfortDesign {
    pub draught_limit_percent: f64,
    pub winter_speed_limit_m_s: f64,
    pub summer_speed_limit_m_s: f64,
    pub vertical_discomfort_percent: f64,
    pub vertical_difference_limit_k: f64,
    pub floor_discomfort_percent: f64,
    pub floor_range_c: [f64; 2],
    pub radiant_discomfort_percent: f64,
    pub radiant_limits_k: [f64; 4],
}

/// 📋️ Reference rows for the published categories. NA.2 establishes the German Category II basis.
pub fn german_local_comfort_design(category: ComfortCategory) -> Option<LocalComfortDesign> {
    let draught_limit_percent = part_1::draught_limit_percent(AnnexChoice::De, category)?;
    let cell = |key| ndp_cell("ndp.en16798-1.local", &[category.key(), key], AnnexChoice::De);
    Some(LocalComfortDesign {
        draught_limit_percent,
        winter_speed_limit_m_s: cell("winter-speed-max"),
        summer_speed_limit_m_s: cell("summer-speed-max"),
        vertical_discomfort_percent: cell("vertical-discomfort"),
        vertical_difference_limit_k: cell("vertical-max"),
        floor_discomfort_percent: cell("floor-discomfort"),
        floor_range_c: ["floor-min", "floor-max"].map(cell),
        radiant_discomfort_percent: cell("radiant-discomfort"),
        radiant_limits_k: ["radiant-warm-ceiling-max", "radiant-cool-wall-max", "radiant-cool-ceiling-max", "radiant-warm-wall-max"].map(cell),
    })
}

/// 🧮️ Outcome for one documented NA.4 measurement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum LocalComfortOutcome {
    Within,
    Outside,
    Unverified,
}

impl LocalComfortDesign {
    /// 📏️ Compare the head-to-ankle increase at 1.1 and 0.1 m to the table limit.
    pub(super) fn vertical(self, head_c: Option<f64>, ankle_c: Option<f64>) -> LocalComfortOutcome {
        let viable = |t: &f64| t.is_finite() && *t >= -273.15;
        let difference_k = head_c.filter(viable).zip(ankle_c.filter(viable)).map(|(head, ankle)| head - ankle);
        nonnegative_limit(difference_k, |v| v <= self.vertical_difference_limit_k)
    }

    /// 🦶️ Compare floor surface temperature to the inclusive table interval.
    pub(super) fn floor(self, temperature_c: Option<f64>) -> LocalComfortOutcome {
        let Some(value) = temperature_c.filter(|v| v.is_finite() && *v >= -273.15) else {
            return LocalComfortOutcome::Unverified;
        };
        let [min, max] = self.floor_range_c;
        if (min..=max).contains(&value) { LocalComfortOutcome::Within } else { LocalComfortOutcome::Outside }
    }

    /// ♨️ Compare the four directional radiant magnitudes to their strict table limits.
    pub(super) fn radiant(self, values: [Option<f64>; 4]) -> [LocalComfortOutcome; 4] {
        std::array::from_fn(|i| nonnegative_limit(values[i], |v| v < self.radiant_limits_k[i]))
    }
}

fn nonnegative_limit(value: Option<f64>, within: impl FnOnce(f64) -> bool) -> LocalComfortOutcome {
    let Some(value) = value.filter(|v| v.is_finite() && *v >= 0.0) else {
        return LocalComfortOutcome::Unverified;
    };
    if within(value) { LocalComfortOutcome::Within } else { LocalComfortOutcome::Outside }
}
