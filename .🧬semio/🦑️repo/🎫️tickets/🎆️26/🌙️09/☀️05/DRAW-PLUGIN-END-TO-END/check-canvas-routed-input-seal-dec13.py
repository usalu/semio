"""🔍 Check the composed seal against source identity changes using the exact Rust predicate."""
import os
from pathlib import Path
import shutil
import subprocess
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-routed-retirement-and-input-seal-current-dec13"
with ZipFile(generated / (name+".zip")) as z:
    names = z.namelist()
    def read(suffix):
        path, = (path for path in names if path.endswith(suffix))
        return z.read(path).decode()
    source = read("📍️window-and-tooltips/🦀️.rs")
    structs = source[source.index("#[derive(Clone, Copy, PartialEq, Eq)]\nstruct UiCandidateFingerprint"):source.index("//#region 🔖️UiWindow")]
    methods = source[source.index("    fn input_candidate_fingerprint("):source.index("    /// 🚨️",source.index("    fn input_candidate_fingerprint("))]
    engine = read("🏁️ui-state-and-presented-input/🦀️.rs")
    start = engine.index("pub fn acknowledge_presented_input_after_checked")
    assert engine.index("!self.presented_input_candidate_matches(witness)",start) < engine.index("present(context)?;",start)
    assert "window.seal_input_candidate(witness);" in engine
    assert "window.sealed_input_candidate.is_some_and(|sealed| sealed.witness == witness)" in engine
    assert "frame.discarding = true;" in read("🖥️frame-into-step-and-frame/🦀️.rs")

cases = {
    "stable": ("",1),
    "resize": ("win.viewport=(640.0,480.0); win.viewport_revision+=1; win.layout_generation+=1;",0),
    "resize_restore": ("win.viewport_revision+=2; win.layout_generation+=2;",0),
    "different_tree": ("win.tree.incarnation=Some(27);",0),
    "new_layout": ("win.tree.epoch+=1;",0),
    "new_document": ("win.revision+=1;",0),
    "new_theme": ("win.theme_revision+=1;",0),
    "new_surface": ("win.accessibility_generation+=1;",0),
    "resource_hold": ("win.scene_resource_visibility_hold=true;",0),
    "interaction": ("win.presented_interaction_epoch+=1;",0),
    "closed": ("win.closing=Some(());",0),
}
fixture = []
for case,(mutation, expected) in cases.items():
    fixture.append(f'{{let mut win=baseline(); win.seal_input_candidate(7); {mutation} assert_eq!(win.input_candidate_matches(7),{str(bool(expected)).lower()},"{case}"); assert!(!win.input_candidate_matches(8));}}')
code = """
#[derive(Default)] struct Tree {incarnation:Option<u64>,epoch:u64}
impl Tree {
 fn incarnation(&self)->Option<u64>{self.incarnation}
 fn layout_publication_epoch(&self)->u64{self.epoch}
}
#[derive(Default)] struct UiWindow {
 candidate_base_interaction_epoch:u64,presented_interaction_epoch:u64,revision:u64,theme_revision:u64,
 viewport_revision:u64,viewport:(f32,f32),layout_generation:u64,accessibility_generation:u64,tree:Tree,
 candidate_ready:bool,scene_resource_visibility_hold:bool,candidate_reconciled:bool,candidate_retirements_resolved:bool,
 candidate_resource_marker:bool,candidate_scene_resource_lane:bool,
 closing:Option<()>,sealed_input_candidate:Option<UiSealedInputCandidate>,
}
fn baseline()->UiWindow {
 UiWindow{viewport:(1024.0,768.0),candidate_ready:true,tree:Tree{incarnation:Some(1),epoch:1},..Default::default()}
}
""" + structs + "\nimpl UiWindow {\n" + methods + "\n}\nfn main(){\n" + "\n".join(fixture) + "\n}"
rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
binary = generated / ("canvas-routed-input-seal-check" + (".exe" if os.name == "nt" else ""))
try:
    subprocess.run([rustc,"--edition=2021","-o",str(binary),"-"],input=code,text=True,check=True)
    subprocess.run([str(binary)],check=True)
finally:
    binary.unlink(missing_ok=True)

rust_sources = [path for path in names if path.endswith(".rs")]
with ZipFile(generated / (name + ".zip")) as z:
    for path in rust_sources:
        result = subprocess.run([rustc,"--edition=2021","--crate-type=lib","-Zunpretty=ast-tree","-"],
                                input=z.read(path),stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,
                                env={**os.environ,"RUSTC_BOOTSTRAP":"1"})
        assert result.returncode == 0,(path,result.stderr.decode())
print(f"{len(cases)} Rust seal vectors matched, {len(rust_sources)} Rust sources parsed")
