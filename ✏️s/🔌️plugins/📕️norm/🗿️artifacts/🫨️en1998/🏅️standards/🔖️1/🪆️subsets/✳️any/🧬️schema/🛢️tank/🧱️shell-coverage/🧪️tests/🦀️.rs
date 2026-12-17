#[path = "../../../📐️formulas/🛢️tank-shell/🦀️.rs"]
mod tank_shell;
#[path = "../🦀️.rs"]
pub mod coverage;
pub use coverage as tank_shell_coverage;
extern crate self as semio_s_artifact_norm_en1998_model;
pub struct En1998Tank { pub id: String, pub height_m: f64, pub radius_m: f64 }
pub struct En1998TankShellAssessment { pub id: String, pub tank_id: String, pub scope: String, pub height_m: f64, pub roster_source: String, pub sections: Vec<En1998TankShellSection> }
pub struct En1998TankShellSection { pub id: String, pub bottom_m: f64, pub top_m: f64, pub source: String, pub radius_m: f64, pub thickness_m: f64, pub modulus_pa: f64, pub yield_pa: f64, pub min_pressure_pa: f64, pub max_pressure_pa: f64, pub quality: String, pub elastic_demand_pa: f64, pub plastic_demand_pa: f64, pub elastic_coverage_source: String }
#[path = "../../../📐️formulas/🛢️tank-shell-model/🦀️.rs"]
mod model;

fn main() {
    let tank = En1998Tank { id: "T-1".into(), height_m: 10.0, radius_m: 10.0 };
    let mut row = En1998TankShellAssessment { id: "A".into(), tank_id: "T-1".into(), scope: "cylindrical-steel".into(), height_m: 10.0, roster_source: "source".into(), sections: vec![En1998TankShellSection { id: "base".into(), bottom_m: 0.0, top_m: 10.0, source: "analysis".into(), radius_m: 10.0, thickness_m: 0.01, modulus_pa: 210e9, yield_pa: 235e6, min_pressure_pa: 0.0, max_pressure_pa: 50000.0, quality: "normal".into(), elastic_demand_pa: 0.0, plastic_demand_pa: 0.0, elastic_coverage_source: "analysis".into() }] };
    assert_eq!(model::assess(&tank, &row).elastic, coverage::Verdict::Pass);
    row.scope = "unconfirmed".into();
    let unconfirmed = model::assess(&tank, &row);
    assert_eq!(unconfirmed.elastic, coverage::Verdict::Unverified);
    assert_eq!(unconfirmed.sections[0].elastic, coverage::Verdict::Unverified);
    row.scope = "future-scope".into();
    assert_eq!(model::assess(&tank, &row).elastic, coverage::Verdict::Unverified);
    row.scope = "cylindrical-steel".into();
    row.sections[0].quality = "future-quality".into();
    assert_eq!(model::assess(&tank, &row).elastic, coverage::Verdict::Unverified);
    row.sections[0].quality = "normal".into();
    row.tank_id = "other".into();
    assert_eq!(model::assess(&tank, &row).elastic, coverage::Verdict::Unverified);
    row.tank_id = "T-1".into(); row.sections[0].radius_m = 11.0;
    assert_eq!(model::assess(&tank, &row).plastic, coverage::Verdict::Unverified);
    let input = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    for line in input.lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let mut sections = Vec::new();
        if fields[3] != "-" {
            for row in fields[3].split(';') {
                let c: Vec<_> = row.split(':').collect();
                let demand = |v| if v == "fail" { 1e12 } else if v == "unverified" { -1.0 } else { 0.0 };
                sections.push(coverage::Section { id:c[0], bottom_m:c[1].parse().unwrap(), top_m:c[2].parse().unwrap(), source:"analysis", radius_m:10.0, thickness_m:0.01, modulus_pa:210e9, yield_pa:235e6, min_pressure_pa:0.0, max_pressure_pa:50000.0, quality:"normal", elastic_demand_pa:demand(c[3]), plastic_demand_pa:demand(c[4]), elastic_coverage_source:if c[5] == "yes" { "analysis" } else { "" } });
            }
        }
        let result=coverage::assess(&coverage::Roster { tank_id:"T-1", height_m:fields[1].parse().unwrap(), roster_source:if fields[2] == "yes" { "roster" } else { "" }, sections:&sections });
        let name=|value| match value { coverage::Verdict::Pass=>"pass", coverage::Verdict::Fail=>"fail", coverage::Verdict::Unverified=>"unverified" };
        assert_eq!((name(result.elastic),name(result.plastic)),(fields[4],fields[5]),"{}",fields[0]);
        if fields[0] == "upper-fail" { assert_eq!(result.governing_assessed_elastic, Some("upper")); }
        if fields[0] == "plastic-fail-with-gap" { assert_eq!(result.governing_assessed_plastic, Some("base")); }
        println!("{}\t{}\t{}",fields[0],name(result.elastic),name(result.plastic));
    }
}
