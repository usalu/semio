#!/usr/bin/env python3
"""🧊️ Procedural 3d examples: the mesh retention of a converged preview tick runs one step per original effect, as many
steps per turn as the turn pays for, ends in a localized refusal when it stops advancing, the extension evaluation lane
lets a second caller wait (ported to the trees that lack it), a faulted evaluation reply
settles its window instead of leaving it counted for ever, a refused resume of either procedural surface forgets the
node's partial progress and evaluates afresh once, and all of it gets laws.
Usage: python3 examples-3d-fix.py [--check] [tree ...]   (default trees: release27, import27, live).
Every anchor must occur exactly once, else nothing is written; an edit already present is left alone."""
import pathlib
import sys

HOME = pathlib.Path.home()
TREES = [HOME / ".l/3f08/release27", HOME / ".l/3f08/import27", HOME / "Documents/semio"]
SUBSET = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any"
TICK = SUBSET + "/🧵️preview-eval/⏱️tick-and-resolve/🦀️.rs"
SESSION = SUBSET + "/🧵️preview-eval/🧊️preview-geometry/🧵️session/🦀️.rs"
LANE = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm"
REQUEST = LANE + "/📥️request/🦀️.rs"
LANE_LAW = LANE + "/🧪️tests/🔬️unit/♻️evaluation-capacity.rs"
LANE_FIXTURE = LANE + "/🧪️tests/🧫️fixtures/🚦️two-callers/🔣️.json"
GEOMETRY = "✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧩️generation3d-example-geometry"
MAIN = GEOMETRY + "/🦀️.rs"
LAW = GEOMETRY + "/🔁️mounted-preview/🦀️.rs"
LAW_FIXTURE = GEOMETRY + "/🔁️mounted-preview/🔣️.json"


def once(text, anchor, name):
    count = text.count(anchor)
    if count != 1:
        raise SystemExit(f"{name}: anchor {anchor[:100]!r} occurs {count} times")


def apply(text, edits, name, done=None):
    """✍️ Replaces each anchor once; a stage whose marker or an edit whose new text is already there is skipped."""
    if done is not None and done in text:
        return text
    for old, new in edits:
        if new in text:
            continue
        once(text, old, name)
        text = text.replace(old, new)
    return text


TICK_EDITS = [
    ("    close: FlowHostCloseSlot,\n    census_before: u64,\n}",
     "    close: FlowHostCloseSlot,\n    census_before: u64,\n    settling: bool,\n}"),
    ("            _ if !session.preview_cancellation_terminal_is_empty() => session.next_preview_cancellation_demands(copy),\n",
     "            _ if !session.preview_cancellation_terminal_is_empty() => session.next_preview_cancellation_demands(copy),\n"
     "            _ if !session.preview_retention_terminal_is_empty() => session.next_preview_retention_demands(copy),\n"),
    ("        let grant = effect.grant();\n        let demand = self.demands(session, grant.maximum_copy_bytes)?;\n",
     "        let grant = effect.grant();\n"
     "        if session.preview_cancellation_terminal_is_empty() && !session.preview_retention_terminal_is_empty() {\n"
     "            session.retain_preview_meshes_step(effect)?;\n"
     "            return Ok((None, session.preview_retention_step_progress()));\n"
     "        }\n"
     "        let demand = self.demands(session, grant.maximum_copy_bytes)?;\n"),
    ("            return Ok((None, session.preview_cancellation_step(effect)?.progress()));\n        }\n",
     "            self.settling = false;\n"
     "            return Ok((None, session.preview_cancellation_step(effect)?.progress()));\n        }\n"
     "        if !session.baseline_capture_terminal_is_empty() {\n"
     "            begin_preview_retention(session, host_snapshot, source)?;\n"
     "            return Ok((None, RetainedCloneProgress { copied_items: 1, ..Default::default() }));\n"
     "        }\n"),
    ("            let (more, progress) = session.finish_preview_tick(host, matches!(source, PreviewEvaluationSource::WithFallback), effect)?;\n"
     "            let Some(more) = more else { return Ok((None, progress)); };\n",
     "            let (more, progress) = if std::mem::take(&mut self.settling) {\n"
     "                (Some(false), RetainedCloneProgress { copied_items: 1, ..Default::default() })\n"
     "            } else {\n"
     "                session.finish_preview_tick(host, matches!(source, PreviewEvaluationSource::WithFallback), effect)?\n"
     "            };\n"
     "            let Some(more) = more else { return Ok((None, progress)); };\n"
     "            if !session.baseline_capture_terminal_is_empty() {\n"
     "                begin_preview_retention(session, host_snapshot, source).map_err(|error| error.with_retained_progress(progress))?;\n"
     "                self.settling = true;\n"
     "                return Ok((None, progress));\n"
     "            }\n"),
]

SESSION_EDITS = [
    ("/// 📨 Extension invocations that tessellate preview handles",
     "/// 📥️ Admits the mesh retention a captured baseline waits for; the mounted tick then runs one step per turn, because one\n"
     "/// original effect funds one allocation only.\n"
     "pub fn begin_preview_retention(session: &mut FlowEvalSession, host_snapshot: &semio_framework_artifact_flow_flow::FlowHostSnapshot, source: PreviewEvaluationSource) -> Result<(), semio_framework_value::ValueError> {\n"
     "    let live = {\n"
     "        let eval = semio_framework_pack_json::parse(source.text(session), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_else(|_| semio_framework_pack_json::Value::Object(semio_framework_pack_json::Object::new()));\n"
     "        preview_mesh_retention_handles(&eval, host_snapshot, session)\n"
     "    };\n"
     "    session.begin_retain_preview_meshes(live.into_iter().collect()).map_err(|(error, _)| error)\n"
     "}\n\n"
     "/// 📨 Extension invocations that tessellate preview handles"),
    ("    retain_preview_meshes(session, live, effect)?;\n",
     "    if !session.baseline_capture_terminal_is_empty() {\n        retain_preview_meshes(session, live, effect)?;\n    }\n"),
]

REQUEST_EDITS = [
    ("    advanced:bool,\n    pub slot:Option<usize>,",
     "    advanced:bool,\n    /// 🧟️ The caller was refused and calls no more; the next caller closes what is left.\n    orphaned:bool,\n    pub slot:Option<usize>,"),
    ("advanced:false,slot:None,", "advanced:false,orphaned:false,slot:None,"),
    ("    if pending.as_ref().is_some_and(|cursor|!cursor.matches(cx.operation().0,cx.generation().0,request)){return Ok(ExtensionInvokeStep{payload:None,retained_progress:Default::default(),refusal:Some(ValueError::literal(ValueRefusalKind::OwnershipLimit,\"evaluation invocation retains another original caller\").into())});}\n", ""),
    ("    if grant.maximum_items==0||grant.maximum_depth==0||cx.should_yield()||cx.is_cancelled(){return Ok(ExtensionInvokeStep{payload:None,retained_progress:Default::default(),refusal:None});}\n    if pending.is_none(){",
     "    if grant.maximum_items==0||grant.maximum_depth==0||cx.should_yield()||cx.is_cancelled(){return Ok(ExtensionInvokeStep{payload:None,retained_progress:Default::default(),refusal:None});}\n"
     "    if let Some(cursor)=pending.as_mut().filter(|cursor|cursor.orphaned){\n"
     "        let registry=owner.registry.as_ref();\n"
     "        let closed=evaluation_effect_step(cx,grant,|effect|match registry{Some(registry)=>cursor.close_step_with_registry(registry,grant.maximum_copy_bytes,effect),None=>cursor.close_step(grant.maximum_copy_bytes,effect)});\n"
     "        let receipt=match closed{Ok(step)=>step.progress(),Err(failure)=>{let receipt=failure.retained_progress();if cursor.fault.is_none(){cursor.fail(failure);}receipt}};\n"
     "        let refusal=cx.consume_retained(receipt).err().map(Into::into);\n"
     "        if cursor.terminal_is_empty(){*pending=None;}\n"
     "        return Ok(ExtensionInvokeStep{payload:None,retained_progress:receipt,refusal});\n"
     "    }\n"
     "    if pending.as_ref().is_some_and(|cursor|!cursor.matches(cx.operation().0,cx.generation().0,request)){return Ok(ExtensionInvokeStep{payload:None,retained_progress:Default::default(),refusal:None});}\n"
     "    if pending.is_none(){"),
    ("else if refusal.is_some()&&cursor.terminal_is_empty(){*pending=None;}",
     "else if refusal.is_some(){if cursor.terminal_is_empty(){*pending=None;}else{cursor.orphaned=true;}}"),
]

