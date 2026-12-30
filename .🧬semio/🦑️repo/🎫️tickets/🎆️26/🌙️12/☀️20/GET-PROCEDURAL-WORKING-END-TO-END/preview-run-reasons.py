"""🩺️ Permanent diagnostic of the preview run, behind the runtime diagnostics switch (browser: localStorage SEMIO_RUNTIME_DIAGNOSTICS=1):
why each poll asked (or held back) a `previewEval` start or finalize, how the job left a hop (waiting or settled, with every
window latch), a lifted cancellation, a gesture that owed the previews and a refused tick. The newest 16 entries are published as
`previewRuns` in the preview status and every entry is printed as a `[TRACE] preview-run` line, which also shows a stall that
renders nothing any more. Usage: python3 preview-run-reasons.py [--check] [tree ...]; a missing anchor writes nothing."""
import pathlib
import re
import sys

HOME = pathlib.Path.home()
TREES = [HOME / ".l/3f08/release27", HOME / ".l/3f08/import27", HOME / "Documents/semio"]
HOST = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/"
ART = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/"
SUB = "/🏅️standards/🔖️1/🪆️subsets/✳️any/"
TWO = ART + "🌀️generation2d" + SUB
THREE = ART + "🧊️generation3d" + SUB
EDITS = {}


def edit(path, old, new):
    EDITS.setdefault(path, []).append((old, new))


def before(path, anchor, text):
    edit(path, anchor, text + anchor)


def after(path, anchor, text):
    edit(path, anchor, anchor + text)


after(HOST + "🧾️eval-session-state/🦀️.rs", "    pub(super) claimed: bool,\n", "    /// 🩺️ The newest preview run decisions, recorded only while runtime diagnostics are armed.\n    pub(super) run_log: Vec<String>,\n")
after(HOST + "⏱️eval-session/🔌️construction-and-geometry-port/🦀️.rs", "            claimed: false,\n", "            run_log: Vec::new(),\n")
LATCH = HOST + "⏱️eval-session/🔒️window-tick-latch/🦀️.rs"
APPENDED = {LATCH: """
/// 🩺️ How many preview run decisions a session keeps for its diagnostic status.
pub const FLOW_RUN_LOG_LIMIT:usize=16;
impl FlowEvalSession{
 /// 🩺️ Records one preview run decision while runtime diagnostics are armed; a repeat of the newest one is dropped.
 pub fn record_run(&mut self,entry:impl FnOnce(&Self)->String){
  if !semio_framework_job::runtime_diagnostics_enabled(){return}
  let entry=entry(self);
  if self.run_log.last()==Some(&entry){return}
  eprintln!("[TRACE] preview-run {entry}");
  if self.run_log.len()==FLOW_RUN_LOG_LIMIT{self.run_log.remove(0);}
  self.run_log.push(entry);
 }
 /// 🩺️ Why a window does or does not owe a tick: its latch, or that it has none.
 pub fn window_tick_reason(&self,window_id:&str)->String{
  let latch=self.window_tick_latches.get(&flow_eval_window_key(window_id)).map_or_else(||"\\"missing\\"".to_string(),|latch|format!(r#"{{"fresh":{},"unfinished":{},"armed":{},"inFlight":{},"owed":{}}}"#,latch.fresh,latch.unfinished,latch.armed,latch.in_flight,latch.owed));
  format!(r#"{{"window":{window_id:?},"owes":{},"cancelled":{},"latch":{latch}}}"#,self.window_tick_owed(window_id),self.preview_cancelled())
 }
 /// 🩺️ `status` with the recorded run decisions under `previewRuns`; unchanged while nothing is recorded.
 pub fn status_with_runs(&self,status:Option<String>)->Option<String>{
  if self.run_log.is_empty(){return status}
  let runs=format!(r#""previewRuns":[{}]"#,self.run_log.join(","));
  Some(match status.as_deref().map(str::trim).and_then(|status|status.strip_suffix('}')){
   Some(open) if open.trim_end().ends_with('{')=>format!("{open}{runs}}}"),
   Some(open)=>format!("{open},{runs}}}"),
   None=>format!("{{{runs}}}"),
  })
 }
}
"""}

