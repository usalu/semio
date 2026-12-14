//! ⚖️ The shared value comparison refuses mismatched post-apply sources and edge fields.
use super::*;

#[test]
fn exact_post_apply_edge_query_refuses_foreign_fields() {
    let input: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let text = |key| input[key].as_str().unwrap();
    let target = &input["target"]; let dialect = &target["dialect"];
    let source = PostApplySourceRef { parent_artifact_id: text("parentArtifactId"), snapshot_sha256: &[0xaa; 32], spr_sha256: &[0xbb; 32], source_generation: input["sourceGeneration"].as_u64().unwrap(), operation_id: text("operationId") };
    let edge = PostApplyEdgeRef { owner: text("owner"), slot: text("slot"), entry_id: text("entryId"), entry_index: input["entryIndex"].as_u64().unwrap() as u32, child: ChildRefFields { child_id: text("childId"), artifact_id: target["artifactId"].as_str().unwrap(), artifact_kind: dialect["artifactKind"].as_str().unwrap(), standard: dialect["standard"].as_str().unwrap(), subset: dialect["subset"].as_str().unwrap() } };
    let query = PostApplyEdgeQueryRef { source, edge };
    assert!(query.matches(&source, &edge));
    let mut foreign = edge; foreign.entry_id = "other";
    assert!(!query.matches(&source, &foreign));
    foreign = edge; foreign.child.child_id = "other";
    assert!(!query.matches(&source, &foreign));
    foreign = edge; foreign.entry_index += 1;
    assert!(!query.matches(&source, &foreign));
    let mut stale = source; stale.source_generation += 1;
    assert!(!query.matches(&stale, &edge));
}
