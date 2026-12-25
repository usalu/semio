use super::*;
use semio_plugin::HistoryView;
use semio_s_artifact_layout_layout_model::Frame;

fn drop_of(row: &serde_json::Value) -> ImportFile {
    ImportFile { payload: row["payload"].as_str().unwrap().into(), name: row["name"].as_str().unwrap().into(), x: row["x"].as_f64(), y: row["y"].as_f64(), original: row["original"].as_str().map(str::to_owned), width: row["width"].as_u64().map(|side| side as u32), height: row["height"].as_u64().map(|side| side as u32) }
}

#[test]
fn a_dropped_file_becomes_its_card_centred_on_the_drop_point() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️drops.json")).unwrap();
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let config = LayoutConfig::default();
    let history = HistoryView::empty();
    let operation = semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "layout-a".into(), operation_id: 1, generation: 1, canonical_base_revision: [0; 32], retained: Default::default(), authoring_seed: "local:clock-17".into() };
    let doc = ArtifactView::with_operation(&document, &history, operation);
    let cfg = ConfigView { snapshot: &config, window: None };
    for row in fixture["placements"].as_array().unwrap() {
        let emit = handle(&drop_of(row), &doc, &cfg).expect("placed");
        let LayoutMutation::CreateLink(link) = &emit.artifact_mutations[0] else { panic!("link") };
        assert_eq!(link.link.path, row["name"].as_str().unwrap());
        assert_eq!(link.link.proxy_data_url.as_deref(), row["payload"].as_str());
        let Some(LayoutMutation::CreateFrame(created)) = emit.artifact_mutations.last() else { panic!("frame") };
        let Frame::Card { card_kind, bounds, link_id, .. } = &created.frame else { panic!("card") };
        assert_eq!(card_kind, row["card"].as_str().unwrap());
        assert_eq!(link_id.as_deref(), Some(link.link.id.as_str()));
        assert_eq!([bounds.x + bounds.width / 2.0, bounds.y + bounds.height / 2.0], [row["x"].as_f64().unwrap(), row["y"].as_f64().unwrap()]);
    }
    for row in fixture["refusals"].as_array().unwrap() {
        assert!(handle(&drop_of(row), &doc, &cfg).is_err(), "{row}");
    }
}

#[test]
fn every_media_type_of_the_registry_is_offered_to_the_shell() {
    let types = media_types();
    assert!(cards::entries().iter().flat_map(|card| card.descriptor.media).all(|media| types.contains(&media.mime)));
    assert!(types.iter().enumerate().all(|(index, mime)| !types[..index].contains(mime)));
}

#[test]
fn files_that_arrive_together_do_not_cover_each_other() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️drops.json")).unwrap();
    let config = LayoutConfig::default();
    let history = HistoryView::empty();
    for row in fixture["together"].as_array().unwrap() {
        let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
        let mut placed = Vec::new();
        for (index, name) in row["names"].as_array().unwrap().iter().enumerate() {
            let operation = semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "layout-a".into(), operation_id: index as u64 + 1, generation: 1, canonical_base_revision: [0; 32], retained: Default::default(), authoring_seed: "drop".into() };
            let command = ImportFile { payload: "data:application/octet-stream;base64,c29saWQ=".into(), name: name.as_str().unwrap().into(), x: row["x"].as_f64(), y: row["y"].as_f64(), original: None, width: None, height: None };
            let emit = handle(&command, &ArtifactView::with_operation(&document, &history, operation), &ConfigView { snapshot: &config, window: None }).expect("placed");
            let Some(LayoutMutation::CreateFrame(created)) = emit.artifact_mutations.last() else { panic!("frame") };
            placed.push(created.frame.bounds().clone());
            document.pages[0].frames.push(created.frame.clone());
        }
        let covered = document.pages[0].frames.iter().filter(|frame| frame.link_id().is_some()).map(Frame::bounds).collect::<Vec<_>>();
        for (index, a) in covered.iter().enumerate() {
            for b in &covered[index + 1..] {
                assert!(a.x + a.width <= b.x || b.x + b.width <= a.x || a.y + a.height <= b.y || b.y + b.height <= a.y, "{row}: {a:?} covers {b:?}");
            }
        }
        if let (Some(x), Some(y)) = (row["x"].as_f64(), row["y"].as_f64()) {
            assert_eq!([placed[0].x + placed[0].width / 2.0, placed[0].y + placed[0].height / 2.0], [x, y]);
        }
    }
}

#[test]
fn every_extension_and_media_type_of_the_registry_can_be_dropped() {
    let types = drop_types();
    for media in cards::entries().iter().flat_map(|card| card.descriptor.media) {
        assert!(types.contains(&media.mime.to_owned()), "{}", media.mime);
        assert!(media.extensions.iter().all(|extension| types.contains(&format!(".{extension}"))), "{}", media.mime);
    }
}

#[test]
fn a_picture_preview_keeps_the_address_and_size_of_its_original_in_one_edit() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️originals.json")).unwrap();
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let config = LayoutConfig::default();
    let history = HistoryView::empty();
    let operation = semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "layout-a".into(), operation_id: 1, generation: 1, canonical_base_revision: [0; 32], retained: Default::default(), authoring_seed: "original".into() };
    let doc = ArtifactView::with_operation(&document, &history, operation);
    let cfg = ConfigView { snapshot: &config, window: None };
    for row in fixture["placements"].as_array().unwrap() {
        let emit = handle(&drop_of(row), &doc, &cfg).expect("placed");
        let [.., LayoutMutation::CreateLink(created), LayoutMutation::CreateFrame(_)] = emit.artifact_mutations.as_slice() else { panic!("link and frame in one edit") };
        assert_eq!(created.link.hash, row["original"].as_str().map_or_else(String::new, |hash| format!("blake3:{hash}")));
        assert_eq!(u64::from(created.link.width), row["width"].as_u64().unwrap_or(0));
        assert_eq!(u64::from(created.link.height), row["height"].as_u64().unwrap_or(0));
        assert_eq!(created.link.proxy_data_url.as_deref(), row["payload"].as_str());
    }
    for row in fixture["refusals"].as_array().unwrap() {
        assert!(handle(&drop_of(row), &doc, &cfg).is_err(), "{row}");
    }
}