# 3D
RUN3 = THREE + "🧵️preview-eval/⏯️tool-run/🦀️.rs"
before(RUN3, "    let roster_moved = link.attach_windows(windows);", """    let diagnosed = semio_framework_job::runtime_diagnostics_enabled();
    let latches = |session: &FlowEvalSession| windows.iter().map(|(window_id, _)| session.window_tick_reason(window_id)).collect::<Vec<_>>().join(",");
    let polled = diagnosed.then(|| latches(session));
    let stamp = |held: &PreviewEvalDocumentStamp| format!("{:02x?}/{}", &held.content_revision[..4], held.provisional_generation);
    let moved = diagnosed.then(|| format!(r#"{{"old":{:?},"new":{:?},"revision":{},"provisional":{}}}"#, link.document.as_ref().map(stamp).unwrap_or_default(), stamp(&document), link.document.is_some_and(|held| held.content_revision != document.content_revision), link.document.is_some_and(|held| held.provisional_generation != document.provisional_generation)));
""")
edit(RUN3, """    if link.requested.is_some() {
        return Vec::new();
    }
    let (request, effects) = match state {""", """    let restart_owed = link.restart_owed;
    let held = link.requested.is_some();
    let why = |ask: &str, session: &FlowEvalSession| format!(r#"{{"ask":"{ask}","run":{:?},"owed":{owed},"restartOwed":{restart_owed},"windowSetMoved":{roster_moved},"stamp":{},"polled":[{}],"now":[{}]}}"#, format!("{state:?}"), moved.as_deref().unwrap_or("null"), polled.as_deref().unwrap_or_default(), latches(session));
    if held {
        session.record_run(|session| why("held", session));
        return Vec::new();
    }
    let (request, effects) = match state {""")
before(RUN3, "    link.requested = request;\n    effects\n", """    let ask = match request { Some((PreviewEvalRunRequest::Start, _)) => "start", Some((PreviewEvalRunRequest::Finalize, _)) => "finalize", None => "none" };
    session.record_run(|session| why(ask, session));
""")
after(RUN3, "            let resumed = session.resume_preview_evaluation();\n", """            if lifted && resumed {
                session.record_run(|_| r#"{"job":"cancelLifted"}"#.to_string());
            }
""")
before(RUN3, "            match hop {\n                PreviewEvalHop::Dispatch(index) => {", """            if !matches!(hop, PreviewEvalHop::Dispatch(_)) {
                let name = if matches!(hop, PreviewEvalHop::Wait) { "wait" } else { "settled" };
                session.record_run(|session| format!(r#"{{"job":"{name}","run":{},"windows":[{}]}}"#, identity.id.run, link.windows.iter().map(|(window_id, _)| session.window_tick_reason(window_id)).collect::<Vec<_>>().join(",")));
            }
""")
edit(THREE + "🧵️preview-eval/⏱️tick-and-resolve/🦀️.rs", "    let more = more?;\n", """    let more = match more {
        Ok(more) => more,
        Err(error) => {
            session.record_run(|_| format!(r#"{{"job":"refused","window":{window_id:?},"code":{:?}}}"#, error.to_string()));
            return Err(error);
        }
    };
""")
before(THREE + "🧵️preview-eval/🪟️window-addressing/🦀️.rs", "    link.requested = None;\n    link.wake();\n    Ok(())\n",
       "    session.record_run(|session| format!(r#\"{{\"owed\":\"gesture\",\"windows\":[{}]}}\"#, windows.iter().map(|(window_id, _)| session.window_tick_reason(window_id)).collect::<Vec<_>>().join(\",\")));\n")
edit(THREE + "🧵️preview-eval/📈️status-json/🦀️.rs", "    merge_status_json(merge_status_json(computing, Some(preview_progress_status_json(session, run))), preview_status)\n",
     "    let merged = merge_status_json(merge_status_json(computing, Some(preview_progress_status_json(session, run))), preview_status);\n    match session {\n        Some(session) => session.status_with_runs(merged),\n        None => merged,\n    }\n")

