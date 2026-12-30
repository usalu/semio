//! 🧪️ Inline source probing pauses without changing source classification.
use super::*;

pub(super) fn file_url(damaged: bool) -> String {
    use semio_s_plugin_block_hubs::brep::{encode_source_carrier, Frame, Unit};
    let mut carrier = encode_source_carrier("Panel", Unit::Millimetre, Frame::ZUp, &[1, 2, 3]).unwrap();
    if damaged { carrier[0] = 0; }
    file_url_with_carrier(&carrier)
}

pub(super) fn file_url_with_carrier(carrier: &[u8]) -> String {
    let metadata = serde_json::json!({"asset":{"version":"2.0"},"extensionsUsed":["SEMIO_brep"],"extensions":{"SEMIO_brep":{"bufferView":0}},"buffers":[{"byteLength":carrier.len()}],"bufferViews":[{"buffer":0,"byteLength":carrier.len()}]});
    let mut json = serde_json::to_vec(&metadata).unwrap(); json.resize(json.len().next_multiple_of(4), b' ');
    let bin = carrier.len().next_multiple_of(4); let total = 28 + json.len() + bin;
    let mut glb = b"glTF".to_vec();
    for value in [2, total as u32, json.len() as u32, 0x4e4f534a] { glb.extend_from_slice(&value.to_le_bytes()); }
    glb.extend_from_slice(&json);
    for value in [bin as u32, 0x004e4942] { glb.extend_from_slice(&value.to_le_bytes()); }
    glb.extend_from_slice(carrier); glb.resize(total, 0);
    format!("{DERIVED_GLB_DATA_URL_PREFIX}{}", semio_framework_io_base64::base64_standard_encode(glb))
}

#[test]
fn inline_probe_suspends_at_each_range_and_reports_real_source_status() {
    for damaged in [false, true] {
        let url = file_url(damaged); let mut probe = None; let mut turns = 0;
        let outcome = loop {
            turns += 1;
            match inline_probe(&mut probe, Some(&url)) {
                Source::Pending => assert!(turns < 16),
                result => break result,
            }
        };
        assert!(turns >= 5); assert!(probe.is_none());
        assert!(if damaged { matches!(outcome, Source::Damaged) } else { matches!(outcome, Source::Available) });
    }
    assert!(matches!(inline_probe(&mut None, None), Source::Absent));
}

#[test]
fn probe_rejects_short_or_oversized_host_reply() {
    assert!(SourceProbe::Header(0..32).accept(&[0; 12]).is_err());
    assert!(SourceProbe::Header(0..32).accept(&[0; 14]).is_err());
}

#[test]
fn retained_publication_matches_the_shared_range_plan_fixture() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🧪️retained-byte-range.json")).unwrap();
    let expected = &law["plan"]; let mut revision = [0; 32];
    for (index, slot) in revision.iter_mut().enumerate() { *slot = if index % 2 == 0 { 15 } else { 240 }; }
    let publication = retained_publication(expected["url"].as_str().unwrap(), 65537..65544, revision, "ImportedMesh");
    let Publication::Inline(effects) = publication else { panic!("expected one range plan"); };
    let [Effect::DownloadMediaExport { filename, mime_type, data, encoding }] = effects.as_slice() else { panic!("expected download effect"); };
    assert_eq!(filename, "ImportedMesh.sbrep"); assert_eq!(mime_type, "application/octet-stream"); assert_eq!(encoding.as_deref(), Some("retained-byte-range-v1"));
    assert_eq!(serde_json::from_str::<serde_json::Value>(data).unwrap(), *expected);
}

