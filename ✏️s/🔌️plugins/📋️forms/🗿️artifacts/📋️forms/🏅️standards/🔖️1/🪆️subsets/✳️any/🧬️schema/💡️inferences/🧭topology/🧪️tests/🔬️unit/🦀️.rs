use crate::{FormExpr, FormStep};
use crate::standards::v1::subsets::any::schema::inferences::topology::*;
use crate::FormQuestion;

fn block(id: &str, condition: Option<FormExpr>) -> FormQuestion {
    FormQuestion {
        id: id.into(),
        label: id.into(),
        kind: "text".into(),
        description: None,
        required: None,
        placeholder: None,
        default: None,
        min: None,
        max: None,
        step: None,
        unit: None,
        text: None,
        options: None,
        fields: None,
        schema: None,
        src: None,
        accept: None,
        example_id: None,
        params: None,
        condition,
        rules: None,
        appearance: None,
        allow_other: None,
        rows: None,
        alt: None,
        expression: None,
        score: None,
    }
}

fn step(id: &str, blocks: Vec<FormQuestion>) -> FormStep {
    FormStep { id: id.into(), title: id.into(), description: None, blocks, condition: None }
}

//#region 🧪️TopologyLaws
#[semio_framework_async_macros::async_test]
async fn a_direct_cycle_between_two_blocks_is_reported() {
    let a = block("a", Some(FormExpr::Var { name: "b".into() }));
    let b = block("b", Some(FormExpr::Var { name: "a".into() }));
    let topology = compute_forms_topology(&[step("s1", vec![a, b])]);
    assert!(!topology.cycle_free, "a reads b and b reads a — this is a genuine cycle");
}

#[semio_framework_async_macros::async_test]
async fn sequential_steps_without_conditions_stay_cycle_free_with_increasing_depth() {
    let topology = compute_forms_topology(&[step("s1", vec![block("q1", None)]), step("s2", vec![block("q2", None)])]);
    assert!(topology.cycle_free);
    assert_eq!(topology.topo_order, vec!["step:s1", "q1", "step:s2", "q2"]);
    assert!(topology.depth["step:s2"] > topology.depth["step:s1"]);
}

/// 🪪️ Steps and blocks are two independent id namespaces: the demo `building-component` form owns a
/// step `geometry` AND a `buildingComponent` block `geometry` inside it. Without the `step:` prefix
/// both collapse into one graph node with two incoming sequential edges, Kahn's queue drains early
/// and the form reads back as cyclic.
#[semio_framework_async_macros::async_test]
async fn a_block_may_carry_its_own_steps_id_without_forming_a_cycle() {
    let topology = compute_forms_topology(&[step("identity", vec![block("name", None)]), step("geometry", vec![block("count", None), block("geometry", None)])]);
    assert!(topology.cycle_free, "a block id equal to a step id is not a cycle");
    assert_eq!(topology.node_count, 5);
    assert_eq!(topology.topo_order, vec!["step:identity", "name", "step:geometry", "count", "geometry"]);
}
//#endregion 🧪️TopologyLaws
