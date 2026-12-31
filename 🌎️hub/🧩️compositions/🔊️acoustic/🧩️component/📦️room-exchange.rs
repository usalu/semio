//! 📦️ Converts portable Acoustic Studio scenes to and from Semio room documents.

use super::room_codec::AcousticSnapshot;
use semio_framework_pack::snapshot::ArtifactDsl;
use semio_framework_value::{DslValue, FromValue};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::IoEntry;
use semio_os_kernel::io::io_schema::{Confidence, IoFidelity, IoPayload, CARRIER_TEXT};
use semio_s_artifact_stdio_contract::carrier::{Carried, CarrierCodec, loss};
use semio_plugin::Fault;

const MAX_BYTES: usize = 32 * 1024;

fn object_has(value: &DslValue, keys: &[&str]) -> bool {
    match value {
        DslValue::Object(fields) => fields.len() == keys.len() && keys.iter().all(|key| fields.iter().any(|(name, _)| name.as_str() == *key)),
        _ => false,
    }
}

fn project_scene(value: &DslValue) -> Result<&DslValue, Fault> {
    if value.get("format").and_then(DslValue::as_str) != Some("semio-acoustic") { return Ok(value); }
    let bad = || super::wire::invalid_scene("Invalid Acoustic Studio project.");
    if !object_has(value, &["format", "version", "project"]) || value.get("version").and_then(DslValue::as_f64) != Some(1.0) { return Err(bad()); }
    let project = value.get("project").ok_or_else(bad)?;
    if !object_has(project, &["scene", "source", "receiver", "surface", "signal", "mode", "volume", "showPaths"]) { return Err(bad()); }
    let scene = project.get("scene").ok_or_else(bad)?;
    let selected = |key: &str, list: &str| {
        let count = scene.get(list).and_then(DslValue::as_array).map_or(0, |items| items.len());
        project.get(key).and_then(DslValue::as_f64).is_some_and(|n| n.is_finite() && n.fract() == 0.0 && n >= 0.0 && n < count as f64)
    };
    let surface = project.get("surface").and_then(DslValue::as_str);
    let signal = project.get("signal").and_then(DslValue::as_str);
    let mode = project.get("mode").and_then(DslValue::as_str);
    let volume = project.get("volume").and_then(DslValue::as_f64);
    if !selected("source", "sources") || !selected("receiver", "receivers")
        || !surface.is_some_and(|s| semio_acoustic_simulation::BOUNDARIES.contains(&s))
        || !matches!(signal, Some("pulse" | "noise" | "speech"))
        || !matches!(mode, Some("room" | "direct" | "dry"))
        || !volume.is_some_and(|n| (0.0..=1.0).contains(&n))
        || !matches!(project.get("showPaths"), Some(DslValue::Bool(_))) { return Err(bad()); }
    Ok(scene)
}

fn decode_scene(text: &str) -> Result<(AcousticSnapshot, bool), Fault> {
    semio_s_artifact_stdio_contract::carrier::bounded_nesting(text.as_bytes(), b'"', Some(b'\\'), 16)
        .map_err(super::wire::invalid_scene)?;
    let value: DslValue = semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject)
        .map_err(|error| super::wire::invalid_scene(error.to_string()))?;
    let project = value.get("format").and_then(DslValue::as_str) == Some("semio-acoustic");
    let scene = project_scene(&value)?;
    let snapshot = AcousticSnapshot::from_value(DslValue::object([
        ("revision".into(), DslValue::uint(0)),
        ("scene".into(), scene.clone()),
    ])).map_err(|error| super::wire::invalid_scene(error.to_string()))?;
    Ok((snapshot, project))
}

/// 📥️ Converts a portable scene or Studio project to a new validated room document.
pub(super) fn import(text: &str) -> Result<String, Fault> {
    if text.len() > MAX_BYTES { return Err(super::wire::invalid_scene("Acoustic exchange exceeds 32 KiB.")); }
    Ok(decode_scene(text)?.0.print_dsl())
}

/// 📤️ Converts a validated room document to the Studio's portable scene JSON.
pub(super) fn export(text: &str) -> Result<String, Fault> {
    if text.len() > MAX_BYTES { return Err(super::wire::invalid_scene("Acoustic exchange exceeds 32 KiB.")); }
    let snapshot = AcousticSnapshot::parse_dsl(text).map_err(|error| super::wire::invalid_scene(error.to_string()))?;
    Ok(semio_framework_pack_json::to_json_string(&snapshot.scene))
}

/// 🚚️ Carries a portable Studio scene as a Semio room snapshot.
pub(super) struct AcousticSceneCarrier;

impl CarrierCodec for AcousticSceneCarrier {
    type Snapshot = AcousticSnapshot;
    const DIALECT: Dialect = Dialect { artifact_kind:"s.acoustic.room", standard:StandardId("1"), subset:SubsetId("*") };
    const CARRIER: Dialect = CARRIER_TEXT;
    const IMPORT_FIDELITY: IoFidelity = IoFidelity::Semantic;
    const EXPORT_FIDELITY: IoFidelity = IoFidelity::Semantic;
    const MAXIMUM_BYTES: usize = 256 * 1024;

