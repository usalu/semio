import pathlib, shutil
h=pathlib.Path.home()/".rb"; w=h/"work/trace-retire"
L="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
S="🧰️framework/🔨️modules/⏯️tool-run/🗄️trace-store"
def stage(rel):
    for side in ("base","new"):
        p=w/side/rel
        if not p.exists():
            p.parent.mkdir(parents=True,exist_ok=True); shutil.copyfile(h/"rm"/rel,p)
    return w/"new"/rel
def edit(rel,pairs):
    p=stage(rel); t=p.read_text()
    for a,b in pairs:
        assert t.count(a)==1,(rel[-70:],a[:90],t.count(a)); t=t.replace(a,b)
    p.write_text(t)
FUNDED=f"{S}/🎟️funded/🦀️.rs"
edit(FUNDED,[
("use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ","use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, "),
("""    /// 📏️ Quotes exactly one structural reservation, source advance, or retired trace page.""","""    /// 🧹️ The grant the next step of a release of the whole store needs; the default once nothing is left.
    pub fn release_demand(&self) -> Result<RetirementDemand, ValueError> {
        if let Some(c) = self.compaction.first() {
            return Ok(close_quote(&c.data)?.map_or_else(|| self.compaction_release_demand(), |(_, demand)| demand));
        }
        Ok(close_quote(&self.data)?.map_or_else(Default::default, |(_, demand)| demand))
    }

    /// 🫗️ Releases as many records and pages as the grant and `more` allow and answers one receipt for the whole portion.
    /// What is released is gone, so only a store whose run draws no trace any more is released.
    pub fn release_portion(&mut self, effect: &mut RetainedAllocationEffect<'_>, more: &mut dyn FnMut() -> bool) -> Result<RetainedCloneProgress, ValueError> {
        let grant = effect.grant();
        let (mut total, mut steps) = (RetainedCloneProgress::default(), 0_usize);
        loop {
            let left = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes.saturating_sub(total.copied_bytes), maximum_release_bytes: grant.maximum_release_bytes.saturating_sub(total.released_bytes), ..grant };
            let demand = self.release_demand()?;
            if demand == RetirementDemand::default() || !retained_clone_grant_admits(left, demand) {
                break;
            }
            let progress = {
                let mut step = effect.nested(left);
                if let Some(c) = self.compaction.first_mut() {
                    match close_quote(&c.data)? {
                        Some((stage, demand)) => close(&mut c.data, stage, demand, &mut step)?,
                        None if perform(&mut step, demand)? => {
                            self.compaction = Vec::new();
                            self.retiring = false;
                            receipt(demand.copy_bytes, 0, demand.release_bytes)
                        }
                        None => Default::default(),
                    }
                } else if let Some((stage, demand)) = close_quote(&self.data)? {
                    close(&mut self.data, stage, demand, &mut step)?
                } else {
                    Default::default()
                }
            };
            if progress == RetainedCloneProgress::default() {
                break;
            }
            total = RetainedCloneProgress { copied_items: 1, copied_bytes: total.copied_bytes + progress.copied_bytes, retained_capacity_bytes: 0, released_bytes: total.released_bytes + progress.released_bytes };
            steps += 1;
            if steps % 32 == 0 && !more() {
                break;
            }
        }
        Ok(total)
    }

    /// 📏️ Quotes exactly one structural reservation, source advance, or retired trace page."""),
])
edit(f"{S}/🎟️funded/🧪️tests/🦀️.rs",[
("""fn identity() -> ToolRunIdentity {""","""/// ⚖️ LAW: the preview of a published run, 265852 records, is released in at most 512 portions under the turn grant of the
/// interactive component, every released byte receipted and none left.
#[test]
fn a_released_preview_leaves_in_portions_and_returns_every_byte() {
    let mut store = ToolRunTraceStore::new(identity());
    for key in 0..265_852_u64 {
        store.data.replace(key, ToolRunTraceRecord { verdict: ToolRunVerdict::Success, reason: 1, subject: ToolRunTraceSubject::Entity { entity: key }, stamp: key }, false);
    }
    let mut bank = effect_harness::bank();
    let (mut turns, mut released) = (0_usize, 0_usize);
    while store.release_demand().unwrap() != RetirementDemand::default() {
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
        let ((poll, _), heap) = effect_harness::measured(|| {
            bank.run(grant, 1 << 20, |effect| {
                let boundary = effect.performed_boundary();
                let result = store.release_portion(effect, &mut || true);
                let work = effect.performed_since(boundary).unwrap();
                semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result, work })
            })
        });
        let semio_framework_value::RetainedWorkPoll::Complete(turn) = poll else { panic!("a portion is one turn") };
        assert_ne!(bank.take_admitted(), Some(false));
        let progress = turn.result.expect("portion");
        assert!(progress != RetainedCloneProgress::default(), "portion {turns} released nothing");
        assert_eq!(heap, (0, progress.released_bytes));
        bank.post(progress, grant, heap);
        released += progress.released_bytes;
        turns += 1;
        assert!(turns <= 512, "after {turns} portions records are left");
    }
    eprintln!("265852 records released in {turns} portions, {released} bytes");
    assert_eq!(effect_harness::measured(|| drop(store)).1, (0, 0));
}

fn identity() -> ToolRunIdentity {"""),
])
D=f"{L}/⏯️tool-run/📒️driver-and-ledger/🦀️.rs"
edit(D,[
("""    pub original_receipt: Option<(RetainedCloneGrant,RetainedCloneProgress)>,
""","""    pub original_receipt: Option<(RetainedCloneGrant,RetainedCloneProgress)>,
    /// 🫗️ Previews no window draws any more, released a portion a turn beside whatever the runs do.
    pub released_traces: [Option<semio_framework_tool_run::ToolRunTraceStore>; TOOL_RUN_RELEASING_TRACES],
"""),
("""            original_receipt: None,
""","""            original_receipt: None,
            released_traces: Default::default(),
"""),
("""    /// 👑️ The primary run: the non-terminal mutating run""","""    /// 🫗️ Moves the preview of every published run out of its entry, keeping the records its panel lists. A run whose
    /// preview finds no free place keeps it until one is free.
    pub fn detach_released_traces(&mut self) {
        for entry in self.entries.iter_mut() {
            if !(entry.definition.mutating && entry.slot.state == ToolRunState::Finalized) || entry.trace.is_empty() {
                continue;
            }
            let Some(place) = self.released_traces.iter_mut().find(|place| place.is_none()) else { return };
            entry.kept_trace = entry.recent_trace.iter().filter_map(|key| entry.trace.record(*key).map(|record| (*key, *record))).collect();
            *place = Some(std::mem::replace(&mut entry.trace, semio_framework_tool_run::ToolRunTraceStore::new(entry.identity)));
        }
    }

    /// 🫗️ One portion of one detached preview: as much as the turn's grant and [`TOOL_RUN_TRACE_RELEASE_WALL_US`] allow,
    /// paid as one receipt. `None` when nothing is detached.
    pub fn release_trace_portion(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<RetainedCloneStep>, semio_framework_job::OriginalTurnFailure> {
        let Some(place) = self.released_traces.iter_mut().find(|place| place.is_some()) else { return Ok(None) };
        let grant = cx.retained_grant();
        if cx.should_yield() || grant.maximum_items == 0 {
            return Ok(Some(RetainedCloneStep::Progress(Default::default())));
        }
        let until = cx.now_us().map(|now| now.saturating_add(TOOL_RUN_TRACE_RELEASE_WALL_US));
        let trace = place.as_mut().expect("the found place holds a preview");
        let Some((portion, performed)) = cx.with_original_effect(grant, |cx, effect| trace.release_portion(effect, &mut || until.is_some_and(|until| cx.now_us().is_some_and(|now| now < until))))? else {
            return Ok(Some(RetainedCloneStep::Progress(Default::default())));
        };
        let mut progress = portion?;
        if trace.release_demand()? == RetirementDemand::default() {
            *place = None;
            progress.copied_items = 1;
        }
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX).max(progress.copied_items as u64));
        cx.consume_retained(progress)?;
        Ok(Some(RetainedCloneStep::Progress(progress)))
    }

    /// 👑️ The primary run: the non-terminal mutating run"""),
("""        self.retiring_entries.is_some()||self.entry_retirement.is_some()||self.entries.iter().any(|entry|entry.native.close_requested())""",
 """        self.released_traces.iter().any(Option::is_some)||self.entries.iter().any(|entry|entry.definition.mutating&&entry.slot.state==ToolRunState::Finalized&&!entry.trace.is_empty())||self.retiring_entries.is_some()||self.entry_retirement.is_some()||self.entries.iter().any(|entry|entry.native.close_requested())"""),
("""    pub fn retirement_demands(&self,store:&ArtifactStore<A::Snapshot,A::Mutation>,body:usize)->Result<RetirementDemand,ValueError>{
""","""    pub fn retirement_demands(&self,store:&ArtifactStore<A::Snapshot,A::Mutation>,body:usize)->Result<RetirementDemand,ValueError>{
        if self.closing{if let Some(trace)=self.released_traces.iter().flatten().next(){let demand=trace.release_demand()?;return Ok(if demand==RetirementDemand::default(){RetirementDemand{copy_bytes:size_of::<Option<semio_framework_tool_run::ToolRunTraceStore>>(),depth:1,..Default::default()}}else{demand});}}
"""),
("""        if self.has_original_receipt(){return Ok(Some(RetainedCloneStep::Progress(Default::default())));}
""","""        if self.has_original_receipt(){return Ok(Some(RetainedCloneStep::Progress(Default::default())));}
        if self.closing{if let Some(step)=self.release_trace_portion(cx)?{return Ok(Some(step));}}
"""),
("""                self.entry_retirement=Some(ToolRunEntryRetirement::capture(original));""","""                let mut original=original;
                if !original.trace.is_empty(){if let Some(place)=self.released_traces.iter_mut().find(|place|place.is_none()){*place=Some(std::mem::replace(&mut original.trace,semio_framework_tool_run::ToolRunTraceStore::new(original.identity)));}}
                self.entry_retirement=Some(ToolRunEntryRetirement::capture(original));"""),
("""        self.retiring_entries.is_none()&&self.entry_retirement.is_none()&&ledger_backing_is_empty""","""        self.released_traces.iter().all(Option::is_none)&&self.retiring_entries.is_none()&&self.entry_retirement.is_none()&&ledger_backing_is_empty"""),
])
edit(f"{L}/⏯️tool-run/⏱️limits-and-job-slot/🦀️.rs",[
("""pub const TOOL_RUN_TRACE_STALL_REFRESHES: u8 = 4;
""","""pub const TOOL_RUN_TRACE_STALL_REFRESHES: u8 = 4;

/// 🫗️ How many detached previews can be on their way out at once.
pub const TOOL_RUN_RELEASING_TRACES: usize = 4;

/// ⏱️ The wall time one portion of a detached preview may take of a turn.
pub const TOOL_RUN_TRACE_RELEASE_WALL_US: u64 = 4_000;
"""),
])
edit(f"{L}/⏯️tool-run/🧵️instance/👀️generation-watch-and-turn-driver/🦀️.rs",[
("""        self.drain_tool_run_port();
        let deadline=cx.deadline_us();""","""        self.drain_tool_run_port();
        self.tool_runs.detach_released_traces();
        self.tool_runs.release_trace_portion(cx)?;
        let deadline=cx.deadline_us();"""),
])
E=f"{L}/⏯️tool-run/🔁️refold-finalize-and-entry/🦀️.rs"
edit(E,[
("""    pub recent_trace: std::collections::VecDeque<u64>,
""","""    pub recent_trace: std::collections::VecDeque<u64>,
    /// 🗒️ The records the panel lists, kept once the preview itself is released.
    pub kept_trace: Vec<(u64, semio_framework_tool_run::ToolRunTraceRecord)>,
"""),
])
edit(f"{L}/⏯️tool-run/🧵️instance/🚀️action-dispatch-and-start/🦀️.rs",[
("""            recent_trace: std::collections::VecDeque::with_capacity(TOOL_RUN_PANEL_TRACE_ROWS),""","""            recent_trace: std::collections::VecDeque::with_capacity(TOOL_RUN_PANEL_TRACE_ROWS),
            kept_trace: Vec::new(),"""),
])
edit(f"{L}/⏯️tool-run/♻️retirement/📒️entry/🦀️.rs",[
("""trace:ToolRunTraceStore,recent_trace:std::collections::VecDeque<u64>,""","""trace:ToolRunTraceStore,recent_trace:std::collections::VecDeque<u64>,kept_trace:Vec<(u64,semio_framework_tool_run::ToolRunTraceRecord)>,"""),
("""trace,recent_trace,counters,steps,checkpoint,announced,port});""","""trace,recent_trace,kept_trace,counters,steps,checkpoint,announced,port});"""),
("""refold,trace,recent_trace,stage:_""","""refold,trace,recent_trace,kept_trace,stage:_"""),
("""let metadata=Metadata{tool_id,actor,definition,settings_values,window,window_bodies,payload,trace_keys,entity_marks,entities,trace,recent_trace,counters""","""let metadata=Metadata{tool_id,actor,definition,settings_values,window,window_bodies,payload,trace_keys,entity_marks,entities,trace,recent_trace,kept_trace,counters"""),
])
edit(f"{L}/⏯️tool-run/🪧️panel-groups/🦀️.rs",[
("""        let Some(record) = entry.trace.record(*key) else { continue };""","""        let Some(record) = entry.trace.record(*key).or_else(|| entry.kept_trace.iter().find(|(kept, _)| kept == key).map(|(_, record)| record)) else { continue };"""),
])
# completions and results ride along with a tool run's receipt
O=f"{L}/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs"
p=stage(O); t=p.read_text()
a=t.index("    match app.take_reserved_commit_outcome()"); b=t.index("    if let Some(pages) = pages {\n        output.typed_operation_pages")
outcome=t[a:b]
t=t[:a]+"    push_typed_operation_outcome(app, &mut output);\n"+t[b:]
c=t.index("    if let Some(completion) = ::semio_framework_async::poll::resolve_ready(app.take_typed_operation_completion())? {"); d=t.index("    let leftover = push_typed_operation_ui_progress(app, &mut output);\n    app.publish_local_interaction_query_reply")
completion=t[c:d]
t=t[:c]+"    push_typed_operation_completion(app, &mut output)?;\n"+t[d:]
old="""/// 🚰️ A tool run retiring its owners posts a receipt on every turn, for as many turns as it has owners: what the app owes the
/// screen leaves beside that receipt instead of waiting for the last one.
fn push_tool_run_ui_progress<PA: PluginApp>(app: &mut PA, output: &mut PluginExchangeOutput) -> Option<TypedOperationLeftover> {
    if output.tool_run_receipt.is_none() {
        return None;
    }
    push_typed_operation_ui_progress(app, output)
}
"""
assert t.count(old)==1
new="""/// 📮️ Frames the result of a finished command that the app holds for its host.
fn push_typed_operation_outcome<PA: PluginApp>(app: &mut PA, output: &mut PluginExchangeOutput) {
"""+outcome+"""}
/// 🏁️ Frames the completion of a finished typed operation.
fn push_typed_operation_completion<PA: PluginApp>(app: &mut PA, output: &mut PluginExchangeOutput) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
"""+completion+"""    Ok(())
}
/// 🚰️ A tool run retiring its owners posts a receipt on every turn, for as many turns as it has owners: results, completions
/// and what the app owes the screen leave beside that receipt instead of waiting for the last one.
fn push_beside_tool_run_receipt<PA: PluginApp>(app: &mut PA, output: &mut PluginExchangeOutput) -> Result<Option<TypedOperationLeftover>, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    if output.tool_run_receipt.is_none() {
        return Ok(None);
    }
    push_typed_operation_outcome(app, output);
    push_typed_operation_completion(app, output)?;
    Ok(push_typed_operation_ui_progress(app, output))
}
"""
t=t.replace(old,new)
x="let leftover=if pages.is_some(){push_tool_run_ui_progress(app,&mut output)}else{None};"
assert t.count(x)==1; t=t.replace(x,"let leftover=if pages.is_some(){push_beside_tool_run_receipt(app,&mut output)?}else{None};")
y="let leftover = if pages.is_some() { push_tool_run_ui_progress(app, &mut output) } else { None };"
assert t.count(y)==1; t=t.replace(y,"let leftover = if pages.is_some() { push_beside_tool_run_receipt(app, &mut output)? } else { None };")
p.write_text(t)
# the preview law no longer finds the records in the run's store once the run is published
edit(f"{L}/🧪️tests/🔬️tool-run-part-1/👻️finalized-preview-and-dismiss/🦀️.rs",[
("""    assert_eq!(app.tool_runs.trace().expect("trace").len(), records, "the panel still reads the run's records");
""","""    assert!(app.tool_runs.trace().expect("trace").len() < records, "the published run's preview is on its way out");
"""),
])
