"""🧹️ A preview mesh retention runs each step under its own cold original effect. One effect admits one page allocation, so the
helper that ran every step under its caller's effect was refused at the second one ("original page allocation attempt is
occupied"), left the retention half done and the captured baseline pending, and every later capture was refused ("original
geometry membership must finish"): both showed as `interactive-job.worker-continuation`. The cold tick also settles a pending
retention before it captures the next baseline.
Usage: python3 preview-retention-own-effects.py [--check] [tree ...] (default: release27, import27, live). It also fits the
interim set: a writable copy of capture 552472733bc7. Every anchor must occur exactly once, else nothing is written."""
import pathlib
import sys

HOME = pathlib.Path.home()
TREES = [HOME / ".l/3f08/release27", HOME / ".l/3f08/import27", HOME / "Documents/semio"]
FLOW = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow"
TICK = FLOW + "/🖥️host/⏱️eval-session/🌡️baseline-tick-sync-and-eval-json/🦀️.rs"
HELPER = FLOW + "/🖼️preview/📥️tessellation/🦀️.rs"
LAWS = FLOW + "/🖥️host/🧪️tests/🔬️unit/🌊️evaluation-and-baseline-laws/🦀️.rs"
FIXTURE = FLOW + "/🖥️host/🧪️tests/🔬️unit/🌊️evaluation-and-baseline-laws/🧹️preview-retention.json"
FLOW_EDITOR = "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/🧮️evaluation/🖼️preview-geometry/🦀️.rs"
SESSION_3D = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧊️preview-geometry/🧵️session/🦀️.rs"

OLD_DRAIN = """        if self.baseline_capture_terminal_is_empty(){return Ok(())}
        self.begin_retain_preview_meshes(Vec::new()).unwrap_or_else(|_|unreachable!("cold session membership starts after its admitted capture"));
        let mut idle=0;
        while !self.preview_retention_terminal_is_empty(){
            let grant=cold_step_grant(|body|self.next_preview_retention_demands(body))?;
            let step=crate::cold_effect(grant,|effect|self.retain_preview_meshes_step(effect))?.ok_or_else(cold_step_refused)??;
            idle=if step.progress()==RetainedCloneProgress::default(){idle+1}else{0};
            if idle>COLD_IDLE_TURNS{return Err(cold_step_refused())}
        }
        Ok(())
    }
"""
NEW_DRAIN = """        if self.baseline_capture_terminal_is_empty(){return Ok(())}
        self.begin_retain_preview_meshes(Vec::new()).unwrap_or_else(|_|unreachable!("cold session membership starts after its admitted capture"));
        self.drain_preview_retention_cold()
    }

    /// 🧹️ Runs a pending preview retention to its end, each step under its own cold original effect.
    pub fn drain_preview_retention_cold(&mut self)->Result<(),ValueError>{
        let mut idle=0;
        while !self.preview_retention_terminal_is_empty(){
            let grant=cold_step_grant(|body|self.next_preview_retention_demands(body))?;
            let step=crate::cold_effect(grant,|effect|self.retain_preview_meshes_step(effect))?.ok_or_else(cold_step_refused)??;
            idle=if step.progress()==RetainedCloneProgress::default(){idle+1}else{0};
            if idle>COLD_IDLE_TURNS{return Err(cold_step_refused())}
        }
        Ok(())
    }
"""
CAPTURE = "        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};\n        crate::cold_effect(grant,|effect|self.capture_baseline_from(host,effect))"

LAW = """
/// 🧹️ A retention with several rows to close finishes: no step finds the one page allocation of its effect already taken.
#[test]
fn preview_retention_closes_every_dropped_row_under_its_own_effect() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧹️preview-retention.json")).unwrap();
    let mut session = FlowEvalSession::new();
    for (hash, handle) in (0u64..).zip(fixture["handles"].as_array().unwrap()) {
        assert!(session.note_pending_tessellate(hash, handle.as_str().unwrap().to_string(), 0.1));
    }
    session.begin_retain_preview_meshes(Vec::new()).unwrap_or_else(|_| panic!("retention admitted"));
    session.drain_preview_retention_cold().expect("every dropped row closes");
    assert!(session.preview_retention_terminal_is_empty());
    session.retire_cold();
}
"""

EDITS = {
    TICK: [(OLD_DRAIN, NEW_DRAIN), (CAPTURE, "        self.drain_preview_retention_cold()?;\n" + CAPTURE)],
}


def one(text, pattern, new, path):
    if text.count(pattern) != 1:
        raise SystemExit(f"{path}: anchor {pattern[:90]!r} occurs {text.count(pattern)} times")
    return text.replace(pattern, new)


def helper(text, path):
    """✂️ Rewrites the whole retention helper, from its docstring to the next one."""
    start = text.index("/// ♻️ Retains exactly the live roster of preview meshes") if text.count("/// ♻️ Retains exactly the live roster of preview meshes") == 1 else -1
    end = text.find("/// 📨️ Asks the geometry kernel to tessellate", start)
    if start < 0 or end < 0:
        raise SystemExit(f"{path}: the retention helper changed its shape")
    return text[:start] + """/// ♻️ Retains exactly the live roster of preview meshes, each step under its own cold original effect because one effect admits
/// one page allocation; a retention already under way is finished first.
pub fn retain_preview_meshes(session: &mut FlowEvalSession, live: std::collections::HashSet<String>) -> Result<(), ValueError> {
    session.drain_preview_retention_cold()?;
    session.begin_retain_preview_meshes(live.into_iter().collect()).map_err(|(error, _)| error)?;
    session.drain_preview_retention_cold()
}

""" + text[end:]


def planned(tree):
    """🧾️ Every new file text of one tree, failing before any write."""
    out = {}
    for relative, edits in EDITS.items():
        path = tree / relative
        text = path.read_text()
        for old, new in edits:
            text = one(text, old, new, path)
        out[path] = text
    path = tree / HELPER
    out[path] = helper(path.read_text(), path)
    path = tree / FLOW_EDITOR
    text = one(path.read_text(), "retain_preview_meshes(session,live,effect)?;", "retain_preview_meshes(session,live)?;", path)
    out[path] = one(text, "tolerance:f64,effect:&mut RetainedAllocationEffect<'_>", "tolerance:f64,_effect:&mut RetainedAllocationEffect<'_>", path)
    path = tree / SESSION_3D
    text = one(path.read_text(), "retain_preview_meshes(session, live, effect)?;", "retain_preview_meshes(session, live)?;", path)
    out[path] = one(text, "issue: bool, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>", "issue: bool, _effect: &mut semio_framework_value::RetainedAllocationEffect<'_>", path)
    path = tree / LAWS
    text = path.read_text()
    if "preview_retention_closes_every_dropped_row" in text:
        raise SystemExit(f"{path}: already applied")
    out[path] = text.rstrip("\n") + "\n" + LAW
    out[tree / FIXTURE] = '{\n  "handles": ["extrude", "profile", "cap", "side"]\n}\n'
    return out


trees = [pathlib.Path(argument).resolve() for argument in sys.argv[1:] if argument != "--check"]
if "--check" not in sys.argv and any(tree.is_relative_to(HOME / ".l/3f08/c") for tree in trees):
    raise SystemExit("a sealed capture is read only; apply to a copy")
plans = [planned(tree) for tree in (trees or TREES)]
if "--check" not in sys.argv:
    for plan in plans:
        for path, text in plan.items():
            path.write_text(text)
print(f"{'checked' if '--check' in sys.argv else 'applied'} {sum(len(plan) for plan in plans)} files in {len(plans)} trees")
