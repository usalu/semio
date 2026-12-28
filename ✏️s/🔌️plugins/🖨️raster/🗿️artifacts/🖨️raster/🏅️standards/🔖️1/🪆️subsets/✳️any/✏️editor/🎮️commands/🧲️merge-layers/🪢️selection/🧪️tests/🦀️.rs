//! 🧪️ The language-neutral merge plans, read by this test and by the TypeScript test.
use super::*;
use semio_s_artifact_raster_raster_model::retire_raster_layers;
use serde_json::{json, Value};

fn layer(node: &Value) -> Value {
    let identity = json!({"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":0.0,"d":1.0});
    let flag = |name: &str| node[name].as_bool().unwrap_or(false);
    let mut value = json!({"id":node["id"],"name":node["id"],"visible":!flag("hidden"),"locked":flag("locked"),"clipping":flag("clipping"),"opacity":node["opacity"].as_f64().unwrap_or(1.0),"blendMode":node["blend"].as_str().unwrap_or("normal"),"transform":identity});
    if let Some(children) = node["children"].as_array() {
        value["kind"] = json!("group");
        value["mask"] = Value::Null;
        value["children"] = Value::Array(children.iter().map(layer).collect());
    } else if flag("adjustment") {
        value["kind"] = json!("adjustment");
        value["adjustmentKind"] = json!("brightnessContrast");
        value["params"] = json!({});
    } else {
        value["kind"] = json!("pixel");
        value["width"] = json!(1);
        value["height"] = json!(1);
        value["mask"] = Value::Null;
        value["imageKey"] = Value::Null;
    }
    value
}

fn layers(row: &Value) -> Vec<RasterLayerNode> {
    row["layers"].as_array().unwrap().iter().map(|node| semio_framework_pack_json::from_json_str(&layer(node).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()).collect()
}

fn ids(row: &Value) -> Vec<String> {
    row["selection"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect()
}

#[test]
fn every_planned_merge_matches_the_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["planned"].as_array().unwrap() {
        let layers = layers(row);
        let set = merge_set(&layers, &ids(row)).unwrap_or_else(|code| panic!("{}: {code}", row["name"]));
        let removed: Vec<&str> = set.removed.iter().map(|path| layer_node_id(layer_at(&layers, path).unwrap())).collect();
        let blend = match set.blend { RasterBlendMode::Multiply => "multiply", RasterBlendMode::Screen => "screen", _ => "normal" };
        assert_eq!(json!({"parent":set.parent_id,"removed":removed,"skipped":set.skipped,"insert":set.insert,"blend":blend,"notes":set.notes.names(),"hidden":set.notes.hidden}), row["expected"], "{}", row["name"]);
        retire_raster_layers(layers);
    }
}

#[test]
fn every_refused_merge_names_its_reason() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["refused"].as_array().unwrap() {
        let layers = layers(row);
        assert_eq!(merge_set(&layers, &ids(row)).err(), row["code"].as_str(), "{}", row["name"]);
        retire_raster_layers(layers);
    }
}

#[test]
fn notices_speak_english_and_german_only_when_something_changes() {
    assert_eq!(MergeNotes::default().notice("en"), None);
    let notes = MergeNotes { between: true, hidden: 2, ..Default::default() };
    assert!(notes.notice("en").unwrap().starts_with("Hidden layers were not merged and are kept: 2."));
    assert!(notes.notice("de-CH").unwrap().contains("Das Bild kann anders aussehen"));
}

