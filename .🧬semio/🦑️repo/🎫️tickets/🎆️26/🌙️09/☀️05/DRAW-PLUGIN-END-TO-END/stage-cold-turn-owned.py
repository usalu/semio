from pathlib import Path
import difflib,re
root=Path.cwd().resolve();ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text();scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
for name in ("cold-authority-owner.DRAFT.patch","cold-authority-registry.DRAFT.patch","cold-fault-carrier.DRAFT.patch"):
 scope["changed_files"]((ticket/name).read_text())
p=(root/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/📥️cold-pair/🦀️.rs").resolve();old=scope["staged"][p];new=old
def edit(a,b):
 global new
 assert new.count(a)==1,(a[:120],new.count(a));new=new.replace(a,b)
a="    pub cold_witness: Option<semio_plugin_actor_host::cold_authority::ColdPairLoadingLease>,"
b=a+"\n    pub cold_fault: semio_plugin_actor_host::cold_fault::ColdFaultCarrier,\n    pub cold_terminal: semio_plugin_actor_host::cold_terminal::ColdTerminalSlot,\n    cold_attach_observed: bool,\n    pub cold_attached: bool,\n    pub cold_source: Option<semio_framework_job::OriginalSourceBinding>,\n    pub cold_reason: u8,\n    pub cold_outcome: u8,\n    pub cold_acknowledged: bool,\n    cold_cancel_observed: bool,\n    pub cold_cancel_requested: bool,\n    pub cold_result_ready: bool,\n    cold_resources_closed: bool,\n    pub cold_output: Option<Vec<u8>>,\n    cold_output_retirement: Option<semio_framework_value::retirement::controlled::ControlledRetirement<Vec<u8>>>,"
edit(a,b)
a="admitted: false, cold_witness: None, observed: None"
b="admitted: false, cold_witness: None, cold_fault: semio_plugin_actor_host::cold_fault::ColdFaultCarrier::new(), cold_terminal: semio_plugin_actor_host::cold_terminal::ColdTerminalSlot::new(), cold_attach_observed: false, cold_attached: false, cold_source: None, cold_reason: 0, cold_outcome: 0, cold_acknowledged: false, cold_cancel_observed: false, cold_cancel_requested: false, cold_result_ready: false, cold_resources_closed: false, cold_output: None, cold_output_retirement: None, observed: None"
edit(a,b)
a="    /// 🌀️ Records one poll's progress reading"
b="""    /// 🎟️ Marks Source custody before the first fallible cold-turn preparation.
    pub fn begin_cold_turn(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        cx.original_source_parent()?;
        if let Some(source)=self.cold_source { if !source.matches(cx) { return Err(semio_framework_value::ValueError::invariant("cold turn requires its original Source").into()); } return Ok(true); }
        let progress=semio_framework_value::RetainedCloneProgress { copied_items:1,copied_bytes:std::mem::size_of::<Option<semio_framework_job::OriginalSourceBinding>>(),..Default::default() };
        if cx.should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?;cx.consume_fuel(1);self.cold_source=Some(semio_framework_job::OriginalSourceBinding::borrow(cx));Ok(true)
    }

    /// 🪪️ Checks the source retained through final reply publication.
    pub fn validate_cold_turn(&self, cx: &semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        cx.original_source_parent()?;
        if self.cold_source.is_none_or(|source| !source.matches(cx)) { return Err(semio_framework_value::ValueError::invariant("cold turn requires its original Source").into()); }
        Ok(())
    }

    /// 📍️ Records a bounded inline turn phase without losing the previous owner.
    pub fn set_cold_phase(&mut self, field: u8, value: u8, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.validate_cold_turn(cx)?;
        let slot=match field { 0=>&mut self.cold_reason, 1=>&mut self.cold_outcome, _=>return Err(semio_framework_value::ValueError::invariant("unknown cold phase").into()) };
        if *slot!=0 { if *slot!=value { return Err(semio_framework_value::ValueError::invariant("cold phase changed after admission").into()); } return Ok(true); }
        if value==0 { return Err(semio_framework_value::ValueError::invariant("cold phase must be nonzero").into()); }
        let progress=semio_framework_value::RetainedCloneProgress { copied_items:1,copied_bytes:std::mem::size_of::<u8>(),..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?;cx.consume_fuel(1);*slot=value;Ok(true)
    }

    /// ✅️ Records acknowledgement or reply readiness as a paid inline phase.
    pub fn set_cold_flag(&mut self, field: u8, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.validate_cold_turn(cx)?;
        let slot=match field { 0=>&mut self.cold_acknowledged, 1=>&mut self.cold_result_ready, _=>return Err(semio_framework_value::ValueError::invariant("unknown cold flag").into()) };
        if *slot { return Ok(true); }
        let progress=semio_framework_value::RetainedCloneProgress { copied_items:1,copied_bytes:std::mem::size_of::<bool>(),..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?;cx.consume_fuel(1);*slot=true;Ok(true)
    }

    /// ♻️ Returns a prepared reply before replacing it after its activation closes.
    pub fn discard_cold_output(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.validate_cold_turn(cx)?;
        if self.cold_output_retirement.is_none() && self.cold_output.is_some() {
            let progress=semio_framework_value::RetainedCloneProgress { copied_items:1,copied_bytes:std::mem::size_of::<Option<Vec<u8>>>()+std::mem::size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<Vec<u8>>>>(),..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            cx.consume_retained(progress)?;cx.consume_fuel(1);self.cold_output_retirement=Some(semio_framework_value::retirement::controlled::ControlledRetirement::retain(self.cold_output.take().unwrap()));return Ok(false);
        }
        if let Some(retirement)=self.cold_output_retirement.as_mut() {
            if !retirement.terminal_is_empty() {
                let grant=cx.retained_grant();let Some((turn,work))=cx.with_original_effect(grant,|_,effect|retirement.step(grant.maximum_copy_bytes,effect))? else{return Ok(false)};
                cx.consume_work(work);if let semio_framework_value::RetainedWorkPoll::Complete(result)=turn{cx.consume_retained(result.result?.progress())?}return Ok(false);
            }
            let progress=semio_framework_value::RetainedCloneProgress { copied_items:1,copied_bytes:std::mem::size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<Vec<u8>>>>(),..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            cx.consume_retained(progress)?;cx.consume_fuel(1);self.cold_output_retirement=None;return Ok(false);
        }
        Ok(true)
    }

    /// 🚫️ Replaces an unreturned reply only after its original owner retires.
    pub fn switch_cold_not_live(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.validate_cold_turn(cx)?;
        if self.cold_reason==1 { return Ok(true); }
        if !self.discard_cold_output(cx)? { return Ok(false); }
        if !self.cold_fault.close(self.operation,cx)? { return Ok(false); }
        let progress=semio_framework_value::RetainedCloneProgress { copied_items:1,copied_bytes:std::mem::size_of::<u8>()+2*std::mem::size_of::<bool>(),..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?;cx.consume_fuel(1);self.cold_reason=1;self.cold_result_ready=false;self.cold_resources_closed=false;Ok(true)
    }

    /// 🛑️ Records the exact cancellation result before the original loan returns.
    pub fn try_cold_cancel(&mut self, cx: &mut semio_framework_job::StepContext<'_>, run: impl FnOnce(&mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.validate_cold_turn(cx)?;
        if self.cold_cancel_requested { return Ok(true); }
        if self.cold_cancel_observed {
            if cx.retirement_should_yield() || cx.fuel_remaining()==0 { return Ok(false); }
            cx.consume_fuel(1);self.cold_cancel_observed=false;self.cold_cancel_requested=true;return Ok(true);
        }
        let progress=semio_framework_value::RetainedCloneProgress { copied_items:1,copied_bytes:2*std::mem::size_of::<bool>(),..Default::default() };
        if cx.should_yield() || cx.fuel_remaining()<2 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?;cx.consume_fuel(1);let budget=cx.fuel_remaining()-1;
        let outcome=cx.with_original_work_loan(budget,u64::MAX,|loan|{let requested=run(loan)?;if requested{self.cold_cancel_observed=true;}Ok(requested)});
        if self.cold_cancel_observed { self.validate_cold_turn(cx)?;cx.consume_fuel(1);self.cold_cancel_observed=false;self.cold_cancel_requested=true; }
        outcome
    }

    /// 🧊️ Prepares bounded failure custody and the witness under the same retained Source.
    pub fn prepare_cold_witness(&mut self, live: Option<ActorInstanceLifetime>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if !self.admitted { return Err(semio_framework_value::ValueError::invariant("cold archive is not admitted").into()); }
        if !self.cold_fault.prepare(self.operation, cx)? { return Ok(false); }
        if !self.cold_terminal.open(self.operation, cx)? { return Ok(false); }
        self.issue_cold_witness(live, cx)
    }

    /// 🤝️ Attaches the exact prepared witness through the live resident runtime cell.
    pub fn attach_cold_witness<PA: semio_plugin_reactor_app::PluginApp>(&mut self, runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>, live: Option<ActorInstanceLifetime>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.cold_fault.validate(self.operation, cx)?;
        if self.cold_attached { return Ok(true); }
        if self.cold_attach_observed {
            if cx.retirement_should_yield() || cx.fuel_remaining()==0 { return Ok(false); }
            cx.consume_fuel(1);self.cold_attach_observed=false;self.cold_attached=true;return Ok(true);
        }
        if self.cold_witness.is_none() { return Err(semio_framework_value::ValueError::invariant("cold witness has not been prepared").into()); }
        let progress=semio_framework_value::RetainedCloneProgress { copied_items:1,copied_bytes:2*std::mem::size_of::<bool>(),..Default::default() };
        if cx.should_yield() || cx.fuel_remaining()<2 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?;cx.consume_fuel(1);let budget=cx.fuel_remaining()-1;
        let outcome=cx.with_original_work_loan(budget,u64::MAX,|loan| {
            let attached=semio_plugin_runtime_ops::ops_document::plugin_attach_cold_archive(runtime,self.cursor.lifetime,live,self.operation,&mut self.cold_witness,loan)?;
            if attached { self.cold_attach_observed=true; }
            Ok(attached)
        });
        if self.cold_attach_observed {
            self.cold_fault.validate(self.operation,cx)?;
            cx.consume_fuel(1);self.cold_attach_observed=false;self.cold_attached=true;
        }
        outcome
    }

    /// ♻️ Returns every owned cold turn capability in source order before finishing the pair.
    pub fn close_cold_turn(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if !self.cold_terminal.close(cx)? { return Ok(false); }
        if !self.retire_cold_witness(cx)? { return Ok(false); }
        if !self.retire_cold_gate(cx)? { return Ok(false); }
        if self.cold_attach_observed || self.cold_attached {
            self.validate_cold_turn(cx)?;
            let progress=semio_framework_value::RetainedCloneProgress { copied_items:1,copied_bytes:2*std::mem::size_of::<bool>(),..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            cx.consume_retained(progress)?;cx.consume_fuel(1);self.cold_attach_observed=false;self.cold_attached=false;return Ok(false);
        }
        if self.cold_resources_closed { return Ok(true); }
        if !self.cold_fault.close(self.operation, cx)? { return Ok(false); }
        let progress=semio_framework_value::RetainedCloneProgress { copied_items:1,copied_bytes:std::mem::size_of::<bool>(),..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?;cx.consume_fuel(1);self.cold_resources_closed=true;Ok(true)
    }

    /// 📤️ Transfers only the completed reply and releases its last Source binding.
    pub fn finish_cold_turn(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<(u8, Option<Vec<u8>>)>, semio_framework_job::OriginalTurnFailure> {
        self.validate_cold_turn(cx)?;
        if !self.cold_resources_closed || !self.cold_result_ready || self.cold_output_retirement.is_some() { return Err(semio_framework_value::ValueError::invariant("cold turn is not ready to finish").into()); }
        let kind=if self.cold_reason!=0 { 2 } else { self.cold_outcome };
        if !matches!(kind,1|2) || (kind==2)!=self.cold_output.is_some() { return Err(semio_framework_value::ValueError::invariant("cold turn reply does not match its outcome").into()); }
        let progress=semio_framework_value::RetainedCloneProgress { copied_items:1,copied_bytes:std::mem::size_of::<Option<Vec<u8>>>()*2+std::mem::size_of::<Option<semio_framework_job::OriginalSourceBinding>>()+2*std::mem::size_of::<u8>()+5*std::mem::size_of::<bool>(),..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(None); }
        cx.consume_retained(progress)?;cx.consume_fuel(1);
        let output=self.cold_output.take();self.cold_source=None;self.cold_reason=0;self.cold_outcome=0;self.cold_acknowledged=false;self.cold_cancel_observed=false;self.cold_cancel_requested=false;self.cold_result_ready=false;self.cold_resources_closed=false;
        Ok(Some((kind,output)))
    }

"""+a
edit(a,b)
a="    pub fn finish_load(&mut self, mut load: ColdDocumentPairLoad, result: Result<(), Vec<u8>>, live: Option<ActorInstanceLifetime>) -> ColdPairIngressStatus {"
b="""    /// 📤️ Publishes a prepared not-live receipt without discarding its original output owner.
    pub fn finish_not_live_retained(&mut self, pending: &mut ColdPairDocumentLoad, live: Option<ActorInstanceLifetime>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<ColdPairIngressStatus>, semio_framework_job::OriginalTurnFailure> {
        pending.validate_cold_turn(cx)?;
        let owner=pending.load.owner.borrow();let header=owner.header();let lifetime=header.lifetime;
        let index=Self::slot_index(lifetime);let cursor=header.cursor(header.page_count-1);
        if live==Some(lifetime) || self.slots[index].as_ref().is_none_or(|held| !Rc::ptr_eq(held,&pending.load.owner)) || !(owner.is_loading() || owner.is_closing()) || !pending.cold_resources_closed || !pending.cold_result_ready || pending.cold_reason!=1 || pending.cold_output.as_deref()!=Some(semio_plugin_actor_host::cold_early::NOT_LIVE) {
            return Err(semio_framework_value::ValueError::invariant("not-live receipt requires its exact retained pair and prepared output").into());
        }
        drop(owner);
        let progress=semio_framework_value::RetainedCloneProgress { copied_items:1,copied_bytes:2*std::mem::size_of::<Option<Vec<u8>>>()+std::mem::size_of::<Option<semio_framework_job::OriginalSourceBinding>>()+2*std::mem::size_of::<u8>()+6*std::mem::size_of::<bool>(),..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(None); }
        cx.consume_retained(progress)?;cx.consume_fuel(1);
        let fault=pending.cold_output.take().expect("validated not-live output");
        pending.load.owner.borrow_mut().mark_closing();pending.load.finished=true;
        pending.cold_source=None;pending.cold_reason=0;pending.cold_outcome=0;pending.cold_acknowledged=false;pending.cold_cancel_observed=false;pending.cold_cancel_requested=false;pending.cold_result_ready=false;pending.cold_resources_closed=false;
        Ok(Some(ColdPairIngressStatus::Fault{cursor,fault}))
    }

"""+a
edit(a,b)
patch="".join(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(p.relative_to(root)),tofile="b/"+str(p.relative_to(root))))
(ticket/"cold-turn-owned.DRAFT.patch").write_text(patch)
print("Cold pair turn-owned custody fields and ordered close staged.")
