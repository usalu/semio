//! 🧪️ The ISO box maps metre dimensions to the STEP writer’s XYZ order.
use super::*;
use semio_s_artifact_norm_iso16757_model::part_2::{GeometryNode, GeometryObject};

#[test]
fn explicit_step_box_selection_matches_neutral_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("selection.json")).unwrap();
    let target = fixture["target"].as_str().unwrap();
    for row in fixture["items"].as_array().unwrap() {
        let values = row["dimensions"].as_array().unwrap();
        let parameters = values.iter().enumerate().map(|(index, value)| (["width", "height", "depth"][index].to_string(), value.as_f64().unwrap())).collect();
        let object = GeometryObject { id: row["id"].as_str().unwrap().into(), shape: Some(GeometryNode::Primitive { kind: "box".into(), parameters }), symbolic: None, spaces: vec![], surfaces: vec![], ports: vec![], parameter_bindings: semio_s_artifact_norm_iso16757_model::IdMap::new() };
        let result = StepBoxSelection::match_box(target, &object.id, &object);
        match row["result"].as_str().unwrap() {
            "skip" => assert_eq!(result.unwrap(), None),
            "select" => { let xyz = result.unwrap().unwrap(); let expected = row["xyz"].as_array().unwrap(); assert_eq!(xyz, [expected[0].as_f64().unwrap(), expected[1].as_f64().unwrap(), expected[2].as_f64().unwrap()]); },
            "invalid" => assert_eq!(result.unwrap_err(), crate::static_box::BoxFault::Invalid),
            _ => panic!("unknown vector"),
        }
    }
}


#[test]
fn selected_box_topology_admission_keeps_its_original_source_and_cancels() { selected_box_session(false); }

#[test]
fn selected_box_session_writes_into_same_source_page_custody() { selected_box_session(true); }