#[test]
fn merge_walk_visits_every_fixture_node_in_preorder() {
    fn expected(layers: &[RasterLayerNode], path: &mut Vec<usize>, output: &mut Vec<Vec<usize>>) {
        for (index, node) in layers.iter().enumerate() {
            path.push(index);
            output.push(path.clone());
            if let RasterLayerNode::Group { children, .. } = node { expected(children, path, output); }
            path.pop();
        }
    }
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["planned"].as_array().unwrap().iter().chain(fixture["refused"].as_array().unwrap()) {
        let layers = layers(row);
        let mut reference = Vec::new();
        expected(&layers, &mut Vec::new(), &mut reference);
        let mut walk = walk::MergeWalk::default();
        let mut actual = Vec::new();
        for _ in 0..(reference.len() * 3 + 2) {
            match walk.step(&layers).unwrap() {
                walk::WalkStep::Node => actual.push(walk.path().to_vec()),
                walk::WalkStep::Continue => {},
                walk::WalkStep::Done => break,
            }
        }
        assert_eq!(actual, reference, "{}", row["name"]);
        assert_eq!(walk.step(&layers).unwrap(), walk::WalkStep::Done);
        retire_raster_layers(layers);
    }
}

#[test]
fn incremental_target_validation_matches_every_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["planned"].as_array().unwrap().iter().chain(fixture["refused"].as_array().unwrap()) {
        let layers = layers(row);
        let ids = ids(row);
        let mut validator = validation::SelectionValidation::default();
        let expected = if row["code"] == "raster.merge-target-missing" { validation::ValidationStep::Missing } else { validation::ValidationStep::Complete };
        let mut terminal = None;
        for _ in 0..100_000 {
            match validator.step(&layers, &ids, 512).unwrap().0 {
                validation::ValidationStep::Pending => {},
                done => { terminal = Some(done); break; },
            }
        }
        assert_eq!(terminal, Some(expected), "{}", row["name"]);
        retire_raster_layers(layers);
    }
}

#[test]
fn target_validation_yields_and_accounts_each_compared_byte() {
    let id = "a".repeat(600);
    let source = json!({"layers":[{"id":id.clone()}]});
    let layers = layers(&source);
    let ids = vec![id];
    let mut validator = validation::SelectionValidation::default();
    assert_eq!(validator.step(&layers, &ids, 0).unwrap(), (validation::ValidationStep::Pending, 0));
    assert_eq!(validator.minimum_copy_bytes(&layers, &ids).unwrap(), 2);
    assert_eq!(validator.step(&layers, &ids, 1).unwrap(), (validation::ValidationStep::Pending, 0));
    let mut bytes = 0;
    loop {
        let (step, used) = validator.step(&layers, &ids, 2).unwrap();
        assert!(used <= 2);
        bytes += used;
        if step == validation::ValidationStep::Complete { break; }
    }
    assert_eq!(bytes, 1200);
    retire_raster_layers(layers);
}

#[test]
fn incremental_index_emits_fixture_roots_in_preorder() {
    fn expected(layers: &[RasterLayerNode], ids: &[String], ancestors: bool, path: &mut Vec<usize>, output: &mut Vec<(Vec<usize>, bool)>) {
        for (index, node) in layers.iter().enumerate() {
            path.push(index);
            let root = !ancestors && ids.iter().any(|id| id == layer_node_id(node));
            output.push((path.clone(), root));
            if let RasterLayerNode::Group { children, .. } = node { expected(children, ids, ancestors || root, path, output); }
            path.pop();
        }
    }
    fn subtree_ends(layers: &[RasterLayerNode], output: &mut Vec<usize>) {
        for node in layers {
            let at = output.len(); output.push(0);
            if let RasterLayerNode::Group { children, .. } = node { subtree_ends(children, output); }
            output[at] = output.len();
        }
    }
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["planned"].as_array().unwrap().iter().chain(fixture["refused"].as_array().unwrap()) {
        let layers = layers(row); let ids = ids(row);
        let mut reference = Vec::new(); expected(&layers, &ids, false, &mut Vec::new(), &mut reference);
        let mut index = index::SelectionIndex::default(); let mut actual = Vec::new();
        for _ in 0..100_000 {
            let (step, used) = index.step(&layers, &ids, 2).unwrap(); assert!(used <= 2);
            match step {
                index::IndexStep::Pending => {},
                index::IndexStep::Node { ordinal, root } => {
                    assert_eq!(ordinal, actual.len());
                    let path = index.path().to_vec();
                    assert_eq!(index.step(&layers, &ids, 0).unwrap().0, step);
                    actual.push((path, root)); assert!(index.acknowledge());
                },
                index::IndexStep::Done => break,
            }
        }
        assert_eq!(actual, reference, "{}", row["name"]);
        let mut expected_ends = Vec::new(); subtree_ends(&layers, &mut expected_ends);
        let actual_ends: Vec<usize> = actual.iter().enumerate().map(|(i, (path, _))| (i + 1..actual.len()).find(|&j| !actual[j].0.starts_with(path)).unwrap_or(actual.len())).collect();
        assert_eq!(actual_ends, expected_ends, "{}", row["name"]);
        assert_eq!(index.step(&layers, &ids, 0).unwrap().0, index::IndexStep::Done);
        retire_raster_layers(layers);
    }
}

