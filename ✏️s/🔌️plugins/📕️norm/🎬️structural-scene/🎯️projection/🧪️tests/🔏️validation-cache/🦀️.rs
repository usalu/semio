use crate::mock_projection::{ctx, doc, eval, MockDoc, MockProjection};
use semio_s_plugin_norm_structural_scene::{self as scene, *};
use scene::{norm, projection::*};
use std::cell::Cell;
use std::rc::Rc;

struct Probe(Rc<Cell<u8>>);

impl StructuralProjection for Probe {
    type Document<'a> = MockDoc;
    fn schema() -> &'static str { MockProjection::schema() }
    fn entity_kinds() -> &'static [EntityKindSpec] { MockProjection::entity_kinds() }
    fn entities(&self, d: &MockDoc) -> Vec<EntityRef> { MockProjection::default().entities(d) }
    fn fingerprints(&self, d: &MockDoc, refs: &[EntityRef]) -> Vec<String> { MockProjection::default().fingerprints(d, refs) }
    fn entity_dependencies(&self, d: &MockDoc, entity: &EntityRef) -> Vec<String> { MockProjection::default().entity_dependencies(d, entity) }
    fn project_entity(&self, d: &MockDoc, entity: &EntityRef, ev: &EntityEvaluation, rows: &norm::CheckReport, ctx: &ProjectionContext, out: &mut SceneBuilder) {
        let mut builder = SceneBuilder::new();
        builder.owned_by(Some(entity.clone()));
        MockProjection::default().project_entity(d, entity, ev, rows, ctx, &mut builder);
        let mut fragment = builder.into_fragment();
        if self.0.get() == 1 && entity.id == "m0" { fragment.entities[0].content_hash.clear(); }
        if self.0.get() == 9 && entity.id == "m0" { break_axis(&mut fragment.entities[0]); }
        out.absorb(fragment);
    }
    fn project_global(&self, d: &MockDoc, ev: &Evaluation, ctx: &ProjectionContext, out: &mut SceneBuilder) {
        let mut builder = SceneBuilder::new();
        MockProjection::default().project_global(d, ev, ctx, &mut builder);
        let mut fragment = builder.into_fragment();
        if self.0.get() == 2 { fragment.entities[0].content_hash.clear(); }
        out.absorb(fragment);
    }
    fn finish(&self, _: &MockDoc, _: &Evaluation, _: &ProjectionContext, scene: &mut StructuralScene) { alter(scene, self.0.get()); }
    fn diagrams(&self, _: &MockDoc, _: &Evaluation, _: &Focus, _: &ProjectionContext) -> Vec<Diagram2d> { Vec::new() }
    fn handles(&self, _: &MockDoc, _: &[EntityRef], _: &ProjectionContext) -> Vec<Handle> { Vec::new() }
}

fn break_axis(entity: &mut SceneEntity) {
    let Geometry::Member(member) = &mut entity.geometry else { panic!("member") };
    let Path3::Polyline(line) = &mut member.axis else { panic!("polyline") };
    line.points.clear();
    entity.content_hash = entity.compute_hash();
}

fn alter(scene: &mut StructuralScene, mode: u8) {
    match mode {
        3 => scene.entities[1].appearance.opacity = 0.5,
        4 => break_axis(&mut scene.entities[1]),
        5 => scene.entities.push(scene.entities[1].clone()),
        6 => scene.layers.clear(),
        7 => scene.owners[0].id = "missing".into(),
        8 => scene.entities.swap(0, 1),
        _ => {}
    }
}

#[test]
fn invalid_fragments_are_rejected_on_every_equal_key_retry_and_can_recover() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for (mode, case) in [1, 2].into_iter().zip(fixture["retryCases"].as_array().unwrap()) {
        let flag = Rc::new(Cell::new(mode));
        let mut projector = SceneProjector::new(Probe(flag.clone()));
        let first = projector.project(&doc(1), &eval(&[]), &ctx(1)).expect_err("invalid seal");
        let second = projector.project(&doc(1), &eval(&[]), &ctx(1)).expect_err("same key must remain invalid");
        assert_eq!(first, second, "{}", case["fragment"]);
        assert!(first.iter().any(|v| v.rule == "matches-content"));
        assert!(projector.previous().is_none());
        flag.set(0);
        assert!(projector.project(&doc(1), &eval(&[]), &ctx(1)).is_ok());
    }
}

#[test]
fn post_finish_changes_match_full_validation_and_failed_runs_keep_the_base() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for (mode, case) in [3, 4, 5, 6, 7].into_iter().zip(fixture["finishCases"].as_array().unwrap().iter().chain(fixture["globalCases"].as_array().unwrap())) {
        let flag = Rc::new(Cell::new(0));
        let mut projector = SceneProjector::new(Probe(flag.clone()));
        let original = projector.project(&doc(1), &eval(&[]), &ctx(1)).unwrap();
        let mut expected = original.clone();
        alter(&mut expected, mode);
        let full = expected.validate().expect_err("independent full validation");
        flag.set(mode);
        let actual = projector.project_delta(&doc(1), &ChangedSet::none(), &eval(&[]), &ctx(1)).expect_err("invalid finished scene");
        assert_eq!(actual, full, "{}", case["change"]);
        assert!(actual.iter().any(|v| v.rule == case["rule"].as_str().unwrap()));
        assert_eq!(projector.previous(), Some(&original));
        let without_base = SceneProjector::new(Probe(flag.clone())).project_untracked(&doc(1), &eval(&[]), &ctx(1)).expect_err("a first paint checks finish changes too");
        assert_eq!(without_base, full, "{}", case["change"]);
    }
}

#[test]
fn entities_breaking_a_content_law_are_reported_on_every_equal_key_retry() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in fixture["contentCases"].as_array().unwrap() {
        let flag = Rc::new(Cell::new(9));
        let mut projector = SceneProjector::new(Probe(flag.clone()));
        let first = projector.project_untracked(&doc(1), &eval(&[]), &ctx(1)).expect_err("invalid content");
        let second = projector.project_untracked(&doc(1), &eval(&[]), &ctx(1)).expect_err("a cached fragment stays unvouched");
        assert_eq!(first, second, "{}", case["change"]);
        assert!(first.iter().any(|v| v.rule == case["rule"].as_str().unwrap()));
    }
}

#[test]
fn reordering_unchanged_entities_preserves_a_valid_scene() {
    let flag = Rc::new(Cell::new(0));
    let mut projector = SceneProjector::new(Probe(flag.clone()));
    let original = projector.project(&doc(1), &eval(&[]), &ctx(1)).unwrap();
    flag.set(8);
    let (scene, _) = projector.project_delta(&doc(1), &ChangedSet::none(), &eval(&[]), &ctx(1)).unwrap();
    assert!(scene.validate().is_ok());
    assert_eq!(scene.entities[0], original.entities[1]);
    assert_eq!(scene.entities[1], original.entities[0]);
}