TOOL_RUN = SUBSET + "/🧵️preview-eval/⏯️tool-run/🦀️.rs"
EDITOR_WORK = SUBSET + "/✏️editor/🛠️preview-and-flow-eval-window-command-work/🦀️.rs"
VIEWER_WORK = SUBSET + "/👁️viewer/🌐️flow-eval-chain-and-bounded-job-factory/🦀️.rs"
VIEWER = SUBSET + "/👁️viewer/🔭️viewer-and-interaction-topology/🦀️.rs"

BOUND_EDITS = [
    ("    settling: bool,\n}", "    settling: bool,\n    idle: u16,\n}"),
    ("            session.retain_preview_meshes_step(effect)?;\n            return Ok((None, session.preview_retention_step_progress()));\n",
     "            session.retain_preview_meshes_step(effect)?;\n"
     "            let progress = session.preview_retention_step_progress();\n"
     "            self.note_retention_progress(progress != Default::default(), true)?;\n"
     "            return Ok((None, progress));\n"),
    ("    fn birth_demands() -> RetirementDemand {",
     "    /// ⏳️ Counts the turns whose first retention step moved nothing and refuses at [`PREVIEW_RETENTION_IDLE_TURNS`] in a row.\n"
     "    fn note_retention_progress(&mut self, moved: bool, first_of_turn: bool) -> Result<(), ValueError> {\n"
     "        if moved {\n"
     "            self.idle = 0;\n"
     "        } else if first_of_turn {\n"
     "            self.idle += 1;\n"
     "            if self.idle >= PREVIEW_RETENTION_IDLE_TURNS {\n"
     "                self.idle = 0;\n"
     "                return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, \"preview mesh retention made no progress\"));\n"
     "            }\n"
     "        }\n"
     "        Ok(())\n"
     "    }\n\n"
     "    /// ♻️ Runs the pending mesh retention through as many steps as this turn pays for, each under its own original effect;\n"
     "    /// `true` while a retention was pending.\n"
     "    pub fn advance_retention(&mut self, session: &mut FlowEvalSession, cx: &mut StepContext<'_>) -> Result<bool, ValueError> {\n"
     "        if session.preview_retention_terminal_is_empty() || !session.preview_cancellation_terminal_is_empty() {\n"
     "            return Ok(false);\n"
     "        }\n"
     "        let mut first_of_turn = true;\n"
     "        while !session.preview_retention_terminal_is_empty() && !cx.is_cancelled() && !cx.should_yield() {\n"
     "            let grant = cx.retained_grant();\n"
     "            if grant.maximum_items == 0 && !first_of_turn {\n"
     "                break;\n"
     "            }\n"
     "            let Some((stepped, performed)) = cx.with_original_effect(grant, |_, effect| session.retain_preview_meshes_step(effect).map(|_| ()))? else { break };\n"
     "            cx.consume_work(performed.max(1));\n"
     "            stepped?;\n"
     "            let progress = session.preview_retention_step_progress();\n"
     "            cx.consume_retained(progress)?;\n"
     "            let moved = progress != Default::default();\n"
     "            self.note_retention_progress(moved, first_of_turn)?;\n"
     "            if !moved {\n"
     "                break;\n"
     "            }\n"
     "            first_of_turn = false;\n"
     "        }\n"
     "        Ok(true)\n"
     "    }\n\n"
     "    fn birth_demands() -> RetirementDemand {"),
    ("/// 🎛️ Owns the original Host between funded preview publication turns.",
     "/// ⏳️ How many turns in a row a mesh retention may move nothing before the hop is refused.\n"
     "pub const PREVIEW_RETENTION_IDLE_TURNS: u16 = 256;\n\n"
     "/// 🎛️ Owns the original Host between funded preview publication turns."),
]

NOTICE_EDITS = [
    ('static NOTICES: std::sync::LazyLock<[(&str, LocalizedLabel); 1]> = std::sync::LazyLock::new(|| [(PREVIEW_EVAL_SESSION_CLOSING, LocalizedLabel::native("The preview is closing; try again.", "Die Vorschau wird geschlossen; bitte erneut versuchen."))]);',
     'static NOTICES: std::sync::LazyLock<[(&str, LocalizedLabel); 2]> = std::sync::LazyLock::new(|| [(PREVIEW_EVAL_SESSION_CLOSING, LocalizedLabel::native("The preview is closing; try again.", "Die Vorschau wird geschlossen; bitte erneut versuchen.")), (PREVIEW_EVAL_REFUSED, LocalizedLabel::native("The preview could not be computed. Change the graph to try again.", "Die Vorschau konnte nicht berechnet werden. Ändern Sie den Graphen, um es erneut zu versuchen."))]);'),
    ("fn preview_eval_session_closing() -> Fault {",
     "/// 🚫️ The refusal code of a preview evaluation hop that the engine could not carry out.\n"
     "pub const PREVIEW_EVAL_REFUSED: &str = \"generation3d.preview.refused\";\n\n"
     "/// 🧯️ The refusal of an evaluation hop, shown through its localized notice; the engine's own words stay the fault message.\n"
     "pub fn preview_eval_refused(message: &str) -> Fault {\n"
     "    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(PREVIEW_EVAL_REFUSED), message)\n"
     "}\n\n"
     "/// 🏳️ Ends a refused hop: the window it ran for stays neither armed nor unfinished, so the refusal shows instead of a\n"
     "/// running state; a cancellation keeps its own failure.\n"
     "pub fn refuse_preview_hop(session: &mut FlowEvalSession, window_id: &str, error: semio_framework_value::ValueError, cx: &mut StepContext<'_>) -> semio_framework_job::OriginalTurnFailure {\n"
     "    if error.kind == semio_framework_value::ValueRefusalKind::Canceled {\n"
     "        return semio_framework_job::OriginalTurnFailure::debit_original(error, cx);\n"
     "    }\n"
     "    let _receipt = cx.consume_retained(error.retained_progress());\n"
     "    let _released = session.begin_window_tick(window_id, PREVIEW_EVAL_BOOKKEEPING_GRANT).and_then(|_| session.abandon_window_tick(window_id, PREVIEW_EVAL_BOOKKEEPING_GRANT));\n"
     "    preview_eval_refused(&error.to_string()).into()\n"
     "}\n\n"
     "fn preview_eval_session_closing() -> Fault {"),
]


