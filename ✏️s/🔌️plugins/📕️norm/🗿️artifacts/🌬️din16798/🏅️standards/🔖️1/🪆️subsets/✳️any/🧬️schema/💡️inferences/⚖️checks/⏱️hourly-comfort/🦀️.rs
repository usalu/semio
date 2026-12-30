//! ⏱️ DIN EN 16798-1 NA.4.1 operative temperatures over occupied hours.

use semio_s_plugin_norm_compliance::{AnnexChoice, ndp_cell};

/// 📋️ The registry values of NA.4.1.2 and NA.4.1.3, read once for a whole year of hours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct HourlyRule {
    base_c: f64,
    slope: f64,
    outdoor_min_c: f64,
    outdoor_max_c: f64,
    band_k: f64,
    pub departure_max_k: f64,
    pub exceedance_share_percent: f64,
}

impl HourlyRule {
    pub(super) fn read() -> Self {
        let cell = |key| ndp_cell("ndp.en16798-1.hourly", &[key], AnnexChoice::De);
        Self {
            base_c: cell("base"),
            slope: cell("slope"),
            outdoor_min_c: cell("outdoor-min"),
            outdoor_max_c: cell("outdoor-max"),
            band_k: cell("band"),
            departure_max_k: cell("departure-max"),
            exceedance_share_percent: cell("exceedance-share"),
        }
    }

    fn comfort_temperature_c(&self, outdoor_mean_c: f64) -> f64 {
        self.base_c + self.slope * outdoor_mean_c.max(self.outdoor_min_c).min(self.outdoor_max_c)
    }

    /// ⏳️ Hours of the occupied time during which the band may be left in each direction.
    pub(super) fn allowed_hours(&self, occupied_hours: f64) -> f64 {
        occupied_hours * self.exceedance_share_percent / 100.0
    }

    /// 📏️ Category II degree-hour allowance for each direction.
    pub(super) fn allowed_degree_hours(&self, occupied_hours: f64) -> f64 {
        self.allowed_hours(occupied_hours) * self.departure_max_k
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct OccupiedHour {
    pub outdoor_mean_c: f64,
    pub operative_c: f64,
    pub occupied_fraction: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Deviation {
    pub hours: f64,
    pub degree_hours: f64,
    pub greatest_k: f64,
}

impl Deviation {
    fn record(&mut self, excess_k: f64, occupied_fraction: f64) {
        if excess_k > 0.0 {
            self.hours += occupied_fraction;
            self.degree_hours += excess_k * occupied_fraction;
            self.greatest_k = self.greatest_k.max(excess_k);
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct HourlyComfort {
    pub occupied_hours: f64,
    pub colder: Deviation,
    pub warmer: Deviation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum CategoryIiTemperatureLimits {
    Within,
    Outside,
    DurationBoundary,
}

impl HourlyComfort {
    /// 🧭️ Compare cold and warm excursions separately under NA.4.1.3.
    pub(super) fn category_ii_temperature_limits(&self, rule: &HourlyRule) -> CategoryIiTemperatureLimits {
        let allowed_hours = rule.allowed_hours(self.occupied_hours);
        let allowed_degree_hours = rule.allowed_degree_hours(self.occupied_hours);
        let rounding = self.occupied_hours * f64::EPSILON * 8.0;
        let mut at_duration_boundary = false;
        for side in [self.colder, self.warmer] {
            if side.greatest_k > rule.departure_max_k
                || side.hours > allowed_hours + rounding
                || side.degree_hours > allowed_degree_hours + rounding
            {
                return CategoryIiTemperatureLimits::Outside;
            }
            at_duration_boundary |= (side.hours - allowed_hours).abs() <= rounding;
        }
        if at_duration_boundary {
            return CategoryIiTemperatureLimits::DurationBoundary;
        }
        CategoryIiTemperatureLimits::Within
    }
}

/// 🌤️ Return the German national annex comfort temperature for an hourly outdoor mean.
pub fn german_hourly_comfort_temperature_c(outdoor_mean_c: f64) -> f64 {
    HourlyRule::read().comfort_temperature_c(outdoor_mean_c)
}

/// 🌡️ Accumulate departures from the applicable band in each direction.
pub(super) fn hourly_comfort(rule: &HourlyRule, hours: impl IntoIterator<Item = OccupiedHour>) -> Option<HourlyComfort> {
    let mut outcome = HourlyComfort::default();
    for hour in hours {
        let OccupiedHour {
            outdoor_mean_c,
            operative_c,
            occupied_fraction,
        } = hour;
        if occupied_fraction == 0.0 {
            continue;
        }
        if !outdoor_mean_c.is_finite()
            || !operative_c.is_finite()
            || !(0.0..=1.0).contains(&occupied_fraction)
        {
            return None;
        }
        let comfort_c = rule.comfort_temperature_c(outdoor_mean_c);
        outcome.occupied_hours += occupied_fraction;
        outcome.colder.record(comfort_c - rule.band_k - operative_c, occupied_fraction);
        outcome.warmer.record(operative_c - (comfort_c + rule.band_k), occupied_fraction);
    }
    (outcome.occupied_hours > 0.0
        && outcome.colder.degree_hours.is_finite()
        && outcome.warmer.degree_hours.is_finite())
    .then_some(outcome)
}
