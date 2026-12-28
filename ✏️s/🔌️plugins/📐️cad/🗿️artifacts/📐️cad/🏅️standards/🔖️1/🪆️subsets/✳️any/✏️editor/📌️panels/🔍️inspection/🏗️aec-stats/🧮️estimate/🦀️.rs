//! 🧮️ Scalar arithmetic for the authored CAD AEC estimates.

pub(crate) type StatValues = [(&'static str, f64); 4];

pub(crate) fn energy_demand(heated_volume: f64, envelope_area: f64) -> StatValues {
    let transmission_loss = envelope_area * 0.3 * 3000.0;
    let ventilation_loss = heated_volume * 12.0;
    let annual_heating_demand = transmission_loss + ventilation_loss;
    let specific_demand = if heated_volume > 0.0 {
        annual_heating_demand / heated_volume
    } else {
        0.0
    };
    [
        ("heatedVolume", heated_volume),
        ("envelopeArea", envelope_area),
        ("annualHeatingDemand", annual_heating_demand),
        ("specificDemand", specific_demand),
    ]
    .map(finite_value)
}

pub(crate) fn structure_stability(element_count: usize, structural_volume: f64, sizes: [f64; 3]) -> StatValues {
    let [x, y, z] = sizes;
    let footprint = (x * y).max(x * z).max(y * z).max(1e-6);
    let height = x.max(y).max(z).max(1e-6);
    let stability_index = if sizes.iter().any(|size| size.is_nan()) {
        0.0
    } else {
        (1.0 / (1.0 + height / footprint.sqrt())).clamp(0.0, 1.0)
    };
    let values = [
        ("elementCount", element_count as f64),
        ("structuralVolume", structural_volume),
        ("estimatedMass", structural_volume * 2500.0 / 1000.0),
        ("stabilityIndex", stability_index),
    ];
    if element_count == 0 {
        values.map(|(key, _)| (key, 0.0))
    } else {
        values.map(finite_value)
    }
}

fn finite_value((key, value): (&'static str, f64)) -> (&'static str, f64) {
    (key, if value.is_finite() { value } else { 0.0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authored_aec_estimates_match_neutral_fixture() {
        for row in include_str!("../🧪️tests/🧫️fixtures/🔣️.csv").lines().skip(1) {
            let fields: Vec<_> = row.split(',').collect();
            let number = |column: usize| fields[column].parse::<f64>().unwrap();
            let (keys, values) = match fields[1] {
                "energy" => (
                    ["heatedVolume", "envelopeArea", "annualHeatingDemand", "specificDemand"],
                    energy_demand(number(3), number(4)),
                ),
                "structure" => (
                    ["elementCount", "structuralVolume", "estimatedMass", "stabilityIndex"],
                    structure_stability(fields[2].parse().unwrap(), number(3), [number(5), number(6), number(7)]),
                ),
                stat => panic!("unknown CAD stat {stat}"),
            };
            for (index, ((key, value), expected_key)) in values.into_iter().zip(keys).enumerate() {
                assert_eq!(key, expected_key, "{}", fields[0]);
                let expected = number(8 + index);
                let tolerance = 1e-12 * expected.abs().max(1.0);
                assert!((value - expected).abs() <= tolerance, "{} {key}: {value}", fields[0]);
            }
        }
    }
}