def surface_edits(owner, grant):
    """🪞️ The same two edits of the editor's and the viewer's tick turn."""
    refused = f"self.instance_owner.with_mut::<{owner}, _>(|owner| owner.with_session_waking(|session| preview_eval::refuse_preview_hop(session, window.window_id(), error, cx)))?"
    funded = f"        let funded = cx.with_original_effect({grant}, |_, effect| {{\n"
    head = f"        let {grant}=cx.retained_grant();\n" if grant == "retained_grant" else f"        let {grant} = cx.retained_grant();\n"
    batch = (f"        let retaining = self.instance_owner.with_mut::<{owner}, _>(|owner| owner.with_session_waking_when(|session| self.tick.advance_retention(session, cx), |advanced| !matches!(advanced, Ok(false))))?;\n"
             "        match retaining {\n"
             "            Ok(false) => {}\n"
             "            Ok(true) => return Ok(pending()),\n"
             f"            Err(error) => return Err({refused}),\n"
             "        }\n")
    return [
        (head + funded, batch + head + funded),
        ("        let (outcome, progress) = evaluated?.map_err(|error| semio_framework_job::OriginalTurnFailure::debit_original(error, cx))?;\n",
         "        let (outcome, progress) = match evaluated? {\n"
         "            Ok(done) => done,\n"
         f"            Err(error) => return Err({refused}),\n"
         "        };\n"),
    ]


VIEWER_EDITS = [
    ("    /// 📣️ The localized notices of the viewer's refusal codes (design §20.12): the document-level ones.\n"
     "    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {\n"
     "        semio_s_artifact_procedural_3d_model::generation3d_document_fault_notices()\n"
     "    }\n",
     "    /// 📣️ The localized notices of the viewer's refusal codes (design §20.12): the preview evaluation's and the document-level ones.\n"
     "    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {\n"
     "        static NOTICES: std::sync::LazyLock<Vec<(&'static str, LocalizedLabel)>> = std::sync::LazyLock::new(|| semio_s_artifact_procedural_3d_preview_eval::preview_eval_fault_notices().iter().chain(semio_s_artifact_procedural_3d_model::generation3d_document_fault_notices()).cloned().collect());\n"
     "        &NOTICES\n"
     "    }\n"),
]

RECEIVE = SUBSET + "/🧵️preview-eval/📥️tessellation/🦀️.rs"

RECEIVE_EDITS = [
    ("folded:bool,closing:bool}\nimpl PreviewEvalReceive{", "folded:bool,closing:bool,fault:Option<semio_framework::Fault>}\nimpl PreviewEvalReceive{"),
    ("folded:false,closing:false}}", "folded:false,closing:false,fault:None}}"),
    ("  if self.receiver.is_some(){return Ok(true)}let g=cx.retained_grant();if cx.is_cancelled()||cx.should_yield()||g.maximum_items==0||g.maximum_depth==0{return Ok(false)}\n",
     "  if self.receiver.is_some()||self.fault.is_some(){return Ok(true)}let g=cx.retained_grant();if cx.is_cancelled()||cx.should_yield()||g.maximum_items==0||g.maximum_depth==0{return Ok(false)}\n"
     "  if payload.input_valid&&payload.fault.is_some(){cx.consume_fuel(1);cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()})?;self.fault=payload.fault.take().map(echoed_fault);return Ok(true)}\n"),
    ("->Result<RetirementDemand,ValueError>{if let Some(receiver)=self.receiver.as_ref(){return receiver.next_demands(session,body,&payload.window_id)}",
     "->Result<RetirementDemand,ValueError>{if self.fault.is_some(){return Ok(RetirementDemand{depth:1,..Default::default()})}if let Some(receiver)=self.receiver.as_ref(){return receiver.next_demands(session,body,&payload.window_id)}"),
    ("{if self.folded{return Ok(true)}let receiver=self.receiver.as_mut()",
     "{if self.folded{return Ok(true)}if self.fault.is_some(){return Err(self.settle_fault(payload,session,cx)?)}let receiver=self.receiver.as_mut()"),
    (" pub fn publish_scope(",
     " /// 🧯️ A faulted reply still answers its request: the window stops counting it before the fault is raised, or no later hop would ever be owed.\n"
     " fn settle_fault(&mut self,payload:&FlowEvalResolve,session:&mut FlowEvalSession,cx:&mut StepContext<'_>)->Result<OriginalTurnFailure,OriginalTurnFailure>{\n"
     "  let grant=cx.retained_grant();\n"
     "  if session.window_extensions_in_flight(&payload.window_id)!=0{let turn=session.settle_window_reply_key_original(semio_os_flow::FlowEvalWindowKey::cold(&payload.window_id),true,grant);let(_,progress)=turn.result?;cx.consume_retained(progress)?;cx.consume_fuel(u64::try_from(turn.work).unwrap_or(u64::MAX));}\n"
     "  self.fault.take().map(OriginalTurnFailure::from).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,\"original reply fault is absent\").into())\n"
     " }\n"
     " pub fn publish_scope("),
]

HOST = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host"
LATCH = HOST + "/⏱️eval-session/🔒️window-tick-latch/🦀️.rs"
CONSTRUCTION = HOST + "/⏱️eval-session/🔌️construction-and-geometry-port/🦀️.rs"
STATE = HOST + "/🧾️eval-session-state/🦀️.rs"
ANSWER = HOST + "/📥️evaluation/🦀️.rs"
SUBSET_2D = SUBSET.replace("🧊️generation3d", "🌀️generation2d")
EDITOR_2D = SUBSET_2D + "/✏️editor/🧵️retained-commands/🦀️.rs"
EDITOR_2D_APP = SUBSET_2D + "/✏️editor/🕹️play-app-editor/🦀️.rs"
VIEWER_2D = SUBSET_2D + "/👁️viewer/🌐️flow-eval/👷️work.rs"
VIEWER_2D_FACTORY = SUBSET_2D + "/👁️viewer/🌐️flow-eval/🏭️factory.rs"

