//! 🛢️ Shell coverage of one steel tank: the shared roster cases and the binding of an assessment to its tank.

use semio_s_artifact_norm_en1998_model::{En1998Tank, En1998TankShellAssessment, En1998TankShellSection, ImposedCategory};
use semio_s_artifact_norm_en1998_schema_formulas::tank_shell_coverage::{self as coverage, Verdict};
use semio_s_artifact_norm_en1998_schema_formulas::tank_shell_model as model;

fn tank() -> En1998Tank {
    En1998Tank { id: "T-1".into(), height_m: 10.0, radius_m: 10.0, permanent_gk_n: 0.0, content_qk_n: 0.0, content_category: ImposedCategory::E, filling_ratio: 1.0, v_rd_n: 0.0, shell_strength_mpa: 235.0, shell_thickness_m: 0.01 }
}

fn documented() -> En1998TankShellAssessment {
    En1998TankShellAssessment {
        id: "A".into(),
        tank_id: "T-1".into(),
        scope: "cylindrical-steel".into(),
        height_m: 10.0,
        roster_source: "source".into(),
        sections: vec![En1998TankShellSection {
            id: "base".into(),
            bottom_m: 0.0,
            top_m: 10.0,
            source: "analysis".into(),
            radius_m: 10.0,
            thickness_m: 0.01,
            modulus_pa: 210e9,
            yield_pa: 235e6,
            min_pressure_pa: 0.0,
            max_pressure_pa: 50_000.0,
            quality: "normal".into(),
            elastic_demand_pa: 1.0e6,
            plastic_demand_pa: 1.0e6,
            elastic_coverage_source: "analysis".into(),
        }],
    }
}

fn verdict(name: &str) -> Verdict {
    match name {
        "pass" => Verdict::Pass,
        "fail" => Verdict::Fail,
        "unverified" => Verdict::Unverified,
        other => panic!("unknown verdict {other}"),
    }
}

fn demand(name: &str) -> f64 {
    match verdict(name) {
        Verdict::Pass => 1.0e6,
        Verdict::Fail => 1e12,
        Verdict::Unverified => 0.0,
    }
}

#[test]
fn a_documented_assessment_of_its_own_tank_passes() {
    let result = model::assess(&tank(), &documented());
    assert_eq!((result.elastic, result.plastic), (Verdict::Pass, Verdict::Pass));
}

#[test]
fn an_unknown_scope_quality_or_tank_leaves_the_shell_unverified() {
    let edits: [(&str, fn(&mut En1998TankShellAssessment)); 5] = [
        ("unconfirmed scope", |row| row.scope = "unconfirmed".into()),
        ("unknown scope", |row| row.scope = "future-scope".into()),
        ("unknown quality", |row| row.sections[0].quality = "future-quality".into()),
        ("other tank", |row| row.tank_id = "other".into()),
        ("other radius", |row| row.sections[0].radius_m = 11.0),
    ];
    for (name, edit) in edits {
        let mut row = documented();
        edit(&mut row);
        let result = model::assess(&tank(), &row);
        assert_eq!(result.elastic, Verdict::Unverified, "{name}");
        assert_eq!(result.sections[0].elastic, Verdict::Unverified, "{name}");
    }
}

#[test]
fn shared_roster_cases_decide_both_modes_independently() {
    let mut cases = 0;
    for line in include_str!("🔣️.tsv").lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let sections: Vec<_> = fields[3]
            .split(';')
            .filter(|row| *row != "-")
            .map(|row| {
                let cells: Vec<_> = row.split(':').collect();
                coverage::Section {
                    id: cells[0],
                    bottom_m: cells[1].parse().unwrap(),
                    top_m: cells[2].parse().unwrap(),
                    source: "analysis",
                    radius_m: 10.0,
                    thickness_m: 0.01,
                    modulus_pa: 210e9,
                    yield_pa: 235e6,
                    min_pressure_pa: 0.0,
                    max_pressure_pa: 50_000.0,
                    quality: "normal",
                    elastic_demand_pa: demand(cells[3]),
                    plastic_demand_pa: demand(cells[4]),
                    elastic_coverage_source: if cells[5] == "yes" { "analysis" } else { "" },
                }
            })
            .collect();
        let result = coverage::assess(&coverage::Roster { tank_id: "T-1", height_m: fields[1].parse().unwrap(), roster_source: if fields[2] == "yes" { "roster" } else { "" }, sections: &sections });
        assert_eq!((result.elastic, result.plastic), (verdict(fields[4]), verdict(fields[5])), "{}", fields[0]);
        match fields[0] {
            "upper-fail" => assert_eq!(result.governing_assessed_elastic, Some("upper")),
            "plastic-fail-with-gap" => assert_eq!(result.governing_assessed_plastic, Some("base")),
            _ => {}
        }
        cases += 1;
    }
    assert_eq!(cases, 11);
}

/// 📏️ The smallest sufficient wall thickness of the shared vectors, which `🐍️thickness-oracle.py` finds by root finding.
#[test]
fn the_least_thickness_matches_the_root_finding_vectors_and_carries_the_demand() {
    use semio_s_artifact_norm_en1998_schema_formulas::tank_shell::Shell;
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("📏️thickness.json")).unwrap();
    assert_eq!(cases.len(), 8);
    for case in &cases {
        let number = |key: &str| case[key].as_f64().unwrap();
        let holds = |shell: &Shell| {
            let limit = if case["mode"] == "plastic" { shell.plastic_limit(number("pressurePa")) } else { shell.elastic_limit(number("pressurePa"), case["quality"].as_str().unwrap()) };
            limit.is_some_and(|limit| number("demandPa") <= limit)
        };
        let least = Shell::least_thickness(number("radiusM"), number("thicknessM"), number("modulusPa"), number("yieldPa"), holds);
        match (least, case["leastThicknessM"].as_f64()) {
            (Some(found), Some(expected)) => {
                assert!((found - expected).abs() <= 1e-9 * expected, "{case}: {found}");
                assert!(holds(&Shell::new(number("radiusM"), found, number("modulusPa"), number("yieldPa")).unwrap()), "{case}");
            }
            (None, None) => {}
            (found, _) => panic!("{case}: {found:?}"),
        }
    }
    assert_eq!(Shell::least_thickness(10.0, 0.0, 210e9, 235e6, |_| false), None);
}
