//! 🏠️ The clauses the zone checks cite.

use super::*;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

/// 📜️ Clauses and tables `NA.` stand only in the national annex, so only the German edition can be cited for them.
#[test]
fn a_clause_of_the_national_annex_cites_the_german_edition() {
    for example in [Din16798Snapshot::compliant_office(), Din16798Snapshot::noncompliant_office(), Din16798Snapshot::residential_method3()] {
        for annex in [AnnexChoice::De, AnnexChoice::En] {
            let mut document = example.clone();
            document.annex = annex;
            let report = check_full_environment(&document);
            let national: Vec<_> = report.checks.iter().filter(|row| row.clause.part.contains("NA.") && row.id.starts_with("din16798-1.")).collect();
            assert_eq!(national.is_empty(), annex == AnnexChoice::En, "{annex:?}");
            for row in national {
                assert_eq!(row.clause.family, "DIN EN 16798-1:2022-03", "{}", row.id);
            }
        }
    }
}

/// 💨 A flow never shows the unit of an air change rate: the title names m³/h or kg/h in both languages, and rows and remedies carry the plain number.
#[test]
fn a_flow_names_its_unit_in_the_title_and_is_no_air_change_rate() {
    let mut humidified = Din16798Snapshot::compliant_office();
    humidified.vent_systems[0].humidification_required_kg_h = 8.0;
    humidified.zones[0].floor_area_m2 = 250.0;
    humidified.zones[0].unoccupied_ventilation = Din16798Snapshot::residential_method3().zones.remove(0).unoccupied_ventilation;
    let mut seen = std::collections::BTreeSet::new();
    for document in [Din16798Snapshot::compliant_office(), Din16798Snapshot::noncompliant_office(), Din16798Snapshot::residential_method3(), humidified] {
        for row in check_full_environment(&document).checks {
            let mut quantities = vec![row.computed.kind, row.limit.kind];
            quantities.extend(row.remedies.iter().flat_map(|remedy| [remedy.current.kind, remedy.required.kind]));
            assert!(quantities.iter().all(|kind| !matches!(kind, QuantityKind::VentilationRate | QuantityKind::Mass | QuantityKind::Power)), "{}: {quantities:?}", row.id);
            for (family, unit) in [("din16798-1.vent.zone", "m³/h"), ("din16798-3.capacity.", "m³/h"), ("din16798-5-1.fan-flow.", "m³/h"), ("din16798-7.cellar", "m³/h"), ("din16798-3.humid.", "kg/h")] {
                if row.id.starts_with(family) && row.id != "din16798-7.cellar-area" {
                    assert!(row.title.en.contains(unit) && row.title.de.contains(unit), "{}: {:?}", row.id, row.title);
                    seen.insert(family);
                }
            }
        }
    }
    assert_eq!(seen.len(), 5, "{seen:?}");
}