    fn decode(bytes: &[u8]) -> Result<Carried<Self::Snapshot>, String> {
        if bytes.len() > Self::MAXIMUM_BYTES { return Err("Acoustic scene exceeds 256 KiB.".into()); }
        let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
        let (snapshot, project) = decode_scene(text).map_err(|error| error.message)?;
        let diagnostics = if project { vec![loss("acoustic.project.view-dropped", "Studio view selections are not part of the room artifact.")] } else { Vec::new() };
        Ok(Carried { value:snapshot, diagnostics })
    }

    fn encode(snapshot: &Self::Snapshot) -> Result<Carried<Vec<u8>>, String> {
        let scene = super::wire::decode_scene(&snapshot.scene)?;
        let errors = semio_acoustic_simulation::validate_scene(&scene);
        if !errors.is_empty() { return Err(errors.join("; ")); }
        let bytes = semio_framework_pack_json::to_json_string(&snapshot.scene).into_bytes();
        if bytes.len() > Self::MAXIMUM_BYTES { return Err("Acoustic scene exceeds 256 KiB.".into()); }
        let diagnostics = if snapshot.revision == 0 { Vec::new() } else { vec![loss("acoustic.scene.revision-dropped", "Portable scenes do not contain the room revision.")] };
        Ok(Carried { value:bytes, diagnostics })
    }
}

fn sniff(payload: &IoPayload) -> Confidence {
    match payload {
        IoPayload::Text(text) if text.len() <= AcousticSceneCarrier::MAXIMUM_BYTES && AcousticSceneCarrier::decode(text.as_bytes()).is_ok() => Confidence::High,
        _ => Confidence::None,
    }
}

/// 🛤️ Publishes the text carrier edges under the acoustic room dialect.
pub(super) fn entries() -> &'static [IoEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<IoEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| {
        let [mut import, export] = semio_s_artifact_stdio_contract::carrier::entries::<AcousticSceneCarrier>();
        import.sniff = Some(sniff);
        vec![import, export]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_fixture_round_trips_via_semio_room_text() {
        let fixture: DslValue = semio_framework_pack_json::from_json_str(include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/scene.fixture.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let scene = fixture.get("scene").unwrap();
        let input = semio_framework_pack_json::to_json_string(scene);
        let output = export(&import(&input).unwrap()).unwrap();
        let restored: DslValue = semio_framework_pack_json::from_json_str(&output, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert_eq!(super::super::room_codec::AcousticSnapshot::from_value(DslValue::object([("revision".into(), DslValue::uint(0)), ("scene".into(), restored)])).unwrap(), super::super::room_codec::AcousticSnapshot::from_value(DslValue::object([("revision".into(), DslValue::uint(0)), ("scene".into(), scene.clone())])).unwrap());
        assert!(import("{}").is_err());
        assert!(import(&" ".repeat(MAX_BYTES + 1)).is_err());
        assert!(import(&format!("{}0{}", "[".repeat(17), "]".repeat(17))).is_err());
        assert!(export("invalid document").is_err());
    }

    #[test]
    fn studio_project_requires_valid_view_fields() {
        let fixture: DslValue = semio_framework_pack_json::from_json_str(include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/scene.fixture.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let make_project = |receiver| DslValue::object([
            ("format".into(), DslValue::String("semio-acoustic".into())),
            ("version".into(), DslValue::uint(1)),
            ("project".into(), DslValue::object([
                ("scene".into(), fixture.get("scene").unwrap().clone()),
                ("source".into(), DslValue::uint(0)), ("receiver".into(), DslValue::uint(receiver)),
                ("surface".into(), DslValue::String("left".into())), ("signal".into(), DslValue::String("pulse".into())),
                ("mode".into(), DslValue::String("room".into())), ("volume".into(), DslValue::json_number(0.35)),
                ("showPaths".into(), DslValue::Bool(true)),
            ])),
        ]);
        assert!(import(&semio_framework_pack_json::to_json_string(&make_project(0))).is_ok());
        assert!(import(&semio_framework_pack_json::to_json_string(&make_project(1))).is_err());
    }

    #[test]
    fn carrier_preserves_scene_and_reports_revision_loss() {
        let fixture: DslValue = semio_framework_pack_json::from_json_str(include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/scene.fixture.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let text = semio_framework_pack_json::to_json_string(fixture.get("scene").unwrap());
        let mut snapshot = AcousticSceneCarrier::decode(text.as_bytes()).unwrap().value;
        snapshot.revision = 42;
        let written = AcousticSceneCarrier::encode(&snapshot).unwrap();
        assert_eq!(written.diagnostics.len(), 1);
        let restored = AcousticSceneCarrier::decode(&written.value).unwrap().value;
        assert_eq!(restored.revision, 0);
        snapshot.revision = 0;
        assert_eq!(restored, snapshot);
        let [import, _] = entries() else { panic!("expected a carrier pair") };
        assert!(matches!(import.sniff.unwrap()(&IoPayload::Text(text)), Confidence::High));
        assert!(matches!(import.sniff.unwrap()(&IoPayload::Text("{}".into())), Confidence::None));
    }
}
