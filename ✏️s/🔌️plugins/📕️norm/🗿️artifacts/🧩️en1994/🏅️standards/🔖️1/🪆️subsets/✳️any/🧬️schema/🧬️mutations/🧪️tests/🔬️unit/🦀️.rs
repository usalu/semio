use crate::*;
use protocol::{ColdMutation, Mutation, SemanticMutation};

/// ↩️ Undoes as the store does: the steps of the inverse from last to first.
fn round_trip(base: &En1994Snapshot, operation: &En1994Mutation) -> En1994Snapshot {
    let (forward, _messages) = protocol::apply_mutation(base, operation).expect("valid mutation");
    let mut restored = forward.clone();
    let back = operation.inverse(base).expect("valid retained mutation inverse fixture");
    assert!(back.len() <= protocol::Mutation::inverse_rows(operation), "the leaf schema declares {} inverse row(s) and the inverse yields {}: a publication would be refused", protocol::Mutation::inverse_rows(operation), back.len());
    for back in back.into_iter().rev() {
        let (next, _messages) = protocol::apply_mutation(&restored, &back).expect("valid inverse mutation");
        restored = next;
    }
    assert_eq!(&restored, base, "inverse(base) must restore the pre-mutation document");
    forward
}

#[test]
fn every_kind_round_trips_through_inverse() {
    let base = demo_mutation_base();
    for op in demo_mutation_cases() {
        let _ = round_trip(&base, &op);
    }
}


#[test]
fn removing_a_beam_removes_its_stud_rows_in_the_same_batch_and_the_inverse_restores_them() {
    let base = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let beam = base.beams[0].id.clone();
    assert!(base.studs.iter().any(|stud| stud.beam_id == beam));
    let forward = round_trip(&base, &En1994Mutation::RemoveBeam(remove_beam::RemoveBeam { id: beam.clone() }));
    assert!(forward.beams.iter().all(|row| row.id != beam));
    assert!(forward.studs.iter().all(|stud| stud.beam_id != beam));
    assert_eq!(forward.studs.len(), base.studs.iter().filter(|stud| stud.beam_id != beam).count());
}

/// 🔩️ A custom section keeps its own geometry when a change of its designation is undone: every value differs from both catalogue sections.
#[test]
fn undoing_a_designation_restores_a_custom_section() {
    let mut base = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let steel = &mut base.beams[0].steel;
    assert_eq!(steel.designation, "HEB300");
    for value in [&mut steel.height_m, &mut steel.width_m, &mut steel.tw_m, &mut steel.tf_m, &mut steel.a_m2, &mut steel.w_pl_y_m3, &mut steel.i_y_m4, &mut steel.a_v_m2, &mut steel.r_m] {
        *value *= 1.01;
    }
    let id = base.beams[0].id.clone();
    let forward = round_trip(&base, &En1994Mutation::ChangeBeamSteelDesignation(change_beam_steel_designation::ChangeBeamSteelDesignation { id, new_designation: "HEB320".into() }));
    assert_eq!(forward.beams[0].steel.height_m, 0.32);
}

/// 🔩️ A profile picked after a change of one dimension carries every dimension, so the merged diff of both edits holds no value of the old section.
#[test]
fn a_picked_profile_replaces_an_earlier_change_of_one_dimension() {
    use protocol::ColdMutationDiff as _;
    let base = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let id = base.beams[0].id.clone();
    let height = En1994Mutation::ChangeBeamSteelHeightM(change_beam_steel_height_m::ChangeBeamSteelHeightM { id: id.clone(), new_height_m: 0.9 });
    let profile = En1994Mutation::ChangeBeamSteelDesignation(change_beam_steel_designation::ChangeBeamSteelDesignation { id, new_designation: "HEB320".into() });
    let merged = |first: &En1994Mutation, second: &En1994Mutation| {
        let mut sum = ColdMutation::diff(first, &base).into_parts().0;
        let middle = protocol::apply_diff_cold(&sum, &base).expect("first edit applies");
        let later = ColdMutation::diff(second, &middle).into_parts().0;
        let sequential = protocol::apply_diff_cold(&later, &middle).expect("second edit applies");
        sum.absorb(later);
        let merged = protocol::apply_diff_cold(&sum, &base).expect("merged edits apply");
        assert_eq!(merged, sequential);
        merged.beams[0].steel.clone()
    };
    assert_eq!(merged(&height, &profile), semio_s_artifact_norm_en1994_model::SteelSection::from_catalogue("HEB320").expect("catalogue profile"));
    let kept = merged(&profile, &height);
    assert_eq!((kept.designation.as_str(), kept.height_m), ("HEB320", 0.9));
}

/// 🏷️ Completing a written section name gives the document of the edit itself, and leaves every other change of the section alone.
#[test]
fn a_written_section_name_is_completed_as_the_edit_does() {
    let mut base = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    base.beams[0].steel.tf_m = 0.010;
    for name in ["HEB400", "PLATE-1"] {
        let edited = round_trip(&base, &En1994Mutation::ChangeBeamSteelDesignation(change_beam_steel_designation::ChangeBeamSteelDesignation { id: base.beams[0].id.clone(), new_designation: name.into() }));
        let mut written = base.clone();
        written.beams[0].steel.designation = name.into();
        complete_sections(&base, &mut written);
        assert_eq!(written, edited);
    }
    let mut other = base.clone();
    (other.beams[0].steel.designation, other.beams[0].steel.tw_m) = ("HEB400".into(), 0.02);
    let before = other.clone();
    complete_sections(&base, &mut other);
    assert_eq!(other, before);
}