SETTLEMENT = """
impl FlowEvalSession{
 /// 📏️ Quotes one turn of a refused answer: the publication record plus one extracted progress row.
 pub fn refused_evaluation_demands()->RetirementDemand{
  let mut demand=Self::window_evaluation_publication_demands();
  demand.copy_bytes+=4*std::mem::size_of::<Option<(u64,PreviewEvalProgress)>>()+64;demand.depth=demand.depth.max(16);demand
 }

 /// ✅️ A completed answer ends the node's run of refusals.
 pub fn forget_refused_resume(&mut self,node_hash:u64){for held in &mut self.state.refused_resumes{if *held==node_hash{*held=0;}}}

 /// 🔁️ Settles a refused `evaluate` answer. The node's partial progress is forgotten, so no later hop resumes a job the
 /// extension no longer holds. The answer is `(retry, repeated)`: a refused resume leaves the window owing one fresh
 /// evaluation; a refused fresh evaluation, or a second refusal of the node before it completed, gives the window up so
 /// that the caller raises its notice. `None` asks for another turn with the same `state`.
 pub fn settle_refused_evaluation(&mut self,key:FlowEvalWindowKey,node_hash:u64,state:&mut(usize,Option<bool>),cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<(bool,bool)>,ValueError>{
  if !self.preview_cancellation_terminal_is_empty(){return Ok(None)}
  let resumed=match state.1{Some(resumed)=>resumed,None=>{let resumed=self.has_evaluation_progress(node_hash);state.1=Some(resumed);resumed}};
  while self.has_evaluation_progress(node_hash){
   if cx.is_cancelled()||cx.should_yield(){return Ok(None)}
   let mut displaced=None;let turn=self.clear_reply_progress_original(node_hash,&mut state.0,&mut displaced,cx.retained_grant());
   let(done,progress)=turn.result?;if progress==RetainedCloneProgress::default(){return Ok(None)}cx.consume_retained(progress)?;cx.consume_fuel(1);
   if done{break}
  }
  let grant=cx.retained_grant();if grant.maximum_items==0||grant.maximum_depth==0{return Ok(None)}
  let repeated=self.state.refused_resumes.contains(&node_hash);let retry=resumed&&!repeated;
  if retry{self.state.refused_resumes.rotate_right(1);self.state.refused_resumes[0]=node_hash;}else{self.forget_refused_resume(node_hash);}
  if self.window_tick_latches.get(&key.fingerprint()).is_some_and(|latch|latch.in_flight>0){
   if retry{
    let latch=self.window_tick_key_latch_mut(key,grant)?;latch.in_flight-=1;latch.unfinished=true;latch.fresh=false;latch.owed=false;
    cx.consume_retained(RetainedCloneProgress{copied_items:1,..Default::default()})?;
   }else{
    let turn=self.settle_window_reply_key_original(key,true,grant);let(_,progress)=turn.result?;cx.consume_retained(progress)?;cx.consume_fuel(u64::try_from(turn.work).unwrap_or(u64::MAX));
   }
  }
  Ok(Some((retry,repeated)))
 }
}
"""


def append(text, block, marker):
    return text if marker in text else text.rstrip("\n") + "\n" + block


STATE_EDITS = [("    pub baseline_geometry_pending:bool,\n",
                "    pub baseline_geometry_pending:bool,\n    /// 🔁️ Nodes whose resume was refused and that have not completed since; the oldest drops out.\n    pub refused_resumes:[u64;8],\n")]
CONSTRUCTION_EDITS = [("baseline_geometry_pending:false,", "baseline_geometry_pending:false,refused_resumes:[0;8],")]
ANSWER_EDITS = [("   12=>{if self.slots[5]!=usize::MAX{", "   12=>{if self.done{session.forget_refused_resume(address.node_hash);}if self.slots[5]!=usize::MAX{")]

RECEIVE_REFUSAL_EDITS = [
    ("closing:bool,fault:Option<semio_framework::Fault>}\nimpl PreviewEvalReceive{", "closing:bool,fault:Option<semio_framework::Fault>,refusal:(usize,Option<bool>)}\nimpl PreviewEvalReceive{"),
    ("closing:false,fault:None}}", "closing:false,fault:None,refusal:(0,None)}}"),
    ("self.fault=payload.fault.take().map(echoed_fault);return Ok(true)}", "self.fault=payload.fault.take().map(echoed_fault);self.scope.admit(cx);return Ok(true)}"),
    ("{if self.fault.is_some(){return Ok(RetirementDemand{depth:1,..Default::default()})}", "{if self.fault.is_some(){return Ok(semio_os_flow::FlowEvalSession::refused_evaluation_demands())}"),
    ("if self.fault.is_some(){return Err(self.settle_fault(payload,session,cx)?)}", "if self.fault.is_some(){return self.settle_fault(payload,session,cx)}"),
]
OLD_SETTLE_FAULT = """ /// 🧯️ A faulted reply still answers its request: the window stops counting it before the fault is raised, or no later hop would ever be owed.
 fn settle_fault(&mut self,payload:&FlowEvalResolve,session:&mut FlowEvalSession,cx:&mut StepContext<'_>)->Result<OriginalTurnFailure,OriginalTurnFailure>{
  let grant=cx.retained_grant();
  if session.window_extensions_in_flight(&payload.window_id)!=0{let turn=session.settle_window_reply_key_original(semio_os_flow::FlowEvalWindowKey::cold(&payload.window_id),true,grant);let(_,progress)=turn.result?;cx.consume_retained(progress)?;cx.consume_fuel(u64::try_from(turn.work).unwrap_or(u64::MAX));}
  self.fault.take().map(OriginalTurnFailure::from).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original reply fault is absent").into())
 }
"""
NEW_SETTLE_FAULT = """ /// 🧯️ A faulted reply still answers its request: a refused resume evaluates afresh once, anything else raises its fault, and a
 /// node refused twice before it completed raises the localized preview refusal.
 fn settle_fault(&mut self,payload:&FlowEvalResolve,session:&mut FlowEvalSession,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let Some((retry,repeated))=session.settle_refused_evaluation(semio_os_flow::FlowEvalWindowKey::cold(&payload.window_id),payload.node_hash,&mut self.refusal,cx)?else{return Ok(false)};
  let fault=self.fault.take().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original reply fault is absent"))?;
  if retry{self.folded=true;return Ok(true)}
  Err(if repeated{preview_eval_refused(&fault.message).into()}else{fault.into()})
 }
"""
RECEIVE_REFUSAL_EDITS.append((OLD_SETTLE_FAULT, NEW_SETTLE_FAULT))


def editor_2d(text, name):
    """✏️ The editor's faulted-reply branch; live addresses a latch key, the release trees a window."""
    if "settle_refused_evaluation" in text:
        return text
    keyed = "let key=address.latch_key();" in text
    once(text, "receiver:Option<semio_os_flow::FlowEvaluationReplyReceiver>,\n    pub(super) closing:bool,", name)
    text = text.replace("receiver:Option<semio_os_flow::FlowEvaluationReplyReceiver>,\n    pub(super) closing:bool,", "receiver:Option<semio_os_flow::FlowEvaluationReplyReceiver>,\n    pub(super) refusal:(usize,Option<bool>),\n    pub(super) closing:bool,")
    text = text.replace("semio_os_flow::FlowEvalSession::window_evaluation_publication_demands()", "semio_os_flow::FlowEvalSession::refused_evaluation_demands()")
    if keyed:
        edits = [
            ("""                    if session.tick_key_extensions_in_flight(key)!=0{
                        let turn=session.settle_window_reply_key_original(key,true,grant);
                        let(_,progress)=turn.result?;cx.consume_retained(progress)?;cx.consume_fuel(u64::try_from(turn.work).unwrap_or(u64::MAX));link.wake();
                    }
""", """                    let Some((retry,_))=session.settle_refused_evaluation(key,payload.node_hash,&mut self.refusal,cx)? else{return Ok(0u8)};link.wake();
"""),
            ("""                    Ok(1u8)
                })?;
""", """                    Ok(if retry{2u8}else{1u8})
                })?;
"""),
        ]
    else:
        edits = [
            ("""                    if !session.preview_cancellation_terminal_is_empty(){return Ok(false)}
                    if session.window_extensions_in_flight(&payload.window_id)!=0{
                        let turn=session.settle_window_reply_key_original(semio_os_flow::FlowEvalWindowKey::cold(&payload.window_id),true,grant);
                        let(_,progress)=turn.result?;cx.consume_retained(progress)?;cx.consume_fuel(u64::try_from(turn.work).unwrap_or(u64::MAX));link.wake();
                    }
                    Ok(true)
                })?;
                if settled!=Some(true){return Ok(ArtifactCommandWorkStep::Pending{stage:"evaluationSettleFault",preview:b""})}
                self.consumed=true;""", """                    let Some((retry,_))=session.settle_refused_evaluation(semio_os_flow::FlowEvalWindowKey::cold(&payload.window_id),payload.node_hash,&mut self.refusal,cx)? else{return Ok(None)};link.wake();
                    Ok(Some(retry))
                })?;
                let Some(Some(retry))=settled else{return Ok(ArtifactCommandWorkStep::Pending{stage:"evaluationSettleFault",preview:b""})};
                self.consumed=true;if retry{return Ok(ArtifactCommandWorkStep::Complete(Emit::default()))}"""),
        ]
    for old, new in edits:
        once(text, old, name)
        text = text.replace(old, new)
    return text


