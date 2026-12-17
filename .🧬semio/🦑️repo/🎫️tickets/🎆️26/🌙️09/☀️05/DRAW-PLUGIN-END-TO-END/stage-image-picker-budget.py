from pathlib import Path
from difflib import unified_diff

root = Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
ticket = Path(__file__).parent
patch = []

def edit(path, replacements):
    before = path.read_text()
    after = before
    for old, new in replacements:
        if after.count(old) != 1:
            raise ValueError(f"{path}: expected one anchor: {old[:100]!r}")
        after = after.replace(old, new, 1)
    patch.extend(unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True), fromfile=f"a/{path}", tofile=f"b/{path}"))

bounded = root / "🧾️bounded-commands/🦀️.rs"
source = bounded.read_text()
factory = source[source.index("pub struct DrawingBoundedCommandJobFactory {"):source.index("/// 🏗️ The bounded half")]
new_factory = factory.replace("DrawingBoundedCommandJobFactory", "DrawingAddLayerCommandJobFactory").replace("DRAWING_BOUNDED_TOOL_IDS", "DRAWING_ADD_LAYER_TOOL_IDS").replace("DRAWING_BOUNDED_PUBLICATION_CONTRACTS", "DRAWING_ADD_LAYER_PUBLICATION_CONTRACTS").replace("drawing_bounded_contract()", "drawing_add_layer_contract()")
edit(bounded, [
 ("    \"addLayer\",\n", ""),
 ("pub(super) const DRAWING_CLIPBOARD_RESERVED_IDS", "pub const DRAWING_ADD_LAYER_TOOL_IDS: &[&str] = &[\"addLayer\"];\n\npub(super) const DRAWING_CLIPBOARD_RESERVED_IDS"),
 ("    semio_plugin::ArtifactToolPublicationContract { tool_id: \"addLayer\", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },\n", ""),
 ("fn drawing_bounded_contract()", "const DRAWING_ADD_LAYER_PUBLICATION_CONTRACTS: &[semio_plugin::ArtifactToolPublicationContract] = &[semio_plugin::ArtifactToolPublicationContract { tool_id: \"addLayer\", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] }];\n\nfn drawing_add_layer_contract() -> semio_framework::ToolExecutionContract {\n    semio_framework::ToolExecutionContract::bounded_first_step(DRAWING_BOUNDED_RAW_BYTES, DRAWING_BOUNDED_WORK_ITEMS, 2048, 262_144, 7_500)\n}\n\nfn drawing_bounded_contract()"),
 ("if !DRAWING_BOUNDED_TOOL_IDS.contains(&command.command_id()) {", "if !DRAWING_BOUNDED_TOOL_IDS.contains(&command.command_id()) && !DRAWING_ADD_LAYER_TOOL_IDS.contains(&command.command_id()) {"),
 ("/// 🏗️ The bounded half", new_factory + "/// 🏗️ The bounded half"),
])
play = root / "🖥️play-app/🦀️.rs"
edit(play, [
 ("registry.register(DrawingBoundedCommandJobFactory::new(&controller))?;", "registry.register(DrawingBoundedCommandJobFactory::new(&controller))?;\n        registry.register(DrawingAddLayerCommandJobFactory::new(&controller))?;"),
 ("if DRAWING_BOUNDED_TOOL_IDS.contains(&tool_id) {return drawing_bounded_tool_job(request, output, cx);}", "if DRAWING_BOUNDED_TOOL_IDS.contains(&tool_id) || DRAWING_ADD_LAYER_TOOL_IDS.contains(&tool_id) {return drawing_bounded_tool_job(request, output, cx);}"),
])
proofs = root / "🔏️proof-catalogs/🦀️.rs"
proof = proofs.read_text()
start = proof.index("struct DrawingBoundedProofs;")
end = proof.index("pub(super) fn drawing_bounded_proofs()")
piece = proof[start:end]
new_proof = piece.replace("DrawingBoundedProofs", "DrawingAddLayerProofs").replace("DrawingBoundedCommandJobFactory", "DrawingAddLayerCommandJobFactory").replace("semio_framework::ToolExecutionContract::bounded_first_step(65_536, 4_096, 1, 262_144, 7_500)", "semio_framework::ToolExecutionContract::bounded_first_step(65_536, 4_096, 2048, 262_144, 7_500)")
a = new_proof.index("        tools: [")
b = new_proof.index("\n    }", a)
new_proof = new_proof[:a] + "        tools: [\"addLayer\"]" + new_proof[b:]
edit(proofs, [
 ("use super::{DrawingBoundedCommandJobFactory,", "use super::{DrawingAddLayerCommandJobFactory, DrawingBoundedCommandJobFactory,"),
 ("            \"addLayer\", \"dropLayerKind\",", "            \"dropLayerKind\","),
 ("pub(super) fn drawing_bounded_proofs()", new_proof + "pub(super) fn drawing_bounded_proofs()"),
 (".chain(DrawingBoundedProofs::bounded_first_step_tool_proofs())", ".chain(DrawingBoundedProofs::bounded_first_step_tool_proofs())\n        .chain(DrawingAddLayerProofs::bounded_first_step_tool_proofs())"),
])
laws = root / "🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs"
edit(laws, [
 ("async fn retained_route_dispositions_are_exact_and_exhaustive() {", "async fn retained_route_dispositions_are_exact_and_exhaustive() {\n    use semio_s_artifact_draw_drawing_editor::{DrawingAddLayerCommandJobFactory, DRAWING_ADD_LAYER_TOOL_IDS};"),
 (".chain(DRAWING_BOUNDED_TOOL_IDS).chain(DRAWING_PATH_TOOL_IDS)", ".chain(DRAWING_BOUNDED_TOOL_IDS).chain(DRAWING_ADD_LAYER_TOOL_IDS).chain(DRAWING_PATH_TOOL_IDS)"),
 (".chain(DrawingBoundedCommandJobFactory::PUBLICATION_CONTRACTS).chain(DrawingPathCommandJobFactory::PUBLICATION_CONTRACTS)", ".chain(DrawingBoundedCommandJobFactory::PUBLICATION_CONTRACTS).chain(DrawingAddLayerCommandJobFactory::PUBLICATION_CONTRACTS).chain(DrawingPathCommandJobFactory::PUBLICATION_CONTRACTS)"),
])
(ticket / "image-picker-isolated-factory-candidate.patch").write_text("".join(patch))
