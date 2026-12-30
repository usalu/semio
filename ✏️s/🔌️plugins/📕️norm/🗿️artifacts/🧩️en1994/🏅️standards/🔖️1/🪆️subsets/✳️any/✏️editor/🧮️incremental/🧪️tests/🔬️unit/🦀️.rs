use crate::En1994Family;
use semio_s_artifact_norm_en1994_inferences::evaluate;
use semio_s_artifact_norm_en1994_model::{En1994Snapshot, SteelSection, Stud};

/// 👯️ Two beams, columns, slabs, stud rows and design cases that differ in their values, so a unit that reads a neighbour's row shows it in its result.
fn distinct_rows() -> En1994Snapshot {
    let mut document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mut beam = document.beams[0].clone();
    beam.id = "beam-B2".into();
    beam.steel = SteelSection::custom_plate();
    (beam.span_m, beam.spacing_m, beam.slab_thickness_m, beam.concrete_f_ck_pa) = (6.5, 2.2, 0.16, 35e6);
    beam.actions.iter_mut().for_each(|action| action.q_area_pa *= 0.7);
    document.beams.push(beam);
    let mut column = document.columns[0].clone();
    column.id = "col-C2".into();
    (column.length_m, column.concrete_f_ck_pa, column.steel_f_y_pa) = (4.7, 40e6, 235e6);
    column.actions.iter_mut().for_each(|action| (action.n_k_n, action.m_k_nm) = (0.6 * action.n_k_n, 1.3 * action.m_k_nm));
    document.columns.push(column);
    let mut slab = document.slabs[0].clone();
    slab.id = "slab-S2".into();
    (slab.span_m, slab.concrete_thickness_m, slab.f_ck_pa) = (2.1, 0.17, 35e6);
    slab.actions.iter_mut().for_each(|action| action.q_area_pa *= 1.2);
    document.slabs.push(slab);
    document.studs.extend(Stud::typical_row("beam-B2", 3.25, 0.2, 30).into_iter().map(|stud| Stud { diameter_m: 0.022, height_m: 0.11, f_u_pa: 420e6, ..stud }));
    document.cases = En1994Snapshot::full_showcase().cases.into_iter().take(2).collect();
    document
}

/// ✂️ The document with every tenth stud: the laws edit every field of every row, and a stud more is the same row again.
fn with_few_studs(mut document: En1994Snapshot) -> En1994Snapshot {
    document.studs = document.studs.into_iter().step_by(10).collect();
    document
}

/// 📚️ The documents of the laws: the example with all its studs, every other one with few.
pub(super) fn documents() -> Vec<En1994Snapshot> {
    let varied = [En1994Snapshot::unpropped_building(), En1994Snapshot::custom_plate_building(), En1994Snapshot::bridge_girder(), En1994Snapshot::fire_demanding(), distinct_rows()];
    std::iter::once(En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De)).chain(varied.into_iter().map(with_few_studs)).collect()
}

semio_s_plugin_norm_compliance::incremental_laws!(source = En1994Family, full = evaluate, live = semio_s_artifact_norm_en1994_inferences::live::report, documents = documents());

/// 🔩️ The beam rows follow their studs in the retained session: studs too strong for the formula, studs taken away and studs moved to the other beam each change the rows of the beams concerned, and the session shows what the full evaluation shows.
#[test]
fn an_edit_of_the_studs_across_a_limit_reaches_the_rows_of_their_beam() {
    use semio_s_plugin_norm_compliance::incremental_evaluation::{evaluate_units, CancelToken, SharedEvaluation};
    type Edit = fn(&mut En1994Snapshot);
    let edits: [(&str, Edit, &[&str]); 3] = [
        ("too strong", |d| d.studs.iter_mut().filter(|s| s.beam_id == "beam-B2").for_each(|s| s.f_u_pa = 600e6), &["beam-B2"]),
        ("taken away", |d| d.studs.retain(|s| s.beam_id != "beam-B1"), &["beam-B1"]),
        ("moved", |d| d.studs.iter_mut().filter(|s| s.beam_id == "beam-B1").take(20).for_each(|s| s.beam_id = "beam-B2".into()), &["beam-B1", "beam-B2"]),
    ];
    let base = distinct_rows();
    for (name, edit, beams) in edits {
        let shared = SharedEvaluation::<En1994Family>::new(base.clone());
        let before = shared.report_for(&base, &CancelToken::never());
        let mut edited = base.clone();
        edit(&mut edited);
        let after = shared.report_for(&edited, &CancelToken::never());
        assert_eq!(*after, evaluate_units::<En1994Family>(&edited), "{name}");
        for beam in ["beam-B1", "beam-B2"] {
            let changed = after.checks.iter().any(|check| check.id.ends_with(beam) && !before.checks.contains(check));
            assert_eq!(changed, beams.contains(&beam), "{name}: {beam}");
        }
    }
}
