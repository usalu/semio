"""♻️ Stage bounded retirement in the routed frame that owns the abandoned draw buffer."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-routed-frame-retirement-dec13"
parent = "wgpu-mounted-canvas-managed-grant-liveness-dec13"
expected = "6ec915465276fd3a16d304d2dce2f22ab0268ee104086f055db5dc42225ce9ce"
packed = generated / (parent + ".zip")

def sha(data):
    return sha256(data).hexdigest()

def once(code, old, new):
    assert code.count(old) == 1, (old,code.count(old))
    return code.replace(old,new,1)

assert sha(packed.read_bytes()) == expected
edits = {}
with ZipFile(packed) as source, ZipFile(generated / (parent + "-final-peer.zip")) as capture:
    manifest = json.loads(source.read("stage.json"))
    guard = json.loads(capture.read("manifest.json"))
    assert not guard["guardFailures"]

    def read(suffix):
        path, = (p for p in manifest["bases"] if p.endswith(suffix))
        assert guard["effective"].get(path,{}).get("sha256") == manifest["bases"][path]
        data = source.read("tree/" + path)
        assert sha(data) == manifest["outputs"][path]
        return path,data.decode()

    path, code = read("🚶️retained-paint-walk-and-hits/🦀️.rs")
    code = once(code, "    pub append_token: Option<semio_ui_draw_contract::RetainedAppendToken>,",
                      "    pub append_token: Option<semio_ui_draw_contract::RetainedAppendToken>,\n    pub discarding: bool,")
    edits[path] = code

    path, code = read("🎞️frame-step/🦀️.rs")
    code = once(code, "                append_token: None,", "                append_token: None,\n                discarding: false,")
    edits[path] = code

    path, code = read("🖥️frame-into-step-and-frame/🦀️.rs")
    code = once(code, "    frame.owner == owner", "    !frame.discarding && frame.owner == owner")
    code = once(code, "                append_token: None,", "                append_token: None,\n                discarding: false,")
    code = once(code, "\n// #region engine", """
/// ♻️ Returns a routed frame only after its append, scene owners and private draw are terminal.
fn retire_unpublished_routed_frame(
    frame: &mut RetainedPaintFrame, target: &mut DrawList,
    grant: semio_framework_job::RetainedCloneGrant, progress: &mut semio_framework_job::RetainedCloneProgress,
) -> UiFrameStep {
    use semio_ui_draw_contract::RetainedAppendStep;
    if let Some(token) = frame.append_token {
        if target.active_retained_append_token() != Some(token) {
            frame.append_token = None;
            frame.note_progress();
            return UiFrameStep::Pending;
        }
        let Ok(demand) = target.next_retained_append_cancel_demand(token) else {
            frame.fault_site = Some("discard-append-demand");
            return UiFrameStep::Fault;
        };
        if !append_admitted(grant, demand) { return UiFrameStep::Pending; }
        let (result, receipt) = target.cancel_retained_append_step(token);
        *progress = receipt;
        match result {
            Ok(RetainedAppendStep::Complete) => frame.append_token = None,
            Ok(RetainedAppendStep::Pending) => {}
            Err(_) => {
                frame.fault_site = Some("discard-append");
                return UiFrameStep::Fault;
            }
        }
        frame.note_progress();
        return UiFrameStep::Pending;
    }
    if retire_scene_output(frame, grant, progress) { return UiFrameStep::Pending; }
    frame.node_paint.cancel_draw_route(&mut frame.candidate);
    if !frame.node_sync.close_step() {
        frame.note_progress();
        return UiFrameStep::Pending;
    }
    match frame.candidate.retire_step_checked() {
        Ok(true) => UiFrameStep::Ready,
        Ok(false) => {
            frame.note_progress();
            UiFrameStep::Pending
        }
        Err(_) => {
            frame.fault_site = Some("discard-draw");
            UiFrameStep::Fault
        }
    }
}

// #region engine""")
    start = code.index("        let fresh = window.paint_frame.as_ref().is_some_and(|frame|\n")
    end = code.index("        if matches!(frame.phase, RetainedPaintPhase::Fault) {",start)
    assert code[start:end].count("window.retiring_draw = Some(frame.candidate);") == 2
    code = code[:start] + """        let fresh = window.paint_frame.as_ref().is_some_and(|frame|
            retained_document_frame_is_fresh(window, frame, viewport, owner, document_route));
        let Some(frame) = window.paint_frame.as_mut() else { return UiFrameStep::Fault; };
        if !fresh || frame.append_token.is_some_and(|token| target.active_retained_append_token() != Some(token)) {
            frame.discarding = true;
            return match retire_unpublished_routed_frame(frame, target, grant, progress) {
                UiFrameStep::Ready => {
                    window.paint_frame = None;
                    UiFrameStep::Pending
                }
                step => step,
            };
        }
""" + code[end:]
    edits[path] = code

    updated = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": expected}}
    updated["outputs"] = {**manifest["outputs"], **{path: sha(code.encode()) for path,code in edits.items()}}
    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        for record in source.namelist():
            if record == "stage.json":
                value = json.dumps(updated,ensure_ascii=False,sort_keys=True).encode()
            elif record.removeprefix("tree/") in edits:
                value = edits[record.removeprefix("tree/")].encode()
            else:
                value = source.read(record)
            archive.writestr(ZipInfo(record),value,compress_type=ZIP_DEFLATED)
print(name,sha(result.read_bytes()),len(edits))
