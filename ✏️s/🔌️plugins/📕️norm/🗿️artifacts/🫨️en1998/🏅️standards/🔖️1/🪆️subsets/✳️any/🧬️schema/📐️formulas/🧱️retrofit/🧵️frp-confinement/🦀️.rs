//! 🧵️ FRP confinement pressure under EN 1998-3:2005+AC:2013 A.4.4.3(3)–(5).

/// 📐️ A fully wrapped circular or rounded rectangular section.
#[derive(Clone, Copy)]
pub enum Section {
    Circular { diameter: f64 },
    Rectangular { width: f64, height: f64, radius: f64 },
}

/// 🧮️ Applied lateral confinement pressure in the same stress units as the FRP modulus.
pub fn pressure(section: Section, thickness: f64, modulus: f64, adopted_strain: f64, ultimate_strain: f64, clear_gap: f64) -> Option<f64> {
    if ![thickness, modulus, adopted_strain, ultimate_strain].into_iter().all(|v| v.is_finite() && v > 0.0)
        || adopted_strain >= ultimate_strain || !clear_gap.is_finite() || clear_gap < 0.0 {
        return None;
    }
    let (dimension, shape_factor) = match section {
        Section::Circular { diameter } if diameter.is_finite() && diameter > 0.0 => (diameter, 1.0),
        Section::Rectangular { width, height, radius } if [width, height, radius].into_iter().all(|v| v.is_finite() && v > 0.0) && radius <= width.min(height) / 2.0 => {
            let dimension = width.max(height);
            (dimension, 2.0 * radius / dimension)
        }
        _ => return None,
    };
    if clear_gap >= 2.0 * dimension { return None; }
    let pressure = 2.0 * modulus * adopted_strain * thickness / dimension * shape_factor * (1.0 - clear_gap / (2.0 * dimension)).powi(2);
    pressure.is_finite().then_some(pressure)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publisher_equations_match_shared_vectors() {
        for line in include_str!("📊️cases.tsv").lines().skip(1) {
            let row = line.split("\t").collect::<Vec<_>>();
            let n = |i: usize| row[i].parse::<f64>().unwrap();
            let section = if row[0] == "circle" { Section::Circular { diameter: n(1) } } else { Section::Rectangular { width: n(2), height: n(3), radius: n(4) } };
            let actual = pressure(section, n(5), n(6), n(7), n(8), n(9)).unwrap();
            assert!((actual - n(10)).abs() < 1e-10, "{line}");
        }
    }

    #[test]
    fn rejects_invalid_strain_geometry_and_gap() {
        let c = Section::Circular { diameter: 400.0 };
        assert!(pressure(c, 1.2, 165000.0, 0.015, 0.015, 0.0).is_none());
        assert!(pressure(c, 1.2, 165000.0, 0.01, 0.015, 800.0).is_none());
        assert!(pressure(Section::Rectangular { width: 300.0, height: 400.0, radius: 151.0 }, 1.2, 165000.0, 0.01, 0.015, 0.0).is_none());
    }
}