# 2D
RUN2 = TWO + "🧵️preview-eval/⏯️tool-run/🦀️.rs"
before(RUN2, "    if owe_moved_targets(&mut sessions, link, windows, current, PREVIEW_EVAL_BOOKKEEPING_GRANT).is_err() {", """    let diagnosed = semio_framework_job::runtime_diagnostics_enabled();
    let latches = |sessions: &PreviewEvalSessions<'_>| windows.iter().map(|(window_id, _, target)| sessions.get(*target).window_tick_reason(window_id)).collect::<Vec<_>>().join(",");
    let polled = diagnosed.then(|| latches(&sessions));
""")
edit(RUN2, """    if link.requested.is_some() {
        return Vec::new();
    }
    let (request, effects) = match state {""", """    let restart_owed = link.restart_owed;
    let held = link.requested.is_some();
    let why = |ask: &str, sessions: &PreviewEvalSessions<'_>| format!(r#"{{"ask":"{ask}","run":{:?},"owed":{owed},"restartOwed":{restart_owed},"digests":{:?},"polled":[{}],"now":[{}]}}"#, format!("{state:?}"), format!("{current:?}"), polled.as_deref().unwrap_or_default(), latches(sessions));
    if held {
        if diagnosed {
            let entry = why("held", &sessions);
            sessions.get_mut(PreviewEvalTarget::Document).record_run(|_| entry);
        }
        return Vec::new();
    }
    let (request, effects) = match state {""")
before(RUN2, "    link.requested = request;\n    effects\n", """    if diagnosed {
        let entry = why(match request { Some((PreviewEvalRunRequest::Start, _)) => "start", Some((PreviewEvalRunRequest::Finalize, _)) => "finalize", None => "none" }, &sessions);
        sessions.get_mut(PreviewEvalTarget::Document).record_run(|_| entry);
    }
""")
before(RUN2, "            match hop {\n                PreviewEvalHop::Dispatch(index) => {", """            if !matches!(hop, PreviewEvalHop::Dispatch(_)) && semio_framework_job::runtime_diagnostics_enabled() {
                let name = if matches!(hop, PreviewEvalHop::Wait) { "wait" } else { "settled" };
                let windows = link.windows.iter().map(|(window_id, _, target)| sessions.get(*target).window_tick_reason(window_id)).collect::<Vec<_>>().join(",");
                sessions.get_mut(PreviewEvalTarget::Document).record_run(|_| format!(r#"{{"job":"{name}","run":{},"windows":[{windows}]}}"#, identity.id.run));
            }
""")
edit(TWO + "🧵️preview-eval/🦀️.rs", """        Err(error) => {
            semio_s_artifact_procedural_2d_model::close_host(host)?;
            return Err(error);
        }""", """        Err(error) => {
            semio_s_artifact_procedural_2d_model::close_host(host)?;
            session.record_run(|_| format!(r#"{{"job":"refused","window":{window_id:?},"code":{:?}}}"#, error.to_string()));
            return Err(error);
        }""")
FLOW_WINDOW = TWO + "✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️flow/🦀️.rs"


def planned(tree):
    """🧾️ Every new file text of one tree, failing before any write."""
    out = {}
    for relative in sorted(set(EDITS) | set(APPENDED) | {FLOW_WINDOW}):
        path = tree / relative
        text = path.read_text()
        if relative == FLOW_WINDOW:
            text, count = re.subn(r"^(            status_json: )(.*),$", r"\1session.status_with_runs(\2),", text, flags=re.M)
            if count != 1:
                raise SystemExit(f"{path}: the graph status row occurs {count} times")
        for old, new in EDITS.get(relative, []):
            if text.count(old) != 1:
                raise SystemExit(f"{path}: anchor {old[:90]!r} occurs {text.count(old)} times")
            text = text.replace(old, new)
        if relative in APPENDED:
            if "fn record_run" in text:
                raise SystemExit(f"{path}: already applied")
            text = text.rstrip("\n") + "\n" + APPENDED[relative]
        out[path] = text
    return out


trees = [argument for argument in sys.argv[1:] if argument != "--check"]
plans = [planned(pathlib.Path(tree)) for tree in (trees or TREES)]
if "--check" not in sys.argv:
    for plan in plans:
        for path, text in plan.items():
            path.write_text(text)
print(f"{'checked' if '--check' in sys.argv else 'applied'} {sum(len(plan) for plan in plans)} files in {len(plans)} trees")
