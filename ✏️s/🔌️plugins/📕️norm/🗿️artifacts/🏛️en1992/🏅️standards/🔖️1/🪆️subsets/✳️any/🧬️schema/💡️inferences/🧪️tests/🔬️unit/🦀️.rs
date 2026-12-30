use crate::*;
use protocol::Inference;

#[semio_framework_async_macros::async_test]
async fn inference_determinism_law() {
    let snapshot = En1992Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    assert_eq!(En1992Inference::infer(&snapshot).expect("valid materialized inference fixture"), En1992Inference::infer(&snapshot).expect("valid materialized inference fixture"));
}

#[semio_framework_async_macros::async_test]
async fn inference_default_law() {
    assert_eq!(En1992Inference::infer(&En1992Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De)).expect("valid materialized inference fixture"), En1992Inference::default());
}

/// 📖️ Every unit declares the document values it reads: whenever an edit of the title, a project value or a choice changes the rows of a unit, its read hash changes too, so the editor evaluates it again. Refused values are among the edits, because their rows exist only then.
#[test]
fn every_unit_declares_the_document_values_it_reads() {
    use semio_s_artifact_norm_en1992_model::{CementClass, MemberKind};
    use semio_s_plugin_norm_compliance::{incremental_evaluation::{read_hash_of, UnitSource}, AnnexChoice, ReliabilityClass};
    let edits: [(&str, fn(&mut En1992Snapshot)); 11] = [
        ("annex", |d| d.annex = AnnexChoice::En),
        ("title", |d| d.title = "Another building".into()),
        ("designWorkingLifeYears", |d| d.design_working_life_years = 0.0),
        ("designWorkingLifeYears", |d| d.design_working_life_years = 100.0),
        ("deltaCDev", |d| d.delta_c_dev = -1.0),
        ("deltaCDev", |d| d.delta_c_dev = 0.0),
        ("deltaCDev", |d| d.delta_c_dev = 1.0e6),
        ("cementType", |d| d.cement_type = CementClass::S),
        ("cementType", |d| d.cement_type = CementClass::R),
        ("reliabilityClass", |d| d.reliability_class = ReliabilityClass::RC1),
        ("reliabilityClass", |d| d.reliability_class = ReliabilityClass::RC3),
    ];
    let mut document = En1992Snapshot::compliant_office_frame();
    document.members.retain(|member| matches!(member.kind, MemberKind::Beam | MemberKind::Column));
    document.members.dedup_by_key(|member| member.kind);
    document.members.iter_mut().for_each(|member| member.fire = None);
    let mut refused = document.clone();
    (refused.design_working_life_years, refused.delta_c_dev) = (0.0, -1.0);
    let (mut stale, mut moved) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    for start in [document, refused] {
        for unit in En1992Units::units(&start) {
            let (rows, hash) = (unit.execute(&start), read_hash_of(&start, &unit.reads));
            for (field, edit) in &edits {
                let mut changed = start.clone();
                edit(&mut changed);
                if unit.execute(&changed) != rows {
                    moved.insert((format!("{:?}", unit.id), *field));
                    if read_hash_of(&changed, &unit.reads) == hash {
                        stale.insert(format!("{:?} reads {field}", unit.id));
                    }
                }
            }
        }
    }
    assert!(stale.is_empty(), "{stale:#?}");
    for field in ["annex", "title", "designWorkingLifeYears", "deltaCDev", "cementType", "reliabilityClass"] {
        assert!(moved.iter().any(|(_, seen)| *seen == field), "no unit shows an edit of {field}: {moved:?}");
    }
}