/// 🔀️ Studs that stand between the studs of another beam return to their own positions.
#[test]
fn undoing_the_removal_of_a_beam_restores_studs_between_those_of_another() {
    let mut base = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let beam = base.beams[0].id.clone();
    let mut other = base.beams[0].clone();
    other.id = "beam-other".into();
    base.beams.push(other);
    base.studs.retain(|stud| stud.beam_id == beam);
    base.studs.truncate(5);
    assert_eq!(base.studs.len(), 5);
    for at in [1, 3] {
        base.studs[at].beam_id = "beam-other".into();
    }
    let forward = round_trip(&base, &En1994Mutation::RemoveBeam(remove_beam::RemoveBeam { id: beam }));
    assert_eq!((forward.beams.len(), forward.studs.len()), (base.beams.len() - 1, 2));
}

#[test]
fn nested_action_kinds_insert_at_a_position_and_remove_by_id() {
    let base = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    for (parent, count, first) in [(base.beams[0].id.clone(), base.beams[0].actions.len(), base.beams[0].actions[0].id.clone()), (base.columns[0].id.clone(), base.columns[0].actions.len(), base.columns[0].actions[0].id.clone()), (base.slabs[0].id.clone(), base.slabs[0].actions.len(), base.slabs[0].actions[0].id.clone())] {
        let (insert, remove): (En1994Mutation, En1994Mutation) = if parent == base.beams[0].id {
            let mut action = base.beams[0].actions[0].clone();
            action.id = "A-new".into();
            (En1994Mutation::InsertBeamAction(insert_beam_action::InsertBeamAction { beam_id: parent.clone(), index: 1, action }), En1994Mutation::RemoveBeamAction(remove_beam_action::RemoveBeamAction { beam_id: parent.clone(), id: first.clone() }))
        } else if parent == base.columns[0].id {
            let mut action = base.columns[0].actions[0].clone();
            action.id = "A-new".into();
            (En1994Mutation::InsertColumnAction(insert_column_action::InsertColumnAction { column_id: parent.clone(), index: 1, action }), En1994Mutation::RemoveColumnAction(remove_column_action::RemoveColumnAction { column_id: parent.clone(), id: first.clone() }))
        } else {
            let mut action = base.slabs[0].actions[0].clone();
            action.id = "A-new".into();
            (En1994Mutation::InsertSlabAction(insert_slab_action::InsertSlabAction { slab_id: parent.clone(), index: 1, action }), En1994Mutation::RemoveSlabAction(remove_slab_action::RemoveSlabAction { slab_id: parent.clone(), id: first.clone() }))
        };
        let inserted = round_trip(&base, &insert);
        let removed = round_trip(&base, &remove);
        let ids = |snapshot: &En1994Snapshot| -> Vec<String> {
            if parent == base.beams[0].id {
                snapshot.beams[0].actions.iter().map(|action| action.id.clone()).collect()
            } else if parent == base.columns[0].id {
                snapshot.columns[0].actions.iter().map(|action| action.id.clone()).collect()
            } else {
                snapshot.slabs[0].actions.iter().map(|action| action.id.clone()).collect()
            }
        };
        assert_eq!(ids(&inserted).len(), count + 1);
        assert_eq!(ids(&inserted)[1], "A-new");
        assert_eq!(ids(&removed).len(), count - 1);
        assert!(!ids(&removed).contains(&first));
    }
}

#[test]
fn nested_action_kinds_refuse_unknown_parents_duplicates_and_unknown_ids() {
    let base = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let beam = base.beams[0].id.clone();
    let first = base.beams[0].actions[0].clone();
    let refused = |operation: En1994Mutation| !ColdMutation::diff(&operation, &base).messages().is_empty();
    assert!(refused(En1994Mutation::RemoveBeamAction(remove_beam_action::RemoveBeamAction { beam_id: "no-beam".into(), id: first.id.clone() })));
    assert!(refused(En1994Mutation::RemoveBeamAction(remove_beam_action::RemoveBeamAction { beam_id: beam.clone(), id: "no-action".into() })));
    assert!(refused(En1994Mutation::InsertBeamAction(insert_beam_action::InsertBeamAction { beam_id: beam.clone(), index: 0, action: first.clone() })));
    assert!(refused(En1994Mutation::InsertBeamAction(insert_beam_action::InsertBeamAction { beam_id: beam, index: base.beams[0].actions.len() + 1, action: semio_s_artifact_norm_en1994_model::CharacteristicAction { id: "A-late".into(), ..first } })));
}

#[test]
fn nested_action_edits_resolve_to_the_id_addressed_kinds() {
    use semio_s_plugin_norm_app_surface::NormEdit;
    let base = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let beam = base.beams[0].id.clone();
    let first = base.beams[0].actions[0].clone();
    let removal = resolve_edit(&base, &NormEdit::RemoveItem { path: format!("beams[id={beam}].actions"), index: 0 }).expect("removal resolves");
    assert_eq!(removal, vec![En1994Mutation::RemoveBeamAction(remove_beam_action::RemoveBeamAction { beam_id: beam.clone(), id: first.id.clone() })]);
    let mut added = first;
    added.id = "A-new".into();
    let insertion = resolve_edit(&base, &NormEdit::InsertItem { path: format!("beams[id={beam}].actions"), index: 1, value: Some(semio_framework_value::ToValue::to_value(&added)) }).expect("insertion resolves");
    assert_eq!(insertion, vec![En1994Mutation::InsertBeamAction(insert_beam_action::InsertBeamAction { beam_id: beam, index: 1, action: added })]);
}

#[test]
fn every_demo_case_resolves_its_ids_and_is_accepted() {
    let failures = semio_os_store_test_support::mutation_demo_case_failures(&demo_mutation_base(), demo_mutation_cases());
    assert!(failures.is_empty(), "{} demo case breach(es): {failures:#?}", failures.len());
}