#[test]
fn incremental_index_stalls_for_byte_grants_and_holds_accepted_nodes() {
    let id = "a".repeat(600);
    let source = json!({"layers":[{"id":id.clone()}]});
    let layers = layers(&source); let ids = vec![id];
    let mut index = index::SelectionIndex::default();
    assert_eq!(index.step(&layers, &ids, 0).unwrap().0, index::IndexStep::Pending);
    assert_eq!(index.minimum_copy_bytes(&layers, &ids).unwrap(), 2);
    assert_eq!(index.step(&layers, &ids, 1).unwrap(), (index::IndexStep::Pending, 0));
    let mut bytes = 0;
    loop {
        let (step, used) = index.step(&layers, &ids, 2).unwrap(); bytes += used; assert!(used <= 2);
        if let index::IndexStep::Node { ordinal, root } = step { assert_eq!(ordinal, 0); assert!(root); break; }
    }
    assert_eq!(bytes, 1200);
    assert_eq!(index.step(&layers, &ids, 0).unwrap().0, index::IndexStep::Node { ordinal: 0, root: true });
    assert!(index.acknowledge()); assert!(!index.acknowledge());
    retire_raster_layers(layers);
}

#[test]
fn collected_selection_has_exact_fixture_ranges_and_preserves_cancellation() {
    use semio_framework_value::{RetainedCloneGrant,work::RetainedWorkLedger};
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["planned"].as_array().unwrap().iter().chain(fixture["refused"].as_array().unwrap()) {
        let layers = layers(row); let ids = ids(row);
        let mut collector = collection::SelectionCollection::default();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 512, maximum_capacity_bytes: 262144, maximum_release_bytes: 262144, maximum_depth: 64 };
        let mut cancelled = RetainedWorkLedger::new(grant); let mut actual = None;
        assert!(collector.step(&layers, &ids, true, &mut cancelled, &mut actual).is_err());
        assert!(collector.rows().is_none());
        for _ in 0..100_000 {
            let mut work = RetainedWorkLedger::new(grant); let mut actual = None;
            if collector.step(&layers, &ids, false, &mut work, &mut actual).unwrap() { break; }
        }
        let rows = collector.rows().expect("collection completed");
        for (i, entry) in rows.iter().enumerate() {
            assert!(entry.end > i && entry.end <= rows.len());
            if let Some(parent) = entry.parent { assert!(parent < i && rows[parent].end >= entry.end); }
        }
        let expected = merge_set(&layers, &ids);
        if let Ok(set) = expected {
            let visible: Vec<&str> = rows.iter().filter(|entry| entry.root).filter_map(|entry| {
                let mut path = vec![entry.child]; let mut parent = entry.parent;
                while let Some(index) = parent { path.push(rows[index].child); parent = rows[index].parent; }
                path.reverse(); let node = layer_at(&layers, &path)?;
                layer_visible(node).then_some(layer_node_id(node))
            }).collect();
            if set.notes.hidden == 0 { assert_eq!(visible.len(), set.removed.len(), "{}", row["name"]); }
        }
        retire_raster_layers(layers);
    }
}