VIEWER_2D_EDITS = [
    ("    pub receiver: Option<semio_os_flow::FlowEvaluationReplyReceiver>,\n", "    pub receiver: Option<semio_os_flow::FlowEvaluationReplyReceiver>,\n    pub refusal: (usize, Option<bool>),\n"),
    ("""                    if !sessions.document.preview_cancellation_terminal_is_empty() {
                        return Ok(false);
                    }
                    if sessions.document.window_extensions_in_flight(&payload.window_id) != 0 {
                        let key = semio_os_flow::FlowEvalWindowKey::cold(&payload.window_id);
                        let turn = sessions.document.settle_window_reply_key_original(key, true, grant);
                        let (_, progress) = turn.result?;
                        cx.consume_retained(progress)?;
                        cx.consume_fuel(u64::try_from(turn.work).unwrap_or(u64::MAX));
                        link.wake();
                    }
                    Ok(true)
                })?;
                if settled != Some(true) {
                    return Ok(ArtifactCommandWorkStep::Pending { stage: "evaluationSettleFault", preview: b"" });
                }
                self.consumed = true;
""", """                    let key = semio_os_flow::FlowEvalWindowKey::cold(&payload.window_id);
                    let Some((retry, _)) = sessions.document.settle_refused_evaluation(key, payload.node_hash, &mut self.refusal, cx)? else { return Ok(None) };
                    link.wake();
                    Ok(Some(retry))
                })?;
                let Some(Some(retry)) = settled else { return Ok(ArtifactCommandWorkStep::Pending { stage: "evaluationSettleFault", preview: b"" }) };
                self.consumed = true;
                if retry {
                    return Ok(ArtifactCommandWorkStep::Complete(Emit { ui_scope: semio_framework::kernel::UiDirtyScope::None, ..Default::default() }));
                }
"""),
]


def viewer_2d(text, name):
    if "settle_refused_evaluation" in text:
        return text
    text = apply(text, VIEWER_2D_EDITS, name)
    return text.replace("semio_os_flow::FlowEvalSession::window_evaluation_publication_demands()", "semio_os_flow::FlowEvalSession::refused_evaluation_demands()")


LANE_TEST = '''/// 🚦️ A second caller waits behind a pending invocation and is answered after it, never refused.
///
/// @see `../🧫️fixtures/🚦️two-callers/🔣️.json`
#[test]
fn a_second_caller_waits_behind_the_pending_invocation() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/♻️evaluation-capacity/🔣️.json")).unwrap();
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚦️two-callers/🔣️.json")).unwrap();
'''

LAW_DATA = '{\n  "schema": "semio.procedural.generation3d.mounted-preview.v1",\n  "maximumHops": 256,\n  "first": { "example": "hexagonal-mushroom-column", "nodes": 7 },\n  "refusedResume": { "nodeHash": 4242, "partialPhase": "validate", "faultMessage": "evaluation continuation has no retained owner" }\n}\n'

