//! 🪢️ EN 1998-3:2005 A.4.4.4(1) circular-column FRP clamping estimates.

use super::positive;

pub struct FrpSpliceClamp {
    pub diameter: f64,
    pub bar_area: f64,
    pub bar_strength: f64,
    pub perimeter: f64,
    pub bar_count: f64,
    pub bar_diameter: f64,
    pub cover: f64,
    pub splice_length: f64,
    pub existing_pressure: f64,
    pub frp_modulus: f64,
}

impl FrpSpliceClamp {
    /// 📏️ Estimates required clamping pressure in MPa and jacket thickness in mm under A.38 and A.37.
    pub fn estimate(&self) -> Option<(f64, f64)> {
        if ![self.diameter, self.bar_area, self.bar_strength, self.perimeter, self.bar_count,
            self.bar_diameter, self.splice_length, self.frp_modulus].into_iter().all(positive)
            || self.bar_count.fract() != 0.0
            || ![self.cover, self.existing_pressure].into_iter().all(|value| value.is_finite() && value >= 0.0)
        {
            return None;
        }
        let width = self.perimeter / (2.0 * self.bar_count) + 2.0 * (self.bar_diameter + self.cover);
        let area = width * self.splice_length;
        if !positive(area) {
            return None;
        }
        let pressure = self.bar_area * self.bar_strength / area;
        let thickness = self.diameter * (pressure - self.existing_pressure) / (2.0 * self.frp_modulus * 0.001);
        (positive(pressure) && positive(thickness)).then_some((pressure, thickness))
    }
}

#[cfg(test)]
#[test]
fn shared_circular_splice_cases() {
    for case in include_str!("../frp-splice.tsv").lines().skip(1) {
        let row: Vec<_> = case.split('\t').collect();
        let number = |index: usize| row[index].parse::<f64>().unwrap();
        let input = FrpSpliceClamp {
            diameter: number(0), bar_area: number(1), bar_strength: number(2), perimeter: number(3),
            bar_count: number(4), bar_diameter: number(5), cover: number(6), splice_length: number(7),
            existing_pressure: number(8), frp_modulus: number(9),
        };
        match input.estimate() {
            Some((pressure, thickness)) => {
                assert!((pressure - number(10)).abs() < 1e-10);
                assert!((thickness - number(11)).abs() < 1e-10);
            }
            None => assert_eq!(&row[10..], ["NA", "NA"]),
        }
    }
}