#[test]
fn collected_selection_waits_for_capacity_and_transfers_only_after_completion() {
    use semio_framework_value::{RetainedCloneGrant,work::RetainedWorkLedger};
    let source = json!({"layers":[{"id":"a"}]}); let layers = layers(&source); let ids = vec!["a".to_owned()];
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 512, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 64 };
    let mut collector = collection::SelectionCollection::default();
    for _ in 0..20 { let mut work = RetainedWorkLedger::new(grant); let mut actual = None; assert!(!collector.step(&layers,&ids,false,&mut work,&mut actual).unwrap()); assert!(actual.is_none()); }
    assert!(collector.rows().is_none());
    let funded = RetainedCloneGrant { maximum_capacity_bytes: 4096, ..grant };
    for _ in 0..200 { let mut work = RetainedWorkLedger::new(funded); let mut actual = None; if collector.step(&layers,&ids,false,&mut work,&mut actual).unwrap() { break; } }
    assert_eq!(collector.rows().unwrap().len(), 1);
    let mut denied = RetainedWorkLedger::new(RetainedCloneGrant { maximum_items: 0, ..funded });
    assert!(collector.take_rows(&mut denied).is_none());
    let mut admitted = RetainedWorkLedger::new(funded);
    assert_eq!(collector.take_rows(&mut admitted).unwrap().len(), 1);
    assert!(collector.rows().is_none());
    retire_raster_layers(layers);
}

#[test]
fn inspected_selection_matches_fixture_admission() {
    use semio_framework_value::{RetainedCloneGrant,work::RetainedWorkLedger};
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 512, maximum_capacity_bytes: 262144, maximum_release_bytes: 262144, maximum_depth: 64 };
    for row in fixture["planned"].as_array().unwrap().iter().chain(fixture["refused"].as_array().unwrap()) {
        if row["code"] == "raster.merge-target-missing" { continue; }
        let layers = layers(row); let ids = ids(row); let mut collector = collection::SelectionCollection::default();
        for _ in 0..100_000 { let mut work = RetainedWorkLedger::new(grant); let mut actual = None; if collector.step(&layers,&ids,false,&mut work,&mut actual).unwrap() { break; } }
        let mut transfer = RetainedWorkLedger::new(grant); let rows = collector.take_rows(&mut transfer).unwrap();
        let mut inspection = inspection::SelectionInspection::new(rows);
        let mut denied = RetainedWorkLedger::new(RetainedCloneGrant { maximum_copy_bytes: 0, ..grant }); assert_eq!(inspection.step(&layers,false,&mut denied), Ok(false)); assert!(inspection.rows().is_none());
        let mut result = None;
        for _ in 0..100_000 {
            let mut cancelled = RetainedWorkLedger::new(grant); assert_eq!(inspection.step(&layers,true,&mut cancelled), Err("raster.merge-inspection-cancelled"));
            let mut work = RetainedWorkLedger::new(grant); match inspection.step(&layers,false,&mut work) {Ok(true)=>{result=Some(Ok(()));break},Ok(false)=>{},Err(error)=>{result=Some(Err(error));break}}
        }
        assert_eq!(result, Some(merge_set(&layers,&ids).map(|_| ())), "{}", row["name"]);
        retire_raster_layers(layers);
    }
}

