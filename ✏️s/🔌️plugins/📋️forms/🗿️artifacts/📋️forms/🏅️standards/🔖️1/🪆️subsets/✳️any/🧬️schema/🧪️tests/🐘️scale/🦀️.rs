//! 🐘️ Work-bound laws on large forms and response sets: they count what is read, never how long it takes.

#[path = "🏭️generator/🦀️.rs"]
mod generator;

use crate::answering::{self, AnswerState, Command, Navigation};
use crate::schema::diff::{FormsDiff, FormsResponsesDelta, FormsStepPatch, FormsStepsDelta};
use crate::{forms_results_child, forms_results_child_after, forms_structure_child, forms_structure_child_after, FormsSnapshot};
use generator::{at, count, fixture, large_form, many_responses, response, response_form};
use std::cell::RefCell;

fn snapshot(definition: crate::schema::definition::FormsDefinition) -> FormsSnapshot {
    let mut snapshot = FormsSnapshot::default();
    snapshot.structure = forms_structure_child(&definition.steps);
    snapshot.definition = definition;
    snapshot
}

fn applied(diff: &FormsDiff, base: &FormsSnapshot) -> FormsSnapshot {
    protocol::apply_diff_cold(diff, base).expect("scale diff applies")
}

#[test]
fn the_generators_build_the_shared_large_form_and_response_set() {
    let fixture = fixture();
    let form = large_form(at(&fixture, "form"), count(&fixture, "form.pages"));
    assert_eq!((form.steps.len(), generator::questions(&form)), (count(&fixture, "expect.form.pages"), count(&fixture, "expect.form.questions")));
    assert_eq!(form.steps.last().and_then(|step| step.blocks.last()).map(|question| question.id.as_str()), at(&fixture, "expect.form.lastQuestionId").as_str());
    assert!(form.validate().is_ok());
    let responses = many_responses(at(&fixture, "responses"));
    assert_eq!(responses.len(), count(&fixture, "expect.responses.count"));
    assert_eq!(responses.last().map(|response| response.submitted_at), Some(count(&fixture, "expect.responses.lastSubmittedAt") as u64));
}

#[test]
fn a_page_asks_only_for_its_own_answers_however_long_the_form_is() {
    let fixture = fixture();
    for pages in [10, count(&fixture, "form.pages")] {
        let definition = large_form(at(&fixture, "form"), pages);
        let asked = RefCell::new(Vec::new());
        let values = answering::step_values(&definition, &[&definition.steps[5]], &|key| {
            asked.borrow_mut().push(key.to_string());
            None
        });
        let asked = asked.into_inner();
        assert_eq!(asked.len(), count(&fixture, "form.questionsPerPage"));
        assert!(asked.iter().all(|id| id.starts_with("q-5-")), "{asked:?}");
    }
}

#[test]
fn a_step_change_checks_only_the_page_it_leaves() {
    let fixture = fixture();
    for pages in [10, count(&fixture, "form.pages")] {
        let definition = large_form(at(&fixture, "form"), pages);
        let state = AnswerState { started: true, current_step_index: 5, ..Default::default() };
        let values = answering::step_values(&definition, &[], &|_| None);
        let mut checked = Vec::new();
        let moved = answering::navigate(&definition, &state, &values, Command::Next, None, 0, &mut |index| {
            checked.push(index);
            vec![false]
        });
        assert!(matches!(moved, Navigation::Move(state) if state.current_step_index == 6));
        assert_eq!(checked, vec![5]);
    }
}

#[test]
fn committing_one_response_hashes_only_that_response() {
    let fixture = fixture();
    let spec = at(&fixture, "responses");
    let mut base = snapshot(response_form(spec));
    base.responses = many_responses(spec);
    base.results = forms_results_child_after(&forms_results_child(&[]), &[], &[]).expect("derived identity");
    let added = response(spec, base.responses.len());
    let after = applied(&FormsDiff { responses: Some(FormsResponsesDelta::insertion(base.responses.len(), added.clone())), ..Default::default() }, &base);
    assert_eq!(after.results, forms_results_child(std::slice::from_ref(&added)), "the stored responses were not hashed again");
    base.results = forms_results_child(&base.responses);
    let diff = FormsDiff { responses: Some(FormsResponsesDelta::insertion(base.responses.len(), added)), ..Default::default() };
    let after = applied(&diff, &base);
    assert_eq!(after.results, forms_results_child(&after.responses), "the incremental identity equals the full one");
    let restored = applied(&protocol::ColdDiffAlgebra::inverse(&diff, &base), &after);
    assert_eq!(restored.results, base.results);
}

#[test]
fn editing_one_page_hashes_only_that_page() {
    let fixture = fixture();
    let base = snapshot(large_form(at(&fixture, "form"), count(&fixture, "form.pages")));
    let patch = FormsStepPatch { title: Some("Renamed".into()), ..Default::default() };
    let diff = FormsDiff { steps: Some(FormsStepsDelta::modification("page-50".into(), patch)), ..Default::default() };
    let after = applied(&diff, &base);
    assert_eq!(after.structure, forms_structure_child(&after.definition.steps), "the incremental identity equals the full one");
    let mut sentinel = base.clone();
    sentinel.structure = forms_structure_child_after(&forms_structure_child(&[]), &[], &[], &[]).expect("derived identity");
    let edited = applied(&diff, &sentinel);
    let expected = forms_structure_child_after(&sentinel.structure, &[&sentinel.definition.steps[50]], &[&edited.definition.steps[50]], &edited.definition.steps);
    assert_eq!(Some(edited.structure), expected, "only the renamed page entered the identity");
}

#[test]
fn page_order_is_part_of_the_definition_identity() {
    let fixture = fixture();
    let base = snapshot(large_form(at(&fixture, "form"), 10));
    let diff = FormsDiff { steps: Some(FormsStepsDelta::relocation(base.definition.steps.as_slice(), 9, 0)), ..Default::default() };
    let after = applied(&diff, &base);
    assert_ne!(after.structure, base.structure);
    assert_eq!(after.structure, forms_structure_child(&after.definition.steps));
}
