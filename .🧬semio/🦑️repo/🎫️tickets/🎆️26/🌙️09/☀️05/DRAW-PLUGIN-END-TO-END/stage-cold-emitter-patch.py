from pathlib import Path
import difflib,re
ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text()
scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
scope["changed_files"]((ticket/"cold-archive-active.DRAFT.patch").read_text())
folder=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document")
paths={n:(folder/n).resolve() for n in ("🗺️archive-plan.rs","🪙️archive-plan-preparation.rs","🗺️archive-plan-emitter.rs")}
paths["ladder"]=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs").resolve()
original={p:scope["staged"].get(p,p.read_text()) for p in paths.values()}
updated=dict(original)
def edit(p,a,b,count=1):
 assert updated[p].count(a)==count,(p,a[:80],updated[p].count(a),count)
 updated[p]=updated[p].replace(a,b)
p=paths["🗺️archive-plan.rs"]
addon=(ticket/"cold-pair-plan-wire.rs").read_text().split("\n",1)[1]
updated[p]+="\n"+addon
p=paths["🪙️archive-plan-preparation.rs"]
edit(p,"pub struct ArchivePlanPreparation{snapshot:bool,","pub struct ArchivePlanPreparation{snapshot:bool,cold:bool,")
edit(p,"Self{snapshot,packet:Some(packet)","Self{snapshot,cold:false,packet:Some(packet)")
anchor="    pub fn is_ready(&self)->bool"
edit(p,anchor,"    pub fn new_cold(packet:PlanBytes)->Self{Self{snapshot:false,cold:true,packet:Some(packet),extension:None,capability:None,body:None}}\n"+anchor)
edit(p,"if self.snapshot{PlanBytes::snapshot_capability()}else{PlanBytes::capability()}","if self.cold{PlanBytes::cold_pair_capability()}else if self.snapshot{PlanBytes::snapshot_capability()}else{PlanBytes::capability()}",2)
p=paths["🗺️archive-plan-emitter.rs"]
edit(p,"pub struct ArchivePlanEmitter{snapshot:bool,","pub struct ArchivePlanEmitter{snapshot:bool,cold:bool,")
edit(p,"Self{snapshot:false,closing_scope:false,","Self{snapshot:false,cold:false,closing_scope:false,")
anchor="    /// 🖼️ Creates a plan scoped to the mounted snapshot read operation."
method="""    /// 🧊️ Creates a plan only for the exact attached signed cold-pair witness.
    pub fn new_cold(instance:u32,attachment:&crate::cold_attachment::ColdArchiveAttachment,resident:&crate::requests::ActivationLease,cx:&StepContext<'_>)->Result<Self,ValueError>{
        let operation=attachment.operation(instance,resident,cx).ok_or_else(||ValueError::invariant("cold pair plan witness is not live"))?;
        let mut emitter=Self::new(instance,1,cx)?;emitter.operation=operation;emitter.cold=true;Ok(emitter)
    }
"""
edit(p,anchor,method+anchor)
anchor="    pub fn step(&mut self,roots:&RootIndex,host:&Host,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{"
replacement="""    pub fn step(&mut self,roots:&RootIndex,host:&Host,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.cold{return Err(ValueError::invariant("cold pair plan requires its witness").into())}
        self.step_inner(roots,host,cx)
    }
    /// 🔒️ Revalidates the signed witness before each cold plan turn.
    pub fn step_cold(&mut self,roots:&RootIndex,host:&Host,attachment:&crate::cold_attachment::ColdArchiveAttachment,resident:&crate::requests::ActivationLease,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if !self.cold||attachment.operation(self.instance,resident,cx)!=Some(self.operation){return Err(ValueError::invariant("cold pair plan lost its resident witness").into())}
        self.step_inner(roots,host,cx)
    }
    fn step_inner(&mut self,roots:&RootIndex,host:&Host,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
"""
edit(p,anchor,replacement)
anchor="match root{Some(root)=>PlanBytes::root_funded(self.operation,self.ordinal as u64,root.digest,root.size,root.pages,effect),None=>PlanBytes::complete_funded(self.operation,roots.len()as u64,effect)}"
replacement="match (self.cold,root){(true,Some(root))=>PlanBytes::cold_pair_root_funded(self.operation,self.ordinal as u64,root.digest,root.size,root.pages,effect),(true,None)=>PlanBytes::cold_pair_complete_funded(self.operation,roots.len()as u64,effect),(false,Some(root))=>PlanBytes::root_funded(self.operation,self.ordinal as u64,root.digest,root.size,root.pages,effect),(false,None)=>PlanBytes::complete_funded(self.operation,roots.len()as u64,effect)}"
edit(p,anchor,replacement)
edit(p,"ArchivePlanPreparation::new(packet,self.snapshot)","if self.cold{ArchivePlanPreparation::new_cold(packet)}else{ArchivePlanPreparation::new(packet,self.snapshot)}")
p=paths["ladder"]
anchor="                            if !emitter.step(roots, &host, cx)? {"
replacement="""                            let complete = if active.cold_attachment.is_empty() { emitter.step(roots, &host, cx)? } else {
                                let resident = active.mounted_activation.as_ref().ok_or_else(|| missing("cold archive activation is absent"))?;
                                emitter.step_cold(roots, &host, &active.cold_attachment, resident, cx)?
                            };
                            if !complete {"""
edit(p,anchor,replacement)
anchor="                                active.blob_emitter = Some(semio_plugin_document_media::archive_plan_emitter::ArchivePlanEmitter::new(instance, active.operation, cx)?);"
replacement="""                                let emitter = if active.cold_attachment.is_empty() {
                                    semio_plugin_document_media::archive_plan_emitter::ArchivePlanEmitter::new(instance, active.operation, cx)?
                                } else {
                                    let resident = active.mounted_activation.as_ref().ok_or_else(|| missing("cold archive activation is absent"))?;
                                    semio_plugin_document_media::archive_plan_emitter::ArchivePlanEmitter::new_cold(instance, &active.cold_attachment, resident, cx)?
                                };
                                active.blob_emitter = Some(emitter);"""
edit(p,anchor,replacement)
root=Path.cwd().resolve()
patch="".join("".join(difflib.unified_diff(original[p].splitlines(keepends=True),updated[p].splitlines(keepends=True),fromfile="a/"+str(p.relative_to(root)),tofile="b/"+str(p.relative_to(root)))) for p in paths.values())
(ticket/"cold-archive-emitter.DRAFT.patch").write_text(patch)
print("Witness-gated signed cold plan emission staged.")
