//! 🎧️ Revision-bound native playback of the modeled room response.

use super::room_codec::AcousticSnapshot;
use semio_acoustic_simulation::impulse::{ImpulseCursor, ImpulseOptions};
use semio_framework_value::retirement::RetireOwned;
use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactory, ToolJobFactoryError};
use semio_framework_job::Operation;
use semio_plugin::app::{MediaKind, MediaWindowKit};
use semio_s_artifact_stdio_contract::{media_transport_resource, media_transport_view};
use semio_plugin::{
    AppIo, ArtifactApp, ArtifactOwnedToolJobFactory, ArtifactPresentation, ArtifactReservedToolJob,
    ArtifactToolPublicationContract, ArtifactToolPublicationLane, ArtifactView, BuiltNode, Fault, Locale,
    LocalizedLabel, MediaClass, MediaForm, MediaPortDirection, MediaPortSpec, MediaType, PortMultiplicity,
    UiAssemblyResult,
};
use semio_s_artifact_stdio_contract::media_export::{
    IncrementalMediaAdvance, IncrementalMediaExportJob, IncrementalMediaExportSpec, PLAYBACK_CONTRACT,
    PLAYBACK_MEDIA_TYPE, PLAYBACK_PORT_ID, PLAYBACK_TOOL_ID,
};
use std::marker::PhantomData;
use std::sync::Arc;

const DURATION_SECONDS: u64 = 2;
const FRAMES_PER_TURN: usize = 512;
const MIME: &str = "audio/wav";
const CONTROLLER: &str = "s.acoustic.room@1/*#editor";

/// 🌊️ Binds the generated WAV to the standard artifact playback output.
pub(super) fn app_io() -> AppIo {
    AppIo {
        artifact_schema: "acoustic.room".into(),
        artifact_media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value },
        ports: vec![MediaPortSpec {
            id: PLAYBACK_PORT_ID.into(),
            label: LocalizedLabel::native("Headphone preview", "Kopfhörervorschau"),
            direction: MediaPortDirection::Out,
            media_type: PLAYBACK_MEDIA_TYPE,
            kind_id: Some("s.stdio.wav".into()),
            required: false,
            multiplicity: PortMultiplicity::Many,
        }],
        export_formats: Vec::new(),
        import_formats: Vec::new(),
        artifact: ArtifactPresentation {
            id: "acoustic.room".into(), name: "Acoustic Room".into(), dimension: "data".into(), component_kind: "acoustic".into(),
        },
    }
}

/// 🔈️ Builds a transport using the current document's publication authority.
pub(super) fn render(doc: &ArtifactView<'_, AcousticSnapshot>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    MediaWindowKit::render(&media_transport_view(
        DURATION_SECONDS as f64,
        MediaKind::Audio,
        MIME,
        170.0,
        locale,
        media_transport_resource(doc, CONTROLLER),
        None,
    ))
}

#[derive(Default)]
pub(super) struct WavCursor(Option<ImpulseCursor>);

const _: () = assert!(!std::mem::needs_drop::<WavCursor>());

impl RetireOwned for WavCursor {
    type RetirementCursor = <() as RetireOwned>::RetirementCursor;

    fn retirement_seed(self) -> Self::RetirementCursor { ().retirement_seed() }
    fn retirement_cold_bytes(&self) -> Option<usize> { Some(0) }
    fn controlled_retirement_supported() -> bool { <() as RetireOwned>::controlled_retirement_supported() }
}

pub(super) struct AcousticPlayback;
impl IncrementalMediaExportSpec for AcousticPlayback {
    type Snapshot = AcousticSnapshot;
    type Cursor = WavCursor;
    const DOCUMENT_SCHEMA: &'static str = "acoustic.room";
    const MEDIA_SCHEMA: &'static str = "stdio.wav";
    const MIME_TYPE: &'static str = MIME;
    const PAYLOAD_SCHEMA: &'static str = "acoustic.playback-export.v1";
    const STAGE: &'static str = "render-acoustic-impulse";
    const KIND_ID: &'static str = "s.stdio.wav";
    const ARTIFACT_ID: &'static str = "acoustic.room";
    const ARTIFACT_NAME: &'static str = "Acoustic Room";
    const COMPONENT_KIND: &'static str = "acoustic";

