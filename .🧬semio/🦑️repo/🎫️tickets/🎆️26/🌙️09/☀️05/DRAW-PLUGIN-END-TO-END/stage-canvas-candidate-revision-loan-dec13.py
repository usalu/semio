"""🎟️ Thread the exact candidate revision to the mounted Canvas producer."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json
import subprocess

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-canvas-candidate-revision-loan-dec13"
parent = "wgpu-mounted-canvas-presentation-peer-dec13"
checksum = "26b45ffb03be1edfce9229603f34493d01b6fc1d4dfb32b111fb9d7196cd84cf"
archive = generated / (parent + ".zip")
assert sha256(archive.read_bytes()).hexdigest() == checksum

def replace_once(text, old, new):
    assert text.count(old) == 1, old[:150]
    return text.replace(old, new, 1)

with ZipFile(archive) as base:
    manifest = json.loads(base.read("stage.json"))
    consumer, = (p for p in manifest["bases"] if p.endswith("📄️retained-document-consumer/🦀️.rs"))
    interaction, = (p for p in manifest["bases"] if p.endswith("🖱️scene-interaction/🦀️.rs"))
    before = {p: base.read("tree/" + p).decode() for p in (consumer, interaction)}
    assert all(sha256(text.encode()).hexdigest() == manifest["outputs"][p] for p, text in before.items())

document = replace_once(before[consumer],
    "window_id: &str, window_generation: u64, cx: &mut semio_framework_job::StepContext<'_>) -> Result<UiDocumentProducerStep",
    "window_id: &str, window_generation: u64, candidate_document_generation: u64, cx: &mut semio_framework_job::StepContext<'_>) -> Result<UiDocumentProducerStep")
document = replace_once(document,
    "                let mut scene_host = FrameworkSceneHost {",
    "                let candidate_document_generation = engine.candidate_tree_revision(window_id);\n                let mut scene_host = FrameworkSceneHost {\n                    candidate_document_generation,")

host = replace_once(before[interaction],
    "    pub document_generation: u64,\n    pub window_generation: u64,",
    "    pub document_generation: u64,\n    pub candidate_document_generation: Option<u64>,\n    pub window_generation: u64,")
host = replace_once(host,
    "    window_generation: u64,\n    cx: &mut semio_framework_job::StepContext<'_>,\n) -> Option<semio_ui_wgpu_hosting::scene_slots::ScenePaintStep>",
    "    window_generation: u64,\n    candidate_document_generation: Option<u64>,\n    cx: &mut semio_framework_job::StepContext<'_>,\n) -> Option<semio_ui_wgpu_hosting::scene_slots::ScenePaintStep>")
host = replace_once(host,
    "    let before = producer.progress_witness();\n    let step = match producer.prepare_original_step(slot, output, window_id, window_generation, cx) {",
    "    let Some(candidate_document_generation) = candidate_document_generation else { return Some(ScenePaintStep::Fault); };\n    let before = producer.progress_witness();\n    let step = match producer.prepare_original_step(slot, output, window_id, window_generation, candidate_document_generation, cx) {")
host = replace_once(host,
    "prepare_mounted_scene_slot(self.producer, slot, output, cursor, self.window_id, self.window_generation, self.original_step)",
    "prepare_mounted_scene_slot(self.producer, slot, output, cursor, self.window_id, self.window_generation, self.candidate_document_generation, self.original_step)")
outputs = {consumer: document, interaction: host}
entries = {"tree/" + path: body.encode() for path, body in outputs.items()}
index = dict(version=1, id=name, lane="agent",
             parent=dict(name=parent + ".zip", sha256=checksum),
             bases={p: manifest["bases"][p] for p in outputs},
             dependencies={p: manifest["outputs"][p] for p in outputs},
             requires=["concrete original-source producer installed on the retained cursor"])
entries["stage.json"] = json.dumps(index, ensure_ascii=False, sort_keys=True).encode()
parse = "\n".join(f"mod source_{k} {{\n{text}\n}}" for k, text in enumerate(outputs.values()))
subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2024", "-Zparse-crate-root-only", "-"],
               input=parse, text=True, check=True)
result = generated / (name + ".zip")
with ZipFile(result, "w") as stage:
    for key, data in sorted(entries.items()):
        stage.writestr(ZipInfo(key), data, compress_type=ZIP_DEFLATED)
with ZipFile(result) as stage:
    assert stage.testzip() is None
print(name, sha256(result.read_bytes()).hexdigest(), len(outputs))
