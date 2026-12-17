//! 🧪️ Tests exact original source admission and complete depth-first order.
use semio_framework_job::OriginalRetirementPump;
use semio_framework_value::{PagedList, RetainedCloneGrant};
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, layer_base, snapshot::DrawingSnapshot};
#[path = "PROOF_DIR/walk.rs"] mod implementation;
use implementation::{AuthoredPreorder, WalkTurn};

type List = PagedList<DrawingLayerNode, { usize::MAX }>;
type OracleRow = (String, String, usize, usize, usize, usize, usize);

fn source_work(mut list: &List, indices: &[usize]) -> u64 {
    let mut work = 1;
    let (leaf, parents) = indices.split_last().unwrap();
    for &index in parents {
        let read = list.get_source_step(index, u64::MAX);
        work += read.work;
        let DrawingLayerNode::Group(group) = read.result.unwrap().unwrap() else { panic!("expected group") };
        list = &group.children;
    }
    let read = list.get_source_step(*leaf, u64::MAX);
    assert!(read.result.unwrap().is_some());
    u64::try_from(work + read.work).unwrap()
}

#[test]
fn exact_grant_pays_measured_paths_and_preserves_oracle_order() {
    let snapshot: DrawingSnapshot = serde_json::from_str(include_str!("PROOF_DIR/tree.json")).unwrap();
    let expected: Vec<OracleRow> = serde_json::from_str(include_str!("PROOF_DIR/expected.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 4096,
        maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
    let pump = OriginalRetirementPump::new();
    let mut turn = pump.turn(50_000, u64::MAX, || Some(0), grant).unwrap();
    let mut walk = AuthoredPreorder::default();
    let mut ancestors: Vec<(usize, usize, usize)> = Vec::new();
    let mut widest_work = 0;
    for (ordinal, (id, _, sibling, depth, visible, group, descendants)) in expected.iter().enumerate() {
        while let Some(&(parent, _, end)) = ancestors.last() {
            if ordinal < end { break; }
            let ((step, _), _)=turn.with_effect(|effect| walk.step(&snapshot, &mut effect.nested_within(grant, 1)).unwrap()).unwrap().unwrap();
            assert!(matches!(step, WalkTurn::CloseGroup {ordinal, subtree_end} if ordinal == parent && subtree_end == end));
            ancestors.pop();
        }
        let indices: Vec<_> = ancestors.iter().map(|(_, index, _)| *index).chain([*sibling]).collect();
        let cost = source_work(&snapshot.layers, &indices);
        widest_work = widest_work.max(cost);
        let ((step, receipt), _)=turn.with_effect(|effect|{
            let mut effect = effect.nested_within(grant, cost - 1);
            let result = walk.step(&snapshot, &mut effect).unwrap();
            assert_eq!(effect.performed_work(), 0, "denial charged work at {id}");
            result
        }).unwrap().unwrap();
        assert!(matches!(step, WalkTurn::Pending));
        assert_eq!(receipt.copied_items, 0);
        let ((step, receipt), _)=turn.with_effect(|effect|{
            let mut effect = effect.nested_within(grant, cost);
            let result = walk.step(&snapshot, &mut effect).unwrap();
            assert_eq!(effect.performed_work(), cost as u128, "exact path at {id}");
            result
        }).unwrap().unwrap();
        let WalkTurn::Node {ordinal: at, parent, sibling: index, depth: actual_depth, visible: actual_visible, node} = step
            else { panic!("exact turn did not yield {id}"); };
        assert_eq!(at, ordinal);
        assert_eq!(parent, ancestors.last().map(|(index, _, _)| *index));
        assert_eq!(index, *sibling);
        assert_eq!(actual_depth, *depth);
        assert_eq!(actual_visible, *visible != 0);
        assert_eq!(layer_base(node).id.to_string(), *id);
        assert_eq!(receipt.copied_items, 1);
        if *group != 0 { ancestors.push((ordinal, *sibling, ordinal + descendants + 1)); }
    }
    assert!(ancestors.is_empty(), "fixture closes both groups before final root");
    let ((step, _), _)=turn.with_effect(|effect|{
        let mut effect = effect.nested_within(grant, 0);
        let result=walk.step(&snapshot,&mut effect).unwrap();
        assert_eq!(effect.performed_work(),0);
        result
    }).unwrap().unwrap();
    assert!(matches!(step, WalkTurn::Pending));
    let ((step, _), _)=turn.with_effect(|effect| walk.step(&snapshot,&mut effect.nested_within(grant,1)).unwrap()).unwrap().unwrap();
    assert!(matches!(step, WalkTurn::Complete));
    assert!(widest_work > 16);
    eprintln!("{} oracle nodes, maximum measured turn {widest_work} Work", expected.len());
}
