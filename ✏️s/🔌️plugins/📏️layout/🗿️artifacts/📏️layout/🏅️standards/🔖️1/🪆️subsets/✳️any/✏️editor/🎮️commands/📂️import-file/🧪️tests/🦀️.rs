use super::*;
use semio_plugin::HistoryView;
use semio_s_artifact_layout_layout_model::Frame;

fn drop_of(row: &serde_json::Value) -> ImportFile {
    ImportFile { payload: row["payload"].as_str().unwrap().into(), name: row["name"].as_str().unwrap().into(), x: row["x"].as_f64(), y: row["y"].as_f64() }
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
            let command = ImportFile { payload: "data:application/octet-stream;base64,c29saWQ=".into(), name: name.as_str().unwrap().into(), x: row["x"].as_f64(), y: row["y"].as_f64() };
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

fn data_url(mime: &str, bytes: &[u8]) -> String {
    format!("data:{mime};base64,{}", semio_framework_io_base64::base64_standard_encode(bytes))
}

fn open_in(document: &LayoutSnapshot, name: &str, payload: String) -> Result<document::Opened, semio_plugin::Fault> {
    let config = LayoutConfig::default();
    let history = HistoryView::empty();
    let operation = semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "layout-a".into(), operation_id: 1, generation: 1, canonical_base_revision: [0; 32], retained: Default::default(), authoring_seed: "open".into() };
    open(&ImportFile { payload, name: name.into(), x: None, y: None }, &ArtifactView::with_operation(document, &history, operation), &ConfigView { snapshot: &config, window: None }, &|| true)
}

fn applied(base: &LayoutSnapshot, mutations: &[LayoutMutation]) -> LayoutSnapshot {
    mutations.iter().fold(base.clone(), |snapshot, mutation| {
        let outcome = <LayoutMutation as protocol::ColdMutation<LayoutSnapshot>>::diff(mutation, &snapshot);
        protocol::apply_diff_cold(outcome.diff(), &snapshot).expect("applies")
    })
}

fn exported(format: &str, document: &LayoutSnapshot) -> Vec<u8> {
    semio_s_artifact_layout_layout_io::interchange::export_document(format, document, &mut |_| true).expect("exported").value
}

/// 📦️ A stored zip of the members the package export writes: its manifest and the layout document.
fn exported_package(document: &LayoutSnapshot) -> Vec<u8> {
    stored_zip(&[("package-manifest.json", br#"{"schema":"layout.package-manifest/v1","document":"document.json"}"#.to_vec()), ("document.json", exported("json", document))])
}

fn stored_zip(members: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let (mut local, mut central) = (Vec::new(), Vec::new());
    for (name, body) in members {
        let crc = !body.iter().fold(u32::MAX, |crc, byte| (0..8).fold(crc ^ u32::from(*byte), |crc, _| (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg())));
        let sizes = [crc.to_le_bytes(), (body.len() as u32).to_le_bytes(), (body.len() as u32).to_le_bytes()].concat();
        let (length, offset) = ((name.len() as u16).to_le_bytes(), (local.len() as u32).to_le_bytes());
        central.extend([&b"PK\x01\x02\x14\0\x14\0\0\0\0\0\0\0\x21\0"[..], &sizes, &length, &[0; 12], &offset, name.as_bytes()].concat());
        local.extend([&b"PK\x03\x04\x14\0\0\0\0\0\0\0\x21\0"[..], &sizes, &length, &[0, 0], name.as_bytes(), body].concat());
    }
    let count = (members.len() as u16).to_le_bytes();
    let end = [&b"PK\x05\x06\0\0\0\0"[..], &count, &count, &(central.len() as u32).to_le_bytes(), &(local.len() as u32).to_le_bytes(), &[0, 0]].concat();
    [local, central, end].concat()
}

#[test]
fn a_file_takes_the_route_of_its_format() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️documents.json")).unwrap();
    for row in fixture["formats"].as_array().unwrap() {
        let route = match document::format_of(row["name"].as_str().unwrap(), row["mime"].as_str().unwrap()).map(|format| format.route) {
            Some(document::DocumentRoute::Replace(_)) => "replace",
            Some(document::DocumentRoute::Append(_)) => "append",
            Some(document::DocumentRoute::Drawing(..)) => "drawing",
            None => "card",
        };
        assert_eq!(route, row["route"].as_str().unwrap(), "{row}");
    }
    let types = drop_types();
    assert!(document::DOCUMENT_FORMATS.iter().all(|format| types.contains(&format!(".{}", format.extension)) && types.contains(&format.mime.to_owned())));
}

#[test]
fn a_document_file_replaces_the_document_in_one_edit() {
    let base = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut other = base.clone();
    other.name = "Imported".into();
    for (name, format) in [("other.json", "json"), ("other.idml", "idml"), ("other.zip", "zip")] {
        let file = if format == "zip" { exported_package(&other) } else { exported(format, &other) };
        let opened = open_in(&base, name, data_url("application/octet-stream", &file)).unwrap_or_else(|fault| panic!("{name}: {fault:?}"));
        assert!(matches!(opened.emit.artifact_mutations.as_slice(), [LayoutMutation::ReplaceDocument(_)]), "{name}");
        assert_eq!(applied(&base, &opened.emit.artifact_mutations).pages.len(), other.pages.len(), "{name}");
    }
}

#[test]
fn a_pdf_appends_its_pages_under_new_identities_in_one_edit() {
    let base = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let file = data_url("application/pdf", &exported("pdf", &base));
    let opened = open_in(&base, "report.pdf", file).expect("opened");
    let result = applied(&base, &opened.emit.artifact_mutations);
    assert_eq!(result.pages.len(), base.pages.len() * 2);
    assert_eq!(result.pages[base.pages.len()].name, "report 1");
    assert!(opened.diagnostics.iter().any(|code| code == "layout.pdf.editable-projection"));
    semio_s_artifact_layout_layout_model::validation::validate_document(&result).expect("valid");
}

#[test]
fn a_drawing_file_becomes_a_vector_card_in_one_edit() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️documents.json")).unwrap();
    let row = &fixture["dxf"];
    let base = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let opened = open_in(&base, row["name"].as_str().unwrap(), data_url("application/octet-stream", row["text"].as_str().unwrap().as_bytes())).expect("opened");
    let Some(LayoutMutation::CreateFrame(created)) = opened.emit.artifact_mutations.last() else { panic!("frame") };
    let Frame::Card { card_kind, .. } = &created.frame else { panic!("card") };
    assert_eq!(card_kind, row["card"].as_str().unwrap());
    assert_eq!(serde_json::json!(opened.diagnostics), row["diagnostics"]);
}

#[test]
fn an_unreadable_or_cancelled_document_file_changes_nothing() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️documents.json")).unwrap();
    let base = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    for row in fixture["refusals"].as_array().unwrap() {
        let fault = open_in(&base, row["name"].as_str().unwrap(), data_url("application/octet-stream", row["text"].as_str().unwrap().as_bytes())).map(|_| ()).expect_err("refused");
        assert_eq!(fault.code.as_str(), row["code"].as_str().unwrap(), "{row}");
    }
    let config = LayoutConfig::default();
    let history = HistoryView::empty();
    let command = ImportFile { payload: data_url("application/pdf", &exported("pdf", &base)), name: "report.pdf".into(), x: None, y: None };
    let fault = open(&command, &ArtifactView::new(&base, &history), &ConfigView { snapshot: &config, window: None }, &|| false).map(|_| ()).expect_err("cancelled");
    assert_eq!(fault.code.as_str(), "layout.import.cancelled");
}
