//! 📐️ STEP AP214 text ↔ `semio/brep`; the file export itself is [`crate::CadSolidExportRun`].

use semio_plugin::{ArtifactDeserializer, ArtifactSerializer};
use semio_s_artifact_stdio_contract::part21::{parse_part21, write_part21};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use semio_s_artifact_stdio_semio_brep_export::serializers::artifacts::step::v_ap214::any::SemioBrepToStep;
use semio_s_artifact_stdio_semio_brep_import::deserializers::artifacts::step::v_ap214::any::SemioBrepFromStep;
use semio_s_artifact_stdio_step::StepSnapshot;

/// 🌉️ Real AP214 STEP text → `SemioBrepSnapshot`, via stdio's own Part-21 tokenizer + the genuine
/// `SemioBrepFromStep` entity-graph walk (never a re-implementation of either).
pub fn semio_brep_snapshot_from_step_text(text: &str) -> Option<SemioBrepSnapshot> {
    let document = parse_part21(text).ok()?;
    let step_snapshot = StepSnapshot::from_part21_document(&document);
    ::semio_framework_async::poll::resolve_ready(SemioBrepFromStep::deserialize(&step_snapshot)).ok()
}

/// 🌉️ Inverse of `semio_brep_snapshot_from_step_text` — real `SemioBrepToStep` serialize +
/// stdio's own Part-21 writer.
pub fn step_text_from_semio_brep_snapshot(brep: &SemioBrepSnapshot) -> Option<String> {
    let step_snapshot = ::semio_framework_async::poll::resolve_ready(SemioBrepToStep::serialize(brep)).ok()?;
    Some(write_part21(&step_snapshot.to_part21_document()))
}
