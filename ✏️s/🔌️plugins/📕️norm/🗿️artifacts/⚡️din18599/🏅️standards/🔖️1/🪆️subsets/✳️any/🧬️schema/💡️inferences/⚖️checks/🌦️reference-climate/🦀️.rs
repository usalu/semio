//! 🌦️ Reference-climate basis of the monthly DIN V 18599 energy model.

use semio_s_artifact_norm_din18599_model::MonthlyClimate;

/// 📅️ The months in both languages, January first.
const MONTHS: [(&str, &str); 12] = [("January", "Januar"), ("February", "Februar"), ("March", "März"), ("April", "April"), ("May", "Mai"), ("June", "Juni"), ("July", "Juli"), ("August", "August"), ("September", "September"), ("October", "Oktober"), ("November", "November"), ("December", "Dezember")];

/// 🏷️ The months at these positions by name, in both languages.
pub(super) fn month_names(months: &[usize]) -> (String, String) {
    match months.len() {
        0 => ("no month".into(), "kein Monat".into()),
        12 => ("all months".into(), "alle Monate".into()),
        _ => (months.iter().map(|month| MONTHS[*month].0).collect::<Vec<_>>().join(", "), months.iter().map(|month| MONTHS[*month].1).collect::<Vec<_>>().join(", ")),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ReferenceClimateBasis {
    Reference,
    Project { temperature_months: Vec<usize>, irradiance_months: Vec<usize> },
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
        active.iter().zip(target).enumerate().filter(|(_, (used, published))| *used != published).map(|(month, _)| month).collect::<Vec<_>>()
    };
    let temperature_months = changes(&climate.theta_e_c, reference.theta_e_c);
    let irradiance_months = changes(&climate.g_h_w_m2, reference.g_h_w_m2);
    if temperature_months.is_empty() && irradiance_months.is_empty() {
        ReferenceClimateBasis::Reference
    } else {
        ReferenceClimateBasis::Project { temperature_months, irradiance_months }
    }
}