LAW_TEXT = '''/// 🔁️ Mounted preview: every bundled 3d example driven through the retained preview tick the app mounts, one original effect per
/// turn, to a settled preview, alone, one after the other in one session, and replaced while a tick is under way.

//#region 🔖️MountedPreview
const MOUNTED_ROSTER: &str = include_str!("../../../../../🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🧪️tests/🧫️fixtures/📚️roster.json");
const MOUNTED_LAW: &str = include_str!("🔣️.json");
const MOUNTED_WINDOW: &str = "mounted-preview";
const MOUNTED_KIND: &str = "generation3d-preview";

/// 📇️ One example of the roster with its parsed document.
struct MountedExample {
    id: String,
    snapshot: Generation3dSnapshot,
}

fn mounted_examples() -> Vec<MountedExample> {
    let roster: serde_json::Value = serde_json::from_str(MOUNTED_ROSTER).expect("example roster");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples");
    roster["examples"].as_array().expect("examples").iter().map(|example| {
        let id = example["id"].as_str().expect("example id").to_string();
        let directory = example["directory"].as_str().expect("example directory");
        let text = std::fs::read_to_string(root.join(directory).join("🖼️assets").join(directory).join("🗣️.dsl.semio")).expect("example asset");
        MountedExample { id, snapshot: parse_dsl(&text).expect("example dsl parses") }
    }).collect()
}

fn mounted_law() -> serde_json::Value {
    serde_json::from_str(MOUNTED_LAW).expect("mounted preview law")
}

fn mounted_tolerance() -> f64 {
    semio_s_artifact_procedural_3d_preview_eval::preview_tolerance(&semio_s_artifact_procedural_3d_editor_config::Generation3dConfig::default().lod_mode)
}

fn mounted_grant(demand: semio_framework_value::RetirementDemand) -> semio_framework_job::RetainedCloneGrant {
    let turn = preview_reply::TURN;
    semio_framework_job::RetainedCloneGrant {
        maximum_items: 4096,
        maximum_copy_bytes: demand.copy_bytes.max(turn.maximum_copy_bytes),
        maximum_capacity_bytes: demand.capacity_bytes.max(turn.maximum_capacity_bytes),
        maximum_release_bytes: demand.release_bytes.max(turn.maximum_release_bytes),
        maximum_depth: demand.depth.max(turn.maximum_depth),
        ..turn
    }
}

/// ⏱️ One mounted command turn: the tick gets one original effect, exactly as the editor's flow-eval work lends it.
fn mounted_turn(
    caller: &mut semio_framework_job::OriginalJobFixtureCaller,
    tick: &mut semio_s_artifact_procedural_3d_preview_eval::MountedPreviewTick,
    session: &mut semio_os_flow::FlowEvalSession,
    example: &MountedExample,
) -> Option<semio_s_artifact_procedural_3d_preview_eval::FlowEvalTickOutcome> {
    let demand = tick.demands(session, preview_reply::TURN.maximum_copy_bytes).unwrap_or_else(|error| panic!("{}: tick demand: {error}", example.id));
    caller.turn(mounted_grant(demand), |cx| {
        if tick.advance_retention(session, cx)? {
            return Ok(None);
        }
        let grant = cx.retained_grant();
        let Some((stepped, performed)) = cx.with_original_effect(grant, |_, effect| tick.step(MOUNTED_WINDOW, MOUNTED_KIND, &example.snapshot.host_snapshot, /*off*/ mounted_tolerance(), session, None, semio_s_artifact_procedural_3d_preview_eval::PreviewEvaluationSource::WithFallback, None, effect, |_| {}))? else { return Ok(None) };
        cx.consume_work(performed);
        let (outcome, progress) = stepped.map_err(|error| semio_framework_job::OriginalTurnFailure::debit_original(error, cx))?;
        cx.consume_retained(progress)?;
        Ok(outcome)
    }).unwrap_or_else(|_| panic!("{}: the mounted tick refused a turn", example.id))
}

fn mounted_close(caller: &mut semio_framework_job::OriginalJobFixtureCaller, mut tick: semio_s_artifact_procedural_3d_preview_eval::MountedPreviewTick) {
    for _ in 0..preview_reply::TURN_LIMIT {
        if tick.terminal_is_empty() {
            return;
        }
        let demand = tick.close_demands(preview_reply::TURN.maximum_copy_bytes).expect("tick close demand");
        caller.turn(mounted_grant(demand), |cx| tick.close_step(cx)).expect("tick closes");
    }
    panic!("mounted tick did not close");
}

/// 🤝️ Keeps the handles the session publishes claimed in the kernel, as the host's claim of a converged evaluation does.
fn mounted_claim(session: &semio_os_flow::FlowEvalSession) {
    fn collect(value: &serde_json::Value, handles: &mut Vec<String>) {
        if let Some(handle) = value.get("handle").and_then(serde_json::Value::as_str) { handles.push(handle.to_string()); }
        match value {
            serde_json::Value::Object(entries) => for entry in entries.values() { collect(entry, handles); },
            serde_json::Value::Array(entries) => for entry in entries { collect(entry, handles); },
            _ => {},
        }
    }
    let Ok(eval) = serde_json::from_str::<serde_json::Value>(session.eval_json()) else { return };
    let mut handles = Vec::new();
    collect(&eval, &mut handles);
    geometry_session().retain_geometry_handles(&handles);
}

/// 🏁️ Drives the preview run's own scheduling law over the window's latch: a tick while one is owed, then the tessellations
/// the app would request, until the run is settled. Answers the turns the ticks took.
fn mounted_settle(session: &mut semio_os_flow::FlowEvalSession, example: &MountedExample) -> usize {
    use semio_s_artifact_procedural_3d_preview_eval::{census_chrome_marks, next_preview_eval_hop, pending_preview_tessellate_handles, PreviewEvalHop};
    let windows = vec![(MOUNTED_WINDOW.to_string(), MOUNTED_KIND)];
    let mut turns = 0;
    session.note_window_inputs_moved(MOUNTED_WINDOW, preview_reply::TURN).expect("the document moved");
    for _ in 0..mounted_law()["maximumHops"].as_u64().expect("maximum hops") {
        preview_reply::drain_retirement(session);
        match next_preview_eval_hop(session, &windows) {
            PreviewEvalHop::Dispatch(_) => {}
            PreviewEvalHop::Wait => panic!("{}: the run waits although nothing is outstanding", example.id),
            PreviewEvalHop::Settled => {
                assert!(census_chrome_marks(session.status_json()).is_empty(), "{}: settled with status {}", example.id, session.status_json());
                mounted_nothing_owed(session, example);
                mounted_oracle(session, example);
                return turns;
            }
        }
        assert!(session.arm_window_tick(MOUNTED_WINDOW, preview_reply::TURN).expect("the owed tick arms").0);
        let mut caller = preview_reply::caller();
        let mut tick = semio_s_artifact_procedural_3d_preview_eval::MountedPreviewTick::default();
        let published = (0..preview_reply::TURN_LIMIT).any(|_| {
            turns += 1;
            mounted_turn(&mut caller, &mut tick, session, example).is_some()
        });
        assert!(published, "{}: the tick never finished", example.id);
        assert!(session.baseline_capture_terminal_is_empty() && session.preview_retention_terminal_is_empty(), "{}: a finished tick leaves no geometry membership pending", example.id);
        mounted_claim(session);
        mounted_close(&mut caller, tick);
        let stock = caller.stock();
        caller.retire(stock);
        let eval = semio_framework_pack_json::parse(session.eval_json(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("evaluation parses");
        let pending = pending_preview_tessellate_handles(&eval, &example.snapshot.host_snapshot, /*off*/ session, mounted_tolerance());
        if !pending.is_empty() {
            session.note_window_tick_outcome(MOUNTED_WINDOW, true, preview_reply::TURN).expect("tessellations keep the window unfinished");
            session.note_window_extensions_in_flight(MOUNTED_WINDOW, pending.len(), preview_reply::TURN).expect("tessellations are in flight");
        }
        for handle in pending {
            preview_reply::deliver(geometry_owner(), session, (MOUNTED_WINDOW, MOUNTED_KIND), &handle, mounted_tolerance(), |_| {}).unwrap_or_else(|_| panic!("{}: {handle} tessellates", example.id));
        }
    }
    panic!("{}: no settled preview, status {}", example.id, session.status_json());
}

/// 🧾️ A drawn preview owes nothing: no latch, no outstanding answer, no pending geometry membership, every node counted done.
fn mounted_nothing_owed(session: &semio_os_flow::FlowEvalSession, example: &MountedExample) {
    let chain = session.preview_chain_status();
    let nodes = u32::try_from(example.snapshot.host_snapshot.widgets.len()).expect("node count");
    assert!(!chain.working && chain.in_flight == 0, "{}: the chain still works", example.id);
    assert_eq!(chain.units(), (nodes, nodes), "{}: published progress", example.id);
    assert!(chain.settled(), "{}: chain settled", example.id);
    assert!(!session.window_tick_owed(MOUNTED_WINDOW) && !session.window_tick_is_armed(MOUNTED_WINDOW) && session.window_extensions_in_flight(MOUNTED_WINDOW) == 0, "{}: window latch", example.id);
    assert!(session.baseline_capture_terminal_is_empty() && session.preview_retention_terminal_is_empty(), "{}: geometry membership", example.id);
    assert_eq!((session.preview_eval_status().in_flight, session.preview_tessellate_status().in_flight), (0, 0), "{}: extension answers", example.id);
}

/// ⚖️ `parry3d` reads the same extent from every delivered triangle soup.
fn mounted_oracle(session: &semio_os_flow::FlowEvalSession, example: &MountedExample) {
    let handles: Vec<String> = session.preview_mesh_handles().map(str::to_string).collect();
    for handle in handles {
        let mesh = session.preview_mesh(&handle).expect("resident mesh");
        if mesh.indices.len() < 3 {
            continue;
        }
        let (minimum, maximum) = bounds(&mesh.positions);
        let (_, oracle_minimum, oracle_maximum) = parry_oracle(&mesh.positions, &mesh.indices);
        for axis in 0..3 {
            assert!((minimum[axis] - oracle_minimum[axis]).abs() <= 1e-4 && (maximum[axis] - oracle_maximum[axis]).abs() <= 1e-4, "{}: parry3d extent of {handle}", example.id);
        }
    }
}

#[test]
fn every_example_first_one_settles_with_every_node_done_and_nothing_owed() {
    let _guard = exclusive();
    operators_installed();
    let law = mounted_law();
    let examples = mounted_examples();
    assert_eq!(law["first"]["example"].as_str(), Some(examples[0].id.as_str()), "the roster opens with the first example");
    let mut session = semio_os_flow::FlowEvalSession::new();
    mounted_settle(&mut session, &examples[0]);
    let nodes = u32::try_from(law["first"]["nodes"].as_u64().expect("node count")).expect("node count");
    assert_eq!(session.preview_chain_status().units(), (nodes, nodes));
    session.retire_cold();
    examples.into_iter().for_each(|example| example.snapshot.retire_cold());
}

/// 🧯️ A faulted evaluate reply answers its request: the window counts one reply less and the run can go on.
#[test]
fn every_example_faulted_evaluate_reply_leaves_its_window_uncounted() {
    use semio_framework_value::{DslValue, ToValue};
    let mut session = semio_os_flow::FlowEvalSession::new();
    session.note_window_tick_outcome(MOUNTED_WINDOW, true, preview_reply::TURN).expect("the window is unfinished");
    session.note_window_extensions_in_flight(MOUNTED_WINDOW, 2, preview_reply::TURN).expect("two evaluations are in flight");
    let mut payload = preview_reply::evaluation_payload((MOUNTED_WINDOW, MOUNTED_KIND), 1, "brep", DslValue::Null);
    payload.ok = false;
    payload.fault = Some(semio_framework::Fault::new(semio_framework::FaultOrigin::Plugin, semio_framework::FaultCode::new("extension.invoke-failed"), "refused").to_value());
    assert!(preview_reply::receive_evaluation(&mut session, payload).is_err(), "the fault is still raised");
    assert_eq!(session.window_extensions_in_flight(MOUNTED_WINDOW), 1);
    session.retire_cold();
}

/// 🔁️ partial answer → resume refused → the node holds no progress, so the next hop asks afresh without resume → completed;
/// and a node refused again before it completed ends in the localized refusal with nothing owed.
#[test]
fn every_example_refused_resume_evaluates_afresh_once_and_then_says_so() {
    use semio_framework_value::{DslValue, ToValue};
    use semio_s_artifact_procedural_3d_preview_eval::PREVIEW_EVAL_REFUSED;
    let law = mounted_law();
    let node = law["refusedResume"]["nodeHash"].as_u64().expect("node hash");
    let phase = law["refusedResume"]["partialPhase"].as_str().expect("partial phase").to_string();
    let message = law["refusedResume"]["faultMessage"].as_str().expect("fault message").to_string();
    let ask = |session: &mut semio_os_flow::FlowEvalSession| {
        preview_reply::drain_retirement(session);
        session.note_window_tick_outcome(MOUNTED_WINDOW, true, preview_reply::TURN).expect("the window is unfinished");
        session.note_window_extensions_in_flight(MOUNTED_WINDOW, 1, preview_reply::TURN).expect("one evaluation is in flight");
    };
    let answer = |done: bool, output: serde_json::Value| {
        let phase = if done { "complete" } else { phase.as_str() };
        preview_reply::evaluation_payload((MOUNTED_WINDOW, MOUNTED_KIND), node, "brep", preview_reply::evaluation_response(done, phase, (1, if done { 1 } else { 2 }), output))
    };
    let refusal = || {
        let mut payload = preview_reply::evaluation_payload((MOUNTED_WINDOW, MOUNTED_KIND), node, "brep", DslValue::Null);
        payload.ok = false;
        payload.fault = Some(semio_framework::Fault::new(semio_framework::FaultOrigin::Plugin, semio_framework::FaultCode::new("extension.invoke-failed"), message.clone()).to_value());
        payload
    };
    let mut session = semio_os_flow::FlowEvalSession::new();
    for completes_after_the_retry in [true, false] {
        ask(&mut session);
        preview_reply::receive_evaluation(&mut session, answer(false, serde_json::Value::Null)).expect("the partial answer folds");
        assert!(session.has_evaluation_progress(node), "the next hop would resume");
        ask(&mut session);
        preview_reply::receive_evaluation(&mut session, refusal()).expect("the refused resume is retried, not raised");
        assert!(!session.has_evaluation_progress(node), "the next hop asks afresh, without resume");
        assert!(session.window_tick_owed(MOUNTED_WINDOW) && session.window_extensions_in_flight(MOUNTED_WINDOW) == 0, "a fresh evaluate is owed");
        ask(&mut session);
        if completes_after_the_retry {
            preview_reply::receive_evaluation(&mut session, answer(true, serde_json::json!({}))).expect("the fresh evaluation completes");
            assert!(!session.has_evaluation_progress(node) && session.window_extensions_in_flight(MOUNTED_WINDOW) == 0, "settled");
            session.note_window_tick_outcome(MOUNTED_WINDOW, false, preview_reply::TURN).expect("the terminal hop");
        } else {
            let failure = preview_reply::receive_evaluation(&mut session, refusal()).expect_err("the second refusal is raised");
            assert_eq!(failure.primary_fault().expect("typed refusal").code.0, PREVIEW_EVAL_REFUSED);
            assert!(!session.window_tick_owed(MOUNTED_WINDOW) && session.window_extensions_in_flight(MOUNTED_WINDOW) == 0, "nothing is retried again");
        }
    }
    session.retire_cold();
}

#[test]
fn every_example_refusal_of_a_hop_has_a_bilingual_notice() {
    use semio_s_artifact_procedural_3d_preview_eval::{preview_eval_fault_notices, PREVIEW_EVAL_REFUSED};
    assert!(semio_framework::validate_fault_notices(&semio_framework::fault_notice_definitions(preview_eval_fault_notices())).is_empty());
    assert!(preview_eval_fault_notices().iter().any(|(code, _)| *code == PREVIEW_EVAL_REFUSED));
}

/// ⛔️ A retention that is never funded to release is refused after the idle bound and resumes once it is funded again.
#[test]
fn every_example_switch_that_stops_advancing_is_refused_and_resumes() {
    let _guard = exclusive();
    operators_installed();
    let examples = mounted_examples();
    let mut session = semio_os_flow::FlowEvalSession::new();
    mounted_settle(&mut session, &examples[0]);
    session.note_window_inputs_moved(MOUNTED_WINDOW, preview_reply::TURN).expect("the document moved");
    let mut caller = preview_reply::caller();
    let mut tick = semio_s_artifact_procedural_3d_preview_eval::MountedPreviewTick::default();
    let retaining = (0..preview_reply::TURN_LIMIT).any(|_| {
        mounted_turn(&mut caller, &mut tick, &mut session, &examples[1]);
        !session.preview_retention_terminal_is_empty()
    });
    assert!(retaining, "the replaced document leaves meshes to release");
    let starved = semio_framework_job::RetainedCloneGrant { maximum_items: 4096, maximum_capacity_bytes: 0, maximum_release_bytes: 0, ..preview_reply::TURN };
    let refused = (0..preview_reply::TURN_LIMIT).any(|_| caller.turn(starved, |cx| tick.advance_retention(&mut session, cx).map_err(Into::into)).is_err());
    assert!(refused && !session.preview_retention_terminal_is_empty(), "a stalled retention is refused and keeps its work");
    mounted_close(&mut caller, tick);
    let stock = caller.stock();
    caller.retire(stock);
    mounted_settle(&mut session, &examples[1]);
    session.retire_cold();
    examples.into_iter().for_each(|example| example.snapshot.retire_cold());
}

#[test]
fn every_example_settles_in_a_fresh_mounted_preview() {
    let _guard = exclusive();
    operators_installed();
    for example in mounted_examples() {
        let mut session = semio_os_flow::FlowEvalSession::new();
        mounted_settle(&mut session, &example);
        session.retire_cold();
        example.snapshot.retire_cold();
    }
}

#[test]
fn every_example_settles_after_every_other_in_one_session() {
    let _guard = exclusive();
    operators_installed();
    let examples = mounted_examples();
    let mut session = semio_os_flow::FlowEvalSession::new();
    for example in examples.iter().chain(examples.first()) {
        let turns = mounted_settle(&mut session, example);
        println!("[TURNS] {} replaced the previous example in {turns} turns", example.id);
    }
    session.retire_cold();
    examples.into_iter().for_each(|example| example.snapshot.retire_cold());
}

#[test]
fn every_example_settles_when_it_replaces_an_evaluation_under_way() {
    let _guard = exclusive();
    operators_installed();
    let examples = mounted_examples();
    let mut session = semio_os_flow::FlowEvalSession::new();
    for index in 0..examples.len() {
        mounted_settle(&mut session, &examples[index]);
        let replaced = &examples[(index + 1) % examples.len()];
        let mut caller = preview_reply::caller();
        let mut tick = semio_s_artifact_procedural_3d_preview_eval::MountedPreviewTick::default();
        for _ in 0..preview_reply::TURN_LIMIT {
            if mounted_turn(&mut caller, &mut tick, &mut session, replaced).is_some() || !session.preview_retention_terminal_is_empty() {
                break;
            }
        }
        mounted_claim(&session);
        mounted_close(&mut caller, tick);
        let stock = caller.stock();
        caller.retire(stock);
        mounted_settle(&mut session, &examples[(index + 2) % examples.len()]);
    }
    session.retire_cold();
    examples.into_iter().for_each(|example| example.snapshot.retire_cold());
}
//#endregion 🔖️MountedPreview
'''


