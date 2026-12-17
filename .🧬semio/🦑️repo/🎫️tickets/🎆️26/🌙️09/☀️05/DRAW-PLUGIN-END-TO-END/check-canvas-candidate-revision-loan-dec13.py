"""🎟️ Exercise the staged candidate-revision transport and admission gate."""
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile
import subprocess

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
path = generated / "wgpu-canvas-candidate-revision-loan-dec13.zip"
assert sha256(path.read_bytes()).hexdigest() == "4f6b535ec97cf8f6bc15aad099d6c077391fa6a29640540926cc095f0458ba79"
with ZipFile(path) as stage:
    consumer = stage.read(next(p for p in stage.namelist() if p.endswith("📄️retained-document-consumer/🦀️.rs"))).decode()
    interaction = stage.read(next(p for p in stage.namelist() if p.endswith("🖱️scene-interaction/🦀️.rs"))).decode()
assert "let candidate_document_generation = engine.candidate_tree_revision(window_id);" in consumer
assert "let mut scene_host = FrameworkSceneHost {\n                    candidate_document_generation," in consumer
assert "self.window_generation, self.candidate_document_generation, self.original_step" in interaction
anchor = "/// 🧭 Admits a managed scene before its retained painter may run."
gate = anchor + interaction.split(anchor, 1)[1].split("\nimpl semio_ui_wgpu_hosting::scene_slots::SceneHost", 1)[0]
fixture = (ticket / "test-canvas-prepaint-original-loan-dec13.py").read_text()
definitions = fixture[fixture.index('stub=r"""'):fixture.index('h=g/"')]
data = {}
exec(definitions, data)
stub = data["stub"].replace("window_generation:u64,cx:", "window_generation:u64,candidate_document_generation:u64,cx:")
tests = data["tests"].replace("_:&str,_:u64,cx:", "_:&str,_:u64,revision:u64,cx:")
tests = tests.replace(',"w",1,&mut ', ',"w",1,Some(55),&mut ')
tests = tests.replace("self.seen.lock().unwrap().push(cx as *mut _ as usize);",
                      "assert_eq!(revision,55);self.seen.lock().unwrap().push(cx as *mut _ as usize);")
tests += """
#[test]
fn managed_slot_without_candidate_revision_does_not_run_or_install() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let mut producer = Some(Box::new(Producer { managed: true, mode: 1, seen: seen.clone(), progress: 0 })
                            as Box<dyn UiDocumentProducerRetirement>);
    let mut output = SceneFrameOutput::default();
    let mut cursor = scene_slots::ScenePaintCursor::default();
    assert_eq!(prepare_mounted_scene_slot(&mut producer, &slot(), &mut output, &mut cursor, "w", 1, None, &mut context()), Some(ScenePaintStep::Fault));
    assert!(seen.lock().unwrap().is_empty());
    assert!(output.effect.is_none());
    assert_eq!(cursor.progress, 0);
}
"""
with TemporaryDirectory(prefix="cr-", dir=generated) as scratch:
    binary = Path(scratch) / "tests"
    subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","--cap-lints=allow","--test",
                    "-", "-o", str(binary)], input=stub + gate + tests, text=True, check=True)
    subprocess.run([str(binary)], check=True)
