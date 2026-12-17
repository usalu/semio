//! 💡 Rectangular artificial-light calculation-area room index.

/// 💡 Geometric room index for a rectangular artificial-light calculation area.
/// @see https://www.dena.de/fileadmin/dena/Publikationen/PDFs/2023/LEITFADEN_ENERGETISCHE_GEBAEUDEBILANZIERUNG_NACH_DIN_V_18599.pdf#page=173
pub fn lighting_room_index(length_m: f64, width_m: f64, luminaire_height_m: f64, workplane_height_m: f64) -> Option<f64> {
    if ![length_m, width_m, luminaire_height_m, workplane_height_m].iter().all(|value| value.is_finite())
        || length_m <= 0.0 || width_m <= 0.0 || workplane_height_m < 0.0 || luminaire_height_m <= workplane_height_m {
        return None;
    }
    let area = length_m * width_m;
    let denominator = (luminaire_height_m - workplane_height_m) * (length_m + width_m);
    if !area.is_finite() || area <= 0.0 || !denominator.is_finite() || denominator <= 0.0 { return None; }
    let index = area / denominator;
    (index.is_finite() && index > 0.0).then_some(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_index_matches_neutral_vectors() {
        for row in include_str!("🔣️.tsv").lines().skip(1) {
            let fields: Vec<_> = row.split('\t').collect();
            let number = |i: usize| fields[i].parse::<f64>().unwrap();
            let actual = lighting_room_index(number(1), number(2), number(3), number(4));
            if fields[5] == "invalid" {
                assert!(actual.is_none(), "{}", fields[0]);
            } else {
                let expected = number(5);
                assert!((actual.unwrap() - expected).abs() < 1e-12, "{}", fields[0]);
            }
        }
    }
}