#[test]
fn placement_matches_every_planned_fixture() {
    use semio_framework_value::{RetainedCloneGrant,work::RetainedWorkLedger};
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 512, maximum_capacity_bytes: 262144, maximum_release_bytes: 262144, maximum_depth: 64 };
    for row in fixture["planned"].as_array().unwrap() {
        let layers = layers(row); let ids = ids(row); let mut collector = collection::SelectionCollection::default();
        for _ in 0..100_000 { let mut w=RetainedWorkLedger::new(grant);let mut actual=None;if collector.step(&layers,&ids,false,&mut w,&mut actual).unwrap(){break} }
        let mut w=RetainedWorkLedger::new(grant);let rows=collector.take_rows(&mut w).unwrap();let mut check=inspection::SelectionInspection::new(rows);
        for _ in 0..100_000 {let mut w=RetainedWorkLedger::new(grant);if check.step(&layers,false,&mut w).unwrap(){break}}
        let mut w=RetainedWorkLedger::new(grant);let rows=check.take_rows(&mut w).unwrap();let mut place=placement::SelectionPlacement::new(rows);
        let mut denied=RetainedWorkLedger::new(RetainedCloneGrant { maximum_copy_bytes:0,..grant });assert_eq!(place.step(false,&mut denied),Ok(false));
        for _ in 0..100_000 {let mut cancelled=RetainedWorkLedger::new(grant);assert_eq!(place.step(true,&mut cancelled),Err("raster.merge-placement-cancelled"));let mut w=RetainedWorkLedger::new(grant);if place.step(false,&mut w).unwrap(){break}}
        let result=place.result().expect("placement complete");let rows=place.rows().unwrap();
        let parent=result.parent.map(|mut index|{let mut path=Vec::new();loop{path.push(rows[index].child);if let Some(next)=rows[index].parent{index=next}else{break}}path.reverse();layer_node_id(layer_at(&layers,&path).unwrap()).to_owned()});
        let existing=merge_set(&layers,&ids).unwrap();
        assert_eq!((parent,result.insert,result.between,result.hidden),(existing.parent_id,existing.insert,existing.notes.between,existing.notes.hidden),"{}",row["name"]);
        retire_raster_layers(layers);
    }
}

#[test]
fn output_stream_matches_every_planned_fixture() {
    use semio_framework_value::{RetainedCloneGrant,work::RetainedWorkLedger};
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 512, maximum_capacity_bytes: 524288, maximum_release_bytes: 524288, maximum_depth: 64 };
    for row in fixture["planned"].as_array().unwrap() {
        let layers = layers(row); let ids = ids(row); let mut collector=collection::SelectionCollection::default();
        for _ in 0..100_000 {let mut w=RetainedWorkLedger::new(grant);let mut a=None;if collector.step(&layers,&ids,false,&mut w,&mut a).unwrap(){break}}
        let mut w=RetainedWorkLedger::new(grant);let rows=collector.take_rows(&mut w).unwrap();let mut check=inspection::SelectionInspection::new(rows);
        for _ in 0..100_000 {let mut w=RetainedWorkLedger::new(grant);if check.step(&layers,false,&mut w).unwrap(){break}}
        let mut w=RetainedWorkLedger::new(grant);let rows=check.take_rows(&mut w).unwrap();let mut place=placement::SelectionPlacement::new(rows);
        for _ in 0..100_000 {let mut w=RetainedWorkLedger::new(grant);if place.step(false,&mut w).unwrap(){break}}
        let summary=place.result().unwrap();let mut w=RetainedWorkLedger::new(grant);let rows=place.take_rows(&mut w).unwrap();let mut stream=output::SelectionOutput::new(rows,summary);
        let mut removed=Vec::new();let mut skipped=Vec::new();
        for _ in 0..100_000 {
            let mut denied=RetainedWorkLedger::new(grant);assert_eq!(stream.step(true,&mut denied),Err("raster.merge-output-cancelled"));
            let mut w=RetainedWorkLedger::new(grant);match stream.step(false,&mut w).unwrap() {
                output::OutputStep::Pending=>{},output::OutputStep::Done=>break,
                event @ (output::OutputStep::Removed(_) | output::OutputStep::Skipped(_))=>{
                    let ordinal=match event {output::OutputStep::Removed(i)|output::OutputStep::Skipped(i)=>i,_=>unreachable!()};let rows=stream.rows();let mut path=Vec::new();let mut current=Some(ordinal);while let Some(i)=current {path.push(rows[i].child);current=rows[i].parent;}path.reverse();
                    if matches!(event,output::OutputStep::Removed(_)) {removed.push(path);}else{skipped.push(layer_node_id(layer_at(&layers,&path).unwrap()).to_owned());}
                    let mut w=RetainedWorkLedger::new(grant);assert_eq!(stream.step(false,&mut w).unwrap(),event);assert!(stream.acknowledge());
                },
            }
        }
        let expected=merge_set(&layers,&ids).unwrap();assert_eq!(removed,expected.removed,"{}",row["name"]);assert_eq!(skipped,expected.skipped,"{}",row["name"]);assert_eq!(stream.notes().unwrap(),expected.notes,"{}",row["name"]);assert_eq!(stream.blend().unwrap(),expected.blend,"{}",row["name"]);
        let count=stream.rows().len();let mut denied=RetainedWorkLedger::new(RetainedCloneGrant { maximum_items:0,..grant });assert!(stream.take_rows(&mut denied).is_none());
        let mut transfer=RetainedWorkLedger::new(grant);let returned=stream.take_rows(&mut transfer).unwrap();assert!(stream.rows().is_empty());assert_eq!(returned.len(),count);
        retire_raster_layers(layers);
    }
}

