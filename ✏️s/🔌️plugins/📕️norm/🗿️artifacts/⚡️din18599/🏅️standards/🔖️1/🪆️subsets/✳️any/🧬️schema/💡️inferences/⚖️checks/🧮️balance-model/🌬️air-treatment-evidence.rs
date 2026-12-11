//! 🌬️ DIN V 18599-3:2018-09 §7.5 documented-indicator denormalization.

/// 🔋 Denormalize a separately documented, already corrected process indicator for one period.
pub fn documented_air_treatment_kwh(period: &str, process: &str, indicator_kwh_per_m3_h: f64, airflow_m3_h: f64, indicator_reference: &str, airflow_reference: &str) -> Option<f64> {
    if !(period == "annual" || matches!(period, "01" | "02" | "03" | "04" | "05" | "06" | "07" | "08" | "09" | "10" | "11" | "12"))
        || !matches!(process, "heating" | "cooling" | "humidification" | "dehumidification")
        || indicator_reference.trim().is_empty() || airflow_reference.trim().is_empty()
        || !indicator_kwh_per_m3_h.is_finite() || indicator_kwh_per_m3_h < 0.0
        || !airflow_m3_h.is_finite() || airflow_m3_h < 0.0 { return None; }
    let energy = indicator_kwh_per_m3_h * airflow_m3_h;
    energy.is_finite().then_some(energy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documented_period_vectors() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("air-treatment-evidence.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let result = documented_air_treatment_kwh(case["period"].as_str().unwrap(), case["process"].as_str().unwrap(), case["indicatorKwhPerM3H"].as_f64().unwrap(), case["airflowM3H"].as_f64().unwrap(), case["indicatorReference"].as_str().unwrap(), case["airflowReference"].as_str().unwrap());
            assert_eq!(result, case["expected"].as_f64(), "{}", case["id"]);
        }
        assert_eq!(documented_air_treatment_kwh("annual", "heating", f64::NAN, 1.0, "basis", "flow"), None);
    }
}
