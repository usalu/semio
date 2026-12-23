import sys,re
root=sys.argv[1]+"/🧰️framework/"
def edit(p,old,new):
    s=open(root+p,encoding="utf-8").read()
    if new in s: return
    assert s.count(old)==1,(p,old[:90],s.count(old))
    open(root+p,"w",encoding="utf-8").write(s.replace(old,new))
P="🛍️products/💻️os/🔨️modules/🔌️plugin/"
S="🛍️products/💻️os/🔨️modules/🏪️store/"
def taken(path,admission,take,err,owner):
    s=open(root+path,encoding="utf-8").read()
    head=f"OriginalConstructionStatus::Failed=>{{if !{take}{{return Ok(false)}}"
    bound=f"OriginalConstructionStatus::Failed=>{{let refusal={admission}.failure_refusal({owner});if !{take}{{return Ok(false)}}"
    s=s.replace(head,bound)
    parts=s.split(bound)
    assert len(parts)>1,(path,"arm")
    for i in range(1,len(parts)):
        j=parts[i].find(err)
        if 0<=j<120: parts[i]=parts[i][:j]+"Err(refusal.into())"+parts[i][j+len(err):]
    open(root+path,"w",encoding="utf-8").write(bound.join(parts))
taken(P+"👷️job/🛬️receiving/🏗️steps/🦀️.rs","admission","admission.take_failure_into_step(failure,cx)?",'Err(ValueError::invariant("original construction failed; its causes remain retained").into())','std::any::type_name::<O>()')
taken(S+"🔁️replay/🧬️supersession/🦀️.rs","admission","admission.take_failure_into_step(refusal,cx)?",'Err(invalid("original supersession construction was refused").into())','"supersession"')
taken("🛍️products/💻️os/🔨️modules/💡️inference/🎟️source/🦀️.rs","admission","admission.take_failure_into_step(failure,cx)?","Err(changed().into())",'"inference source"')
taken("🔨️modules/🛠️tool-machine/⌨️typing/✍️edit/🦀️.rs","admission","admission.take_failure_into_step(failure,cx)?","Err(invalid().into())",'"typing edit"')
taken(S+"🕰️history/🏁️replay/🦀️.rs","admission","admission.take_failure_into_step(failure,cx)?",'Err(invalid("completed replay construction was refused").into())','"completed replay"')
p=P+"🪟️window/🎚️config/📥️retained/📦️typed-pack-load/🛬️native/🦀️.rs"
edit(p,"OriginalConstructionStatus::Failed=>{if !self.admission.take_failure_into_step(&mut self.refusal,cx)?{return Ok(false)}","OriginalConstructionStatus::Failed=>{let refusal=self.admission.failure_refusal(\"saved Window\");if !self.admission.take_failure_into_step(&mut self.refusal,cx)?{return Ok(false)}")
edit(p,'self.resume=false;Err(invalid("original Window construction was refused").into())',"self.resume=false;Err(refusal.into())")
p=S+"🏗️initialization/🔁️replay/🦀️.rs"
edit(p,'Status::Failed=>{admission.take_failure_into_step(failure,cx)?;Err(semio_framework_value::ValueError::invariant("original construction failed; its complete causes are retained").into())}','Status::Failed=>{let refusal=admission.failure_refusal("replay initialization");admission.take_failure_into_step(failure,cx)?;Err(refusal.into())}')
p=P+"🌱️initialization/🌱️genesis/🦀️.rs"
edit(p,'Status::Failed=>{self.admission.take_failure_into_step(&mut self.failure,cx)?;Err(invalid("original Store construction failed; its complete causes are retained").into())}','Status::Failed=>{let refusal=self.admission.failure_refusal("Store genesis");self.admission.take_failure_into_step(&mut self.failure,cx)?;Err(refusal.into())}')
T=P+"⏯️tool-run/"
p=T+"🎞️tick/🎮️operations/🦀️.rs"
edit(p,' built_effect(cx,output,demand,|identity,effect|{if !effect.performed(1)?{return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original tool construction is not funded"))}construct(identity)})\n}',
 ''' let mut unfunded=false;
 match built_effect(cx,output,demand,|identity,effect|{if !effect.performed(1)?{unfunded=true;return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original tool construction is not funded"))}construct(identity)}){Err(_)if unfunded=>Ok(false),settled=>settled}
}''')
edit(p,' if cx.should_yield()||!cx.retained_work_can_enter(physical){return Ok(false)}\n let identity=cx.native_receiving_identity();',
 ''' if cx.should_yield(){return Ok(false)}
 if !cx.retained_work_can_enter(physical){return match semio_framework_job::turn_verdict(physical,cx.original_turn_ceiling().0,0){semio_framework_job::TurnVerdict::Wait=>Ok(false),semio_framework_job::TurnVerdict::Failed(refusal)=>Err(refusal.fault("tool run construction").into())}}
 let identity=cx.native_receiving_identity();''')