def planned(tree):
    """🧾️ Every new file text of one tree, failing before any write."""
    out = {}
    tick = (tree / TICK).read_text()
    off = "preview_off: &[String]," in tick
    out[tree / TICK] = apply(apply(tick, TICK_EDITS, f"{tree}/{TICK}", "    settling: bool,"), BOUND_EDITS, f"{tree}/{TICK}", "PREVIEW_RETENTION_IDLE_TURNS")
    out[tree / SESSION] = apply((tree / SESSION).read_text(), SESSION_EDITS, f"{tree}/{SESSION}", "pub fn begin_preview_retention")
    out[tree / TOOL_RUN] = apply((tree / TOOL_RUN).read_text(), NOTICE_EDITS, f"{tree}/{TOOL_RUN}", "PREVIEW_EVAL_REFUSED")
    out[tree / EDITOR_WORK] = apply((tree / EDITOR_WORK).read_text(), surface_edits("Generation3dInstanceOperationOwner", "grant"), f"{tree}/{EDITOR_WORK}", "advance_retention")
    out[tree / VIEWER_WORK] = apply((tree / VIEWER_WORK).read_text(), surface_edits("Generation3dViewInstanceOperationOwner", "retained_grant"), f"{tree}/{VIEWER_WORK}", "advance_retention")
    out[tree / RECEIVE] = apply(apply((tree / RECEIVE).read_text(), RECEIVE_EDITS, f"{tree}/{RECEIVE}", "fault:Option<semio_framework::Fault>"), RECEIVE_REFUSAL_EDITS, f"{tree}/{RECEIVE}", "refusal:(usize,Option<bool>)")
    out[tree / LATCH] = append((tree / LATCH).read_text(), SETTLEMENT, "pub fn settle_refused_evaluation")
    out[tree / STATE] = apply((tree / STATE).read_text(), STATE_EDITS, f"{tree}/{STATE}", "pub refused_resumes:")
    out[tree / CONSTRUCTION] = apply((tree / CONSTRUCTION).read_text(), CONSTRUCTION_EDITS, f"{tree}/{CONSTRUCTION}", "refused_resumes:[0;8]")
    out[tree / ANSWER] = apply((tree / ANSWER).read_text(), ANSWER_EDITS, f"{tree}/{ANSWER}", "forget_refused_resume")
    out[tree / EDITOR_2D] = editor_2d((tree / EDITOR_2D).read_text(), f"{tree}/{EDITOR_2D}")
    out[tree / EDITOR_2D_APP] = apply((tree / EDITOR_2D_APP).read_text(), [("receiver:None,closing:false })", "receiver:None,refusal:(0,None),closing:false })")], f"{tree}/{EDITOR_2D_APP}", "refusal:(0,None)")
    out[tree / VIEWER_2D] = viewer_2d((tree / VIEWER_2D).read_text(), f"{tree}/{VIEWER_2D}")
    out[tree / VIEWER_2D_FACTORY] = apply((tree / VIEWER_2D_FACTORY).read_text(), [("receiver: None, registered: false,", "receiver: None, refusal: (0, None), registered: false,")], f"{tree}/{VIEWER_2D_FACTORY}", "refusal: (0, None)")
    out[tree / VIEWER] = apply((tree / VIEWER).read_text(), VIEWER_EDITS, f"{tree}/{VIEWER}", "preview_eval_fault_notices")
    request = (tree / REQUEST).read_text()
    if "orphaned:bool," not in request:
        for old, new in REQUEST_EDITS:
            once(request, old, f"{tree}/{REQUEST}")
            request = request.replace(old, new)
        out[tree / REQUEST] = request
    law = (tree / LANE_LAW).read_text()
    if "fn a_second_caller_waits_behind_the_pending_invocation" not in law:
        source = (TREES[0] / LANE_LAW).read_text()
        once(source, LANE_TEST, f"{TREES[0]}/{LANE_LAW}")
        start = source.index(LANE_TEST)
        body = source[start:source.index("\n}\n", start) + 3]
        anchor = "/// 🐘️ Steps of one microsecond"
        once(law, anchor, f"{tree}/{LANE_LAW}")
        out[tree / LANE_LAW] = law.replace(anchor, body + "\n" + anchor)
        out[tree / LANE_FIXTURE] = (TREES[0] / LANE_FIXTURE).read_text()
    main = (tree / MAIN).read_text()
    out[tree / MAIN] = apply(main, [('include!("📤️geometry-export/🦀️.rs");\n', 'include!("📤️geometry-export/🦀️.rs");\ninclude!("🔁️mounted-preview/🦀️.rs");\n')], f"{tree}/{MAIN}")
    out[tree / LAW] = LAW_TEXT.replace("/*off*/ ", "&[], " if off else "")
    out[tree / LAW_FIXTURE] = LAW_DATA
    return out


arguments = [argument for argument in sys.argv[1:] if argument != "--check"]
plans = [planned(pathlib.Path(tree)) for tree in (arguments or TREES)]
for plan in plans:
    for path, text in plan.items():
        changed = not path.exists() or path.read_text() != text
        if changed:
            print(("would write " if "--check" in sys.argv else "write ") + str(path).replace(str(HOME), "~"))
            if "--check" not in sys.argv:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text)
