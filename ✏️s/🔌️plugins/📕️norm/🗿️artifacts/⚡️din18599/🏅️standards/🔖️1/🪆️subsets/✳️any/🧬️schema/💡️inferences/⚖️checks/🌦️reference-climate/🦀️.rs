//! 🌦️ Reference-climate basis of the monthly DIN V 18599 energy model.

use semio_s_artifact_norm_din18599_model::MonthlyClimate;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ReferenceClimateBasis {
    Reference,
    Project { temperature_months: usize, irradiance_months: usize },
    Invalid,
}

/// 📅 Compares active monthly temperature and horizontal irradiance with the checked-in Potsdam series.
pub(super) fn classify(climate: &MonthlyClimate) -> ReferenceClimateBasis {
    if !climate.theta_e_c.iter().all(|value| value.is_finite() && *value >= -273.15)
        || !climate.g_h_w_m2.iter().all(|value| value.is_finite() && *value >= 0.0)
    {
        return ReferenceClimateBasis::Invalid;
    }

    let reference = MonthlyClimate::potsdam_reference();
    let changes = |active: &[f64; 12], target: [f64; 12]| {
        active.iter().copied().zip(target).filter(|(used, published)| used != published).count()
    };
    let temperature_months = changes(&climate.theta_e_c, reference.theta_e_c);
    let irradiance_months = changes(&climate.g_h_w_m2, reference.g_h_w_m2);
    if temperature_months == 0 && irradiance_months == 0 {
        ReferenceClimateBasis::Reference
    } else {
        ReferenceClimateBasis::Project { temperature_months, irradiance_months }
    }
}