#[test]
fn materialized_selection_matches_every_planned_fixture() {
    use semio_framework_value::{RetainedCloneGrant,work::RetainedWorkLedger};
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 512, maximum_capacity_bytes: 524288, maximum_release_bytes: 524288, maximum_depth: 64 };
    for row in fixture["planned"].as_array().unwrap() {
        let layers = layers(row);let ids=ids(row);let mut coll=collection::SelectionCollection::default();
        for _ in 0..100_000 {let mut w=RetainedWorkLedger::new(grant);let mut a=None;if coll.step(&layers,&ids,false,&mut w,&mut a).unwrap(){break}}
        let mut w=RetainedWorkLedger::new(grant);let mut check=inspection::SelectionInspection::new(coll.take_rows(&mut w).unwrap());
        for _ in 0..100_000 {let mut w=RetainedWorkLedger::new(grant);if check.step(&layers,false,&mut w).unwrap(){break}}
        let mut w=RetainedWorkLedger::new(grant);let mut place=placement::SelectionPlacement::new(check.take_rows(&mut w).unwrap());
        for _ in 0..100_000 {let mut w=RetainedWorkLedger::new(grant);if place.step(false,&mut w).unwrap(){break}}
        let summary=place.result().unwrap();let mut w=RetainedWorkLedger::new(grant);let stream=output::SelectionOutput::new(place.take_rows(&mut w).unwrap(),summary);let mut build=materialization::SelectionMaterialization::new(stream,summary);
        if row["name"]=="multibyte parent and skipped identity" {
            let mut refused=false;for _ in 0..100_000 {let mut w=RetainedWorkLedger::new(grant);let mut a=None;match build.step(&layers,1,false,&mut w,&mut a) {Err("raster.merge-materialization-body-too-small")=>{refused=true;break},Ok(false)=>{},other=>panic!("unexpected small body result: {other:?}")}}assert!(refused);
        }
        for _ in 0..100_000 {let mut cancelled=RetainedWorkLedger::new(grant);let mut a=None;assert_eq!(build.step(&layers,4,true,&mut cancelled,&mut a),Err("raster.merge-materialization-cancelled"));let mut w=RetainedWorkLedger::new(grant);let mut a=None;if build.step(&layers,4,false,&mut w,&mut a).unwrap(){break}}
        let mut denied=RetainedWorkLedger::new(RetainedCloneGrant{maximum_items:0,..grant});assert!(build.take_output(&mut denied).is_none());let mut w=RetainedWorkLedger::new(grant);let actual=build.take_output(&mut w).unwrap();let expected=merge_set(&layers,&ids).unwrap();assert_eq!(actual,expected,"{}",row["name"]);
        retire_raster_layers(layers);
    }
}
