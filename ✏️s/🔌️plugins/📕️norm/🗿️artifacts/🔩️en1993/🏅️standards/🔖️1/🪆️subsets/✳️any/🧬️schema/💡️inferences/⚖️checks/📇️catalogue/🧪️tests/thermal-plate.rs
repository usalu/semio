//! 🧪️ Bounded transient plate conduction against the neutral Fluent VMFL050 reference.

use super::evaluators::thermal_plate::{solve, Plate};

fn benchmark() -> (Plate, serde_json::Value) {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("thermal-plate.json")).unwrap();
    let number = |name: &str| fixture[name].as_f64().unwrap();
    let flux = std::array::from_fn(|i| fixture["flux"][i].as_f64().unwrap());
    (Plate { width: number("width"), height: number("height"), density: number("density"), capacity: number("capacity"), conductivity: number("conductivity"), initial: number("initial"), duration: number("duration"), flux, x: 0.0, y: 0.15 }, fixture)
}

#[test]
fn plate_thermal_field_agrees_with_published_independent_benchmark() {
    let (mut plate, fixture) = benchmark();
    for point in fixture["points"].as_array().unwrap() {
        plate.x = point["x"].as_f64().unwrap();
        plate.y = point["y"].as_f64().unwrap();
        let actual = solve(&plate, 80, 8, &mut |_, _| true).unwrap();
        let coarse = solve(&plate, 40, 8, &mut |_, _| true).unwrap();
        assert!((coarse - actual).abs() < 0.3, "coarse={coarse} fine={actual}");
        let tolerance = point["tolerance"].as_f64().unwrap();
        assert!((actual - point["target"].as_f64().unwrap()).abs() < tolerance, "{actual}");
        assert!((actual - point["fluent"].as_f64().unwrap()).abs() < tolerance, "{actual}");
    }
}

#[test]
fn plate_thermal_field_preserves_equilibrium_and_allows_cooling() {
    let (mut plate, _) = benchmark();
    plate.flux = [0.0; 4];
    assert!((solve(&plate, 40, 4, &mut |_, _| true).unwrap() - plate.initial).abs() < 1e-10);
    plate.flux[0] = -1000.0;
    assert!(solve(&plate, 40, 4, &mut |_, _| true).unwrap() < plate.initial);
}

#[test]
fn plate_thermal_field_refuses_invalid_or_cancelled_work() {
    let (mut plate, _) = benchmark();
    assert!(solve(&plate, 80, 8, &mut |_, _| false).is_err());
    plate.density = 0.0;
    assert!(solve(&plate, 80, 8, &mut |_, _| true).is_err());
    plate.density = 8995.67;
    assert!(solve(&plate, 1000, 1000, &mut |_, _| true).is_err());
    for (nx, ny) in [(0, 0), (0, 4), (1, 4), (4, 1), (4, 0)] {
        assert!(solve(&plate, nx, ny, &mut |_, _| true).is_err(), "{nx} x {ny}");
    }
    plate.duration = 0.0;
    assert_eq!(solve(&plate, 2, 2, &mut |_, _| true), Ok(plate.initial));
}

#[test]
fn thermal_case_reports_information_without_structural_compliance() {
    use super::{design_case, En1993Cases};
    use design_case::CaseCatalogue;
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};
    let entry = En1993Cases::entries().into_iter().find(|entry| entry.id == "C93-34").unwrap();
    let empty = En1993Cases::new_document_case(&entry, "thermal");
    assert!(empty.values.numbers.is_empty());
    let mut case = design_case::seed::<En1993Cases>(&entry, "thermal");
    let result = En1993Cases::evaluate(&entry, AnnexChoice::En, &case);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].status, CheckStatus::Info);
    assert!(result[0].explanation.en.contains("no fire resistance"));
    assert!(result[0].explanation.de.contains("kein Feuerwiderstand"));
    case.values.numbers.insert("thermal_width".into(), -1.0);
    assert_eq!(En1993Cases::evaluate(&entry, AnnexChoice::De, &case)[0].status, CheckStatus::UnverifiedBasis);
}

#[test]
fn plate_thermal_field_agrees_with_two_dimensional_fourier_reference() {
    let (_, fixture) = benchmark();
    let reference = &fixture["two_dimensional"];
    let n = |key: &str| reference[key].as_f64().unwrap();
    let plate = Plate { width: n("width"), height: n("height"), density: n("density"), capacity: n("capacity"), conductivity: n("conductivity"), initial: n("initial"), duration: n("duration"), flux: std::array::from_fn(|i| reference["flux"][i].as_f64().unwrap()), x: n("x"), y: n("y") };
    let actual = solve(&plate, 40, 8, &mut |_, _| true).unwrap();
    assert!((actual - n("temperature")).abs() < n("tolerance"), "{actual}");
}
