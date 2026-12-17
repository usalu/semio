"""🔒 Stage one-shot retained input presentation against the sealed surface registry."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-live-presentation-witness-dec13"
parent = "wgpu-mounted-canvas-routed-retirement-and-input-seal-current-dec13"
parent_sha = "8b5becf305e0477527eb9b6f93ac2e480c766daf36f1a8a56fa119dc7b10a331"
packed = generated / (parent + ".zip")

def sha(data):
    return sha256(data).hexdigest()

def once(code, old, new):
    assert code.count(old) == 1, (old,code.count(old))
    return code.replace(old,new,1)

assert sha(packed.read_bytes()) == parent_sha
edits = {}
with ZipFile(packed) as source, ZipFile(generated / (parent + "-final-dependencies-peer.zip")) as capture:
    manifest = json.loads(source.read("stage.json"))
    guard = json.loads(capture.read("manifest.json"))
    assert not guard["guardFailures"]

    def read(suffix):
        path, = (p for p in manifest["bases"] if p.endswith(suffix))
        assert guard["effective"].get(path,{}).get("sha256") == manifest["bases"][path]
        data = source.read("tree/" + path)
        assert sha(data) == manifest["outputs"][path]
        return path,data.decode()

    path, code = read("🏁️ui-state-and-presented-input/🦀️.rs")
    code = once(code, """        self.windows.values().all(|window| {
            let input_matches = match window.sealed_input_candidate {
                Some(_) => window.input_candidate_matches(witness),
                None => true,
            };
            input_matches
        }) && self.sealed_visibility_candidate.as_ref().is_none_or(|candidate| candidate.witness == witness)""",
    """        let Some(visibility) = self.sealed_visibility_candidate.as_ref().filter(|candidate| candidate.witness == witness) else {
            return false;
        };
        visibility.surfaces.iter().enumerate().all(|(index, captured)| {
            match (captured, self.windows.token_at(index)) {
                (None, None) => true,
                (Some((captured_token, _)), Some(token)) if *captured_token == token => self.windows.get_token(token)
                    .is_some_and(|window| window.sealed_input_candidate.is_none() || window.input_candidate_matches(witness)),
                _ => false,
            }
        })""")
    edits[path] = code

    path, code = read("🖥️wgpu-display-conflicts-marketplace/🦀️.rs")
    edits[path] = code + """
/// 🎞️ Requires the live visibility witness before any platform callback.
#[test]
fn retained_presentation_consumes_its_visibility_witness() {
    let mut ui = semio_ui_wgpu_engine::testkit::UiFixture::new(semio_ui_locale::Locale::En);
    let mut calls = 0;
    let mut present = || { calls += 1; Ok::<(), ()>(()) };

    assert!(!ui.acknowledge_presented_input_after(81, &mut present).unwrap());
    assert!(ui.seal_presented_input_candidate(81, &[]));
    assert!(!ui.acknowledge_presented_input_after(80, &mut present).unwrap());
    assert!(ui.acknowledge_presented_input_after(81, &mut present).unwrap());
    assert!(!ui.acknowledge_presented_input_after(81, &mut present).unwrap());

    assert!(ui.seal_presented_input_candidate(82, &[]));
    assert!(ui.discard_presented_input_candidate(82));
    assert!(!ui.acknowledge_presented_input_after(82, &mut present).unwrap());

    assert!(ui.seal_presented_input_candidate(83, &[]));
    ui.set_viewport(FRAMEWORK_DISPLAY_WINDOWS_TAB_ID, 320.0, 240.0);
    assert!(!ui.acknowledge_presented_input_after(83, &mut present).unwrap());
    assert!(ui.discard_presented_input_candidate(83));

    assert!(ui.seal_presented_input_candidate(84, &[]));
    assert!(ui.acknowledge_presented_input_after(84, &mut present).unwrap());
    assert_eq!(calls, 2);
}
"""
    path, code = read("🍱️view-chrome/🖱️pointer-input/🦀️.rs")
    code = once(code, """        let epoch = self.input.next_presented_input_epoch.ok_or("presented input candidate generation exhausted")?;""",
    """        if self.input.presented_input_candidate.is_some() {
            return Err("presented input candidate is already sealed");
        }
        let epoch = self.input.next_presented_input_epoch.ok_or("presented input candidate generation exhausted")?;""")
    edits[path] = code

    path, code = read("🎯️presented-input-authority/🦀️.rs")
    code = once(code, """    let stale = PresentedInputCandidateWitness(first.0.saturating_add(1));
    assert!(!PanelsViewCtx::of(&mut shell).acknowledge_presented_input(&mut input, stale),""",
    """    let stale = PresentedInputCandidateWitness(first.0.saturating_add(1));
    assert!(ChromeViewCtx::of(&mut shell).seal_presented_input_candidate(&theme).is_err());
    assert!(shell.input.presented_input_candidate_matches(first));
    assert!(!PanelsViewCtx::of(&mut shell).acknowledge_presented_input(&mut input, stale),""")
    edits[path] = code

    final = {**manifest,"id":name,"parent":{"name":packed.name,"sha256":parent_sha}}
    final["outputs"] = {**manifest["outputs"],**{path:sha(code.encode()) for path,code in edits.items()}}
    result = generated / (name + ".zip")
    with ZipFile(result,"x") as archive:
        for record in source.namelist():
            if record == "stage.json":
                value = json.dumps(final,ensure_ascii=False,sort_keys=True).encode()
            elif record.removeprefix("tree/") in edits:
                value = edits[record.removeprefix("tree/")].encode()
            else:
                value = source.read(record)
            archive.writestr(ZipInfo(record),value,compress_type=ZIP_DEFLATED)
print(name,sha(result.read_bytes()),len(edits))