    fn cursor(_: &AcousticSnapshot) -> WavCursor { WavCursor::default() }

    fn advance(cursor: &mut WavCursor, snapshot: &AcousticSnapshot, maximum_bytes: usize) -> Result<IncrementalMediaAdvance, Fault> {
        if maximum_bytes == 0 { return Ok(IncrementalMediaAdvance::Progress); }
        if cursor.0.is_none() {
            let scene = super::wire::decode_scene(&snapshot.scene).map_err(super::wire::invalid_scene)?;
            let source = scene.sources.first().ok_or_else(|| super::wire::invalid_scene("The room has no source."))?;
            let listener = scene.receivers.first().ok_or_else(|| super::wire::invalid_scene("The room has no listener."))?;
            let options = ImpulseOptions { duration_seconds: DURATION_SECONDS as f64, include_late: true };
            cursor.0 = Some(ImpulseCursor::new(&scene, &source.id, &listener.id, &options)
                .map_err(|errors| super::wire::invalid_scene(errors.join("; ")))?);
            return Ok(IncrementalMediaAdvance::Progress);
        }
        let cursor = cursor.0.as_mut().ok_or_else(|| Fault::from("acoustic.impulse-cursor-missing"))?;
        let page = cursor.step(FRAMES_PER_TURN, maximum_bytes).map_err(super::wire::invalid_scene)?;
        if !page.bytes.is_empty() { return Ok(IncrementalMediaAdvance::Chunk(page.bytes)); }
        if page.finished { return Ok(IncrementalMediaAdvance::Complete); }
        Ok(IncrementalMediaAdvance::Progress)
    }
}

pub(super) type PlaybackJob = IncrementalMediaExportJob<AcousticPlayback>;

pub(super) struct PlaybackFactory<A: ArtifactApp<Snapshot = AcousticSnapshot>> {
    keys: [ToolFactoryKey; 1],
    owner: PhantomData<fn() -> A>,
}

impl<A: ArtifactApp<Snapshot = AcousticSnapshot>> PlaybackFactory<A> {
    pub(super) fn new(controller: &str) -> Self {
        Self { keys: [ToolFactoryKey::new(controller, PLAYBACK_TOOL_ID)], owner: PhantomData }
    }
}

impl<A: ArtifactApp<Snapshot = AcousticSnapshot>> ToolJobFactory for PlaybackFactory<A> {
    type Payload = ArtifactReservedToolJob;
    type Job = ArtifactReservedToolJob;

    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { AcousticPlayback::PAYLOAD_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { PLAYBACK_CONTRACT }

    semio_plugin::retained_command::reserved_tool_job_factory_admission!();
}

impl<A: ArtifactApp<Snapshot = AcousticSnapshot>> ArtifactOwnedToolJobFactory for PlaybackFactory<A> {
    type Owner = A;
    const TOOL_IDS: &'static [&'static str] = &[PLAYBACK_TOOL_ID];
    const DOCUMENT_SCHEMA: &'static str = AcousticPlayback::DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] =
        &[ArtifactToolPublicationContract { tool_id: PLAYBACK_TOOL_ID, lanes: &[ArtifactToolPublicationLane::HostOnly] }];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playback_source_emits_bounded_pages_from_its_snapshot() {
        let snapshot = AcousticSnapshot::default();
        let mut cursor = AcousticPlayback::cursor(&snapshot);
        assert!(matches!(AcousticPlayback::advance(&mut cursor, &snapshot, 1024).unwrap(), IncrementalMediaAdvance::Progress));
        let mut bytes = Vec::new();
        let mut complete = false;
        let mut checkpoints = 0;
        for _ in 0..512 {
            match AcousticPlayback::advance(&mut cursor, &snapshot, 1024).unwrap() {
                IncrementalMediaAdvance::Chunk(page) => {
                    assert!(!page.is_empty() && page.len() <= 1024);
                    bytes.extend(page);
                }
                IncrementalMediaAdvance::Complete => { complete = true; break; }
                IncrementalMediaAdvance::Progress => checkpoints += 1
            }
        }
        assert!(complete);
        assert!(checkpoints > 1);
        assert_eq!(&bytes[..4], b"RIFF");
        assert_eq!(bytes.len(), 44 + DURATION_SECONDS as usize * 24_000 * 4);
    }
}
