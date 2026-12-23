//! 🔁️ Round trips of the `presentation` subset through pptx: export, import, compare.

use crate::serializers::artifacts::pptx::v_ecma_376::any::{tests::sample_semio, SemioPresentationToPptx};
use semio_plugin::{ArtifactDeserializer, ArtifactSerializer};
use semio_s_artifact_stdio_semio_presentation_import::deserializers::artifacts::pptx::v_ecma_376::any::SemioPresentationFromPptx;

#[semio_framework_async_macros::async_test]
async fn pptx_round_trip_keeps_the_deck() {
    let deck = sample_semio();
    let pptx = ::semio_framework_async::poll::resolve_ready(SemioPresentationToPptx::serialize(&deck)).expect("serialize");
    let back = ::semio_framework_async::poll::resolve_ready(SemioPresentationFromPptx::deserialize(&pptx)).expect("deserialize");
    assert_eq!(back, deck);
}
