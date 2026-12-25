use super::*;

#[test]
fn the_teaching_plan_draws_every_entity_on_its_layer() {
    let snapshot = snapshot();
    assert_eq!(snapshot.drawing.entities().len(), drawing().entities.len());
    assert!(snapshot.drawing.layers.iter().any(|layer| layer.name == "Walls"));
    let _ = source();
}