p=T+"📒️driver-and-ledger/🦀️.rs"
s=open(root+p,encoding="utf-8").read()
if "retirement_refused" not in s:
    a=s.index("let ceiling=cx.original_turn_ceiling().0;if !semio_framework_value::retained_clone::retained_clone_grant_admits(ceiling,demand){")
    b=s.index("\n",a)
    line=s[a:b]
    s=s[:a]+'''if let semio_framework_job::TurnVerdict::Failed(refusal)=semio_framework_job::turn_verdict(demand,cx.original_turn_ceiling().0,0){
            if self.retirement_refused&&!self.closing{return Ok(None);}
            self.retirement_refused=true;return Err(refusal.fault("tool run retirement").into());
        }'''+s[b:]
    print("replaced:",line)
    s=s.replace("    retiring_entries:Option<Box<ToolRunEntry<A>>>,\n","    retiring_entries:Option<Box<ToolRunEntry<A>>>,\n    retirement_refused:bool,\n",1)
    open(root+p,"w",encoding="utf-8").write(s)
p=T+"🧵️instance/👀️generation-watch-and-turn-driver/🦀️.rs"
edit(p,"if self.retire_tool_runs_until(cx)?{self.tool_runs.select_primary();return Ok(());}",
 "let retiring=match self.retire_tool_runs_until(cx){Ok(retiring)=>retiring,Err(failure)=>{self.report_tool_run_retirement_refusal(run,failure)?;true}};\n        if retiring{self.tool_runs.select_primary();return Ok(());}")
edit(p,"if let Some((_,progress))=self.tool_runs.take_original_receipt(){cx.consume_retained(progress)?;cx.consume_fuel(progress.copied_items as u64);}",
 "if self.tool_runs.original_receipt_fits(cx.retained_grant()){if let Some((_,progress))=self.tool_runs.take_original_receipt(){cx.consume_retained(progress)?;cx.consume_fuel(progress.copied_items as u64);}}")
edit(p,"    /// 🚰️ Retirement units until nothing retires,",
'''    /// 🫧️ Records on the run that a retired owner needs more than any turn grants; the owner stays retained and the actor keeps serving. A refusal no turn can carry stays terminal.
    fn report_tool_run_retirement_refusal(&mut self,run:u64,failure:semio_framework_job::OriginalTurnFailure)->Result<(),semio_framework_job::OriginalTurnFailure>{
        let Some(fault)=semio_framework_job::contained_fault(&failure)else{return Err(failure)};
        eprintln!("tool run {run} retirement refused: {}: {}",fault.code.0,fault.message);
        if self.tool_runs.select_run(run){if let Some(entry)=selected_entry_mut!(self.tool_runs){entry.framework_step(ToolRunStepKind::Danger,semio_framework_tool_run::TOOL_RUN_REASON_TURN_REFUSED,&[]);}}
        self.mark_tool_run_document_dirty();
        Ok(())
    }

    /// 🚰️ Retirement units until nothing retires,''')
p=T+"📒️driver-and-ledger/🦀️.rs"
edit(p,"    pub fn take_original_receipt(&mut self)->Option<(RetainedCloneGrant,RetainedCloneProgress)>{self.original_receipt.take()}\n",
 "    pub fn take_original_receipt(&mut self)->Option<(RetainedCloneGrant,RetainedCloneProgress)>{self.original_receipt.take()}\n    /// ⚖️ Whether the uncollected receipt fits the credit still open this turn; a larger one waits for its collector.\n    pub(super) fn original_receipt_fits(&self,open:RetainedCloneGrant)->bool{self.original_receipt.is_some_and(|(_,progress)|progress.fits(open))}\n") if False else None
s=open(root+p,encoding="utf-8").read()
if "original_receipt_fits" not in s:
    a=s.index("    pub fn retain_original_receipt(")
    s=s[:a]+"    /// ⚖️ Whether the uncollected receipt fits the credit still open this turn; a larger one waits for its collector.\n    pub fn original_receipt_fits(&self,open:RetainedCloneGrant)->bool{self.original_receipt.is_some_and(|(_,progress)|progress.fits(open))}\n"+s[a:]
    open(root+p,"w",encoding="utf-8").write(s)
