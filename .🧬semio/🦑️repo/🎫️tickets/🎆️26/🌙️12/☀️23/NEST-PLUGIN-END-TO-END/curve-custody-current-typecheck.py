"""🔎 Verify real Curve intake/run check inputs without starting a compiler."""
import json
from pathlib import Path

root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d")
run = root / "🔨️modules/⏯️run"
intake = root / "🔨️modules/📥️curve-intake"
seed = intake / "📥️curve-seed"
checks = {
    run / "🦀️.rs": ("pub mod nest;", "pub mod curve_receiver;", "pub mod curve_receiver_close;", "pub mod curve_recipient;", "pub mod curve_fill_source;", "pub use semio_s_artifact_nest_2d_v1::*;"),
    intake / "🦀️.rs": ("📥️curve-seed/🦀️.rs", "pub mod curve_seed;"),
    seed / "🦀️.rs": ("pub fn capture_context_original", "pub fn admit_context_original", "pub fn admit_warm_source_original", "semio_plugin::retained_command::ArtifactCommandSnapshotRead", "semio_s_artifact_nest_2d_run::curve_fill_source::CapturedCurveFillSource", "🧪️tests/🦀️.rs"),
    run / "📏️curve-fill-source.rs": ("#[derive(semio_framework_value::RetireOwned)]", "pub struct CapturedCurveFillSource", "🧪️tests/🧬️captured-curve-warm.rs"),
    run / "🧭️curve-receiver.rs": ("pub struct CurveLinearReceiver", "pub fn identity(&self)"),
    seed / "🧪️tests/🦀️.rs": ("include_str!(\"fixture.json\")", "fn scoped_projection_funds_each_frontier_and_gates_the_output"),
    run / "🧪️tests/🧬️captured-curve-warm.rs": ("captured-curve-warm.json", "curve-source-close.json", "fn typed_capture_is_fenced_and_warm_preparation_preserves_rows"),
}
for path, tokens in checks.items():
    text = path.read_text()
    for token in tokens:
        assert token in text, (str(path), token)

manifests = {
    run / "📦️packages/🦀️rust/Cargo.toml": ("name = \"semio-s-artifact-nest-2d-run\"", "semio-framework-job", "semio-framework-value", "semio-plugin", "semio-s-artifact-nest-2d-v1"),
    intake / "📦️packages/🦀️rust/Cargo.toml": ("name = \"semio-s-artifact-nest-2d-curve-intake\"", "semio-s-artifact-nest-2d-run", "semio-framework-job", "semio-framework-value", "semio-plugin", "serde_json"),
    root / "Cargo.toml": ("🔨️modules/⏯️run/📦️packages/🦀️rust", "🔨️modules/📥️curve-intake/📦️packages/🦀️rust"),
    root / "Cargo.lock": ("name = \"semio-s-artifact-nest-2d-run\"", "name = \"semio-s-artifact-nest-2d-curve-intake\""),
}
for path, tokens in manifests.items():
    text = path.read_text()
    for token in tokens:
        assert token in text, (str(path), token)

shared = {
    Path("🧰️framework/🔨️modules/⏯️tool-run/📨️payload/🌊️stream/🦀️.rs"): ("pub fn same_source",),
    Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/📸️projection/📖️json-payload.rs"): ("pub fn payload(&self)", "pub fn publication(&self)"),
    Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔗️read/🦀️.rs"): ("pub struct ArtifactCommandSnapshotRead", "pub fn validate_current"),
    Path("🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/🦀️.rs"): ("struct ArcLease", "RetireOwned for ArcLease"),
}
for path, tokens in shared.items():
    text = path.read_text()
    for token in tokens:
        assert token in text, (str(path), token)

fixtures = [
    seed / "🧪️tests/fixture.json",
    seed / "🧪️tests/frame-binding.json",
    seed / "🧪️tests/frame-binding.schema.json",
    seed / "🧪️tests/warm-source.json",
    seed / "🧪️tests/warm-source.schema.json",
    run / "🧪️tests/🧫️fixtures/captured-curve-warm.json",
    run / "🧪️tests/🧫️fixtures/curve-source-close.json",
    run / "🧪️tests/🧫️fixtures/curve-source-close.schema.json",
]
for path in fixtures:
    json.loads(path.read_text())
print(f"Read-only preflight: {len(checks)} real source/test owners, {len(manifests)} manifests/lock inputs, {len(shared)} shared authorities and {len(fixtures)} JSON fixtures present.")
print("Run crate tests consume captured-curve-warm.json and curve-source-close.json; intake crate tests consume fixture.json. Frame-binding and warm-source cases require the separate original-caller witness and are not exercised by cargo check.")
print("No compiler was invoked. Next: brokered cargo check --tests --locked for semio-s-artifact-nest-2d-run and semio-s-artifact-nest-2d-curve-intake on wasm32-wasip2.")