fn selected_box_session(produce: bool) {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::RetainedCloneGrant;
    let stock = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 19, maximum_depth: 4096 };
    let fixture: serde_json::Value = serde_json::from_str(include_str!("selection.json")).unwrap();
    let coordinates = fixture["topology"]["xyz"].as_array().unwrap();
    let xyz = [coordinates[0].as_f64().unwrap(), coordinates[1].as_f64().unwrap(), coordinates[2].as_f64().unwrap()];
    assert_eq!(xyz.iter().product::<f64>(), fixture["topology"]["volume"].as_f64().unwrap());
    assert_eq!(fixture["topology"]["denied"], "preserve"); assert_eq!(fixture["topology"]["cancel"], "close");
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(10371), Generation(1), stock, || Some(0), u64::MAX, 1_000_000);
    let mut selection = StepBoxSelection::default();
    caller.turn(stock, |cx| { selection.binding = Some(semio_framework_job::OriginalSourceBinding::borrow(cx)); selection.xyz = Some(xyz); Ok(()) }).unwrap();
    let mut topology = None;
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock };
    assert!(!caller.turn(denied, |cx| selection.admit_topology(&mut topology, cx)).unwrap());
    assert!(topology.is_none());
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(10372), Generation(1), stock, || Some(0), u64::MAX, 1_000_000);
    assert!(foreign.turn(stock, |cx| Ok(selection.admit_topology(&mut topology, cx).is_err())).unwrap());
    assert!(topology.is_none()); foreign.retire(stock);
    assert!(caller.turn(stock, |cx| selection.admit_topology(&mut topology, cx)).unwrap());
    let mut topology = topology.unwrap(); assert_eq!(topology.phase(), "birth");
    for _ in 0..100000 { if caller.turn(stock, |cx| topology.step(cx)).unwrap() { break; } }
    assert_eq!(topology.phase(), "ready");
    let (mut capture, mut solid, mut source) = (None, None, None);
    assert!(caller.turn(stock, |cx| topology.take(&mut capture, &mut solid, &mut source, cx)).unwrap());
    assert!(topology.terminal_is_empty()); drop(topology);
    let mut publication = None;
    assert!(!caller.turn(denied, |cx| selection.admit_publication(&mut capture, &mut solid, &mut source, &mut publication, cx)).unwrap());
    assert!(capture.is_some() && solid.is_some() && source.is_some() && publication.is_none());
    assert!(caller.turn(stock, |cx| selection.admit_publication(&mut capture, &mut solid, &mut source, &mut publication, cx)).unwrap());
    assert!(capture.is_none() && solid.is_none() && source.is_none());
    let mut publication = publication.unwrap();
    for _ in 0..100000 { if caller.turn(stock, |cx| publication.step(cx)).unwrap() { break; } }
    assert_eq!(publication.phase(), "ready");
    let mut key = None;
    assert!(caller.turn(stock, |cx| publication.take(&mut capture, &mut key, &mut source, cx)).unwrap());
    assert!(publication.terminal_is_empty()); drop(publication);
    let mut writer = None;
    assert!(!caller.turn(denied, |cx| selection.admit_writer(&mut capture, &mut key, &mut source, &mut writer, stock.maximum_release_bytes, cx)).unwrap());
    assert!(capture.is_some() && key.is_some() && source.is_some() && writer.is_none());
    assert!(caller.turn(stock, |cx| selection.admit_writer(&mut capture, &mut key, &mut source, &mut writer, stock.maximum_release_bytes, cx)).unwrap());
    assert!(capture.is_none() && key.is_none() && source.is_none());
    let mut writer = writer.unwrap();
    let mut text = None;
    if produce {
        let mut ready = false;
        for _ in 0..100000 { if caller.turn(stock, |cx| writer.step(cx)).unwrap() { ready = true; break; } }
        assert!(ready);
        assert!(caller.turn(stock, |cx| writer.take(&mut text, cx)).unwrap());
        assert!(text.as_ref().unwrap().starts_with("ISO-10303-21;"));
    } else { caller.cancel().cancel_now(); }
    writer.begin_close();
    for _ in 0..100000 { if writer.terminal_is_empty() { break; } caller.turn(stock, |cx| writer.close_step(cx)).unwrap(); }
    assert!(writer.terminal_is_empty()); drop(writer);
    if produce {
        let mut chunks = None;
        while chunks.is_none() { caller.turn(stock, |cx| semio_plugin::app::ArtifactOutputChunks::original_birth_admit(1 << 19, &mut chunks, cx)).unwrap(); }
        let mut pages = None;
        assert!(caller.turn(stock, |cx| crate::step_output::DownloadOutputHandoff::admit_named(&mut text, &mut chunks, &mut pages, "geometry.step", "application/step", 1 << 19, stock.maximum_release_bytes, cx)).unwrap());
        assert!(text.is_none() && chunks.is_none());
        let mut pages = pages.unwrap();
        let mut ready = false;
        for _ in 0..100000 { if caller.turn(stock, |cx| pages.step(cx)).unwrap() == crate::step_output::DownloadOutputStep::Ready { ready = true; break; } }
        assert!(ready);
        let mut loan = None;
        while loan.is_none() { caller.turn(stock, |cx| cx.original_source_parent()?.admit_loan(&mut loan, cx)).unwrap(); }
        let (mut download, mut custody, mut destination) = (None, None, None);
        for _ in 0..4 { if caller.turn(stock, |cx| pages.publish_custody(&mut loan, &mut download, &mut custody, &mut destination, cx)).unwrap() { break; } }
        assert!(destination.is_some() && loan.is_none() && download.is_none() && custody.is_none());
        let mut custody = destination.unwrap();
        caller.cancel().cancel_now(); custody.begin_close();
        for _ in 0..100000 { if custody.terminal_is_empty() { break; } caller.turn(stock, |cx| custody.close_step(cx)).unwrap(); }
        assert!(custody.terminal_is_empty()); drop(custody);
        pages.begin_close();
        for _ in 0..100000 { if pages.terminal_is_empty() { break; } caller.turn(stock, |cx| pages.close_step(cx)).unwrap(); }
        assert!(pages.terminal_is_empty()); drop(pages);
    }
    caller.retire(stock);
}