edit(p,"            retiring_entries:None,entry_retirement:None,\n","            retiring_entries:None,entry_retirement:None,retirement_refused:false,\n")
edit(p,"if self.retirement_refused&&!self.closing{return Ok(Some(RetainedCloneStep::Progress(Default::default())));}","if self.retirement_refused&&!self.closing{return Ok(None);}") if "return Ok(Some(RetainedCloneStep::Progress(Default::default())));}\n            self.retirement_refused" in open(root+p,encoding="utf-8").read() else None
J="🔨️modules/🧵️job/"
edit(J+"🚧️turn-verdict/🦀️.rs",'#[cfg(test)]\n#[path="🧪️tests/🦀️.rs"]\nmod tests;','#[path="💉️injection/🦀️.rs"]\nmod injection;\npub use injection::{injected_fault,arm_fault_injections,FaultInjections,InjectionSite,FAULT_INJECTION_ENV};\n\n#[cfg(test)]\n#[path="🧪️tests/🦀️.rs"]\nmod tests;')
s=open(root+J+"🦀️.rs",encoding="utf-8").read()
if "injected_fault" not in s:
    s=s.replace("pub use turn_refusal::{contained_fault,","pub use turn_refusal::{injected_fault,arm_fault_injections,FaultInjections,InjectionSite,FAULT_INJECTION_ENV,contained_fault,",1); open(root+J+"🦀️.rs","w",encoding="utf-8").write(s)
W=P+"⚛️reactor/🔄️turn/"
edit(W+"⌨️command-ingress-turn/🦀️.rs","failure.plain_refusal().map(semio_framework_diagnostic::encode_fault_bytes)","semio_framework_job::contained_fault(failure).map(|fault|semio_framework_diagnostic::encode_fault_bytes(&fault))")
edit(W+"⌨️command-ingress-turn/🦀️.rs","refuses only its own command once that command's owners are retired: the revision conflict or a plain fault ({@link semio_framework_job::OriginalTurnFailure::plain_refusal}).","refuses only its own command once that command's owners are retired: the revision conflict or a contained fault ({@link semio_framework_job::contained_fault}).")
p=W+"🎨️dirty-surface-render/🦀️.rs"
edit(p,"match semio_plugin_runtime_ops::ops_surface_render::plugin_render_surface(runtime, instance, &surface_key,&mut |source,cx|grant.commit_source(source,cx),cx).await {",
 "let rendered=match semio_framework_job::injected_fault(semio_framework_job::InjectionSite::Surface,&surface_key){Some(fault)=>Err(fault.into()),None=>semio_plugin_runtime_ops::ops_surface_render::plugin_render_surface(runtime, instance, &surface_key,&mut |source,cx|grant.commit_source(source,cx),cx).await};\n                match rendered {")
edit(p,"""                    grant.cancel();
                    return Err(failure);""","""                    grant.cancel();
                    let Some(fault)=semio_framework_job::contained_fault(&failure)else{return Err(failure)};
                    effects.push(shell_fault_effect(instance,&fault));""")
p=P+"🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🔁️stall-witness-and-unit-advance/🦀️.rs"
edit(p,"            let stepped = self.tools.drive_typed_operation_worker(&self.mounted_policy, operation_id, cx);\n",
"""            let injected = self.tools.tool_operations.get(operation_id).and_then(|operation| semio_framework_job::injected_fault(semio_framework_job::InjectionSite::Command, &operation.verb));
            let stepped = match injected {
                Some(fault) => Err(fault.into()),
                None => self.tools.drive_typed_operation_worker(&self.mounted_policy, operation_id, cx),
            };
""")
p=P+"⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs"
edit(p,"match plugin_submit_media_export(runtime,instance_id,port,parent,revision,checkpoint,receiver,cx).await{",
 "let submitted=match semio_framework_job::injected_fault(semio_framework_job::InjectionSite::Media,port){Some(fault)=>Err(fault.into()),None=>plugin_submit_media_export(runtime,instance_id,port,parent,revision,checkpoint,receiver,cx).await};\n                match submitted{")
p=T+"🧵️instance/👀️generation-watch-and-turn-driver/🦀️.rs"
edit(p,"let outcome=if self.tool_runs.select_run(run){if self.refold_tool_run(cx)?{Ok(())}else{self.drive_selected_tool_run(cx).await}}else{Ok(())};",
 "let injected=self.tool_runs.entries.iter().find(|entry|entry.slot.run==run&&entry.slot.state==ToolRunState::Running).and_then(|entry|semio_framework_job::injected_fault(semio_framework_job::InjectionSite::ToolRun,&entry.tool_id));\n        let outcome=if let Some(fault)=injected{Err(fault.into())}else if self.tool_runs.select_run(run){if self.refold_tool_run(cx)?{Ok(())}else{self.drive_selected_tool_run(cx).await}}else{Ok(())};")
