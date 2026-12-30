//! 🌉️ DIN V 18599-2:2018-09 §6.2.5 extended thermal-bridge correction.

/// 🏷️ The selected documented equivalence category.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BridgeCategory { A, B }

impl BridgeCategory {
    /// 🏷️ The flat surcharge of the category [W/(m²·K)] before any correction.
    pub fn base_surcharge(self) -> f64 {
        match self { Self::A => 0.05, Self::B => 0.03 }
    }
}

/// 📏️ One measured bridge, including its temperature-adjusted actual and matching reference Ψ values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BridgeCorrection {
    pub length_m: f64,
    pub actual_psi_w_mk: f64,
    pub reference_psi_w_mk: Option<f64>,
}

/// 🧮️ Calculate the documented correction, or return no result for non-finite or invalid inputs. Negative Ψ values of unlisted bridges can take it below the category value; the caller bounds it.
pub fn extended_bridge_surcharge(category: BridgeCategory, area_m2: f64, bridges: &[BridgeCorrection]) -> Option<f64> {
    if !area_m2.is_finite() || area_m2 <= 0.0 { return None; }
    let mut correction = 0.0;
    for bridge in bridges {
        if !bridge.length_m.is_finite() || bridge.length_m < 0.0 || !bridge.actual_psi_w_mk.is_finite() { return None; }
        let psi = match bridge.reference_psi_w_mk {
            Some(reference) if reference.is_finite() => (bridge.actual_psi_w_mk - reference).max(0.0),
            Some(_) => return None,
            None => bridge.actual_psi_w_mk,
        };
        correction += psi * bridge.length_m;
        if !correction.is_finite() { return None; }
    }
    let result = category.base_surcharge() + correction / area_m2;
    result.is_finite().then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_nonfinite_and_overflowing_inputs() {
        let bridge = BridgeCorrection { length_m: 1.0, actual_psi_w_mk: f64::NAN, reference_psi_w_mk: None };
        assert_eq!(extended_bridge_surcharge(BridgeCategory::A, 10.0, &[bridge]), None);
        let bridge = BridgeCorrection { length_m: 2.0, actual_psi_w_mk: f64::MAX, reference_psi_w_mk: None };
        assert_eq!(extended_bridge_surcharge(BridgeCategory::A, 10.0, &[bridge]), None);
        assert_eq!(extended_bridge_surcharge(BridgeCategory::A, f64::INFINITY, &[]), None);
    }

    #[test]
    fn extended_correction_matches_public_vectors() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("thermal-bridge-correction.json")).unwrap();
        for case in cases {
            let category = match case["base"].as_str().unwrap() { "A" => BridgeCategory::A, "B" => BridgeCategory::B, _ => unreachable!() };
            let bridges: Vec<_> = case["bridges"].as_array().unwrap().iter().map(|bridge| BridgeCorrection {
                length_m: bridge["length"].as_f64().unwrap(), actual_psi_w_mk: bridge["actual"].as_f64().unwrap(), reference_psi_w_mk: bridge["reference"].as_f64(),
            }).collect();
            let result = extended_bridge_surcharge(category, case["area"].as_f64().unwrap(), &bridges);
            match (result, case["expected"].as_f64()) {
                (Some(actual), Some(expected)) => assert!((actual - expected).abs() < 1e-12, "{}: {actual} != {expected}", case["id"]),
                (None, None) => (),
                (actual, expected) => panic!("{}: {actual:?} != {expected:?}", case["id"]),
            }
        }
    }
}
