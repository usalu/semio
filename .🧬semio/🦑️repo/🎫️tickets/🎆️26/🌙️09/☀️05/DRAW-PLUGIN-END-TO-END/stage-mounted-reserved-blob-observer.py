from pathlib import Path
import difflib,re,sys

ticket,plugin=map(Path,sys.argv[1:])
files={}
def edit(path,old,new):
    a,b=files.get(path,(path.read_text(),path.read_text()))
    assert b.count(old)==1,(path,old,b.count(old))
    files[path]=a,b.replace(old,new)

owner=plugin/"🧵️retained-command/🔄️full-operation/🦀️.rs"
edit(owner,"    pub reserved_producer: Option<ArtifactReservedToolJob>,",
    """    pub reserved_producer: Option<ArtifactReservedToolJob>,
    pub reserved_host_observer: Option<semio_plugin_decl_app::ArtifactReservedHostObserver>,""")
pattern = re.compile(r"(\breserved_producer\s*:\s*(?:None|Some\(job\)|job\.take\(\)|producer\.take\(\)|reserved_producer|Some\(reserved\)|Some\(producer\))\s*,)")
count=0
for path in plugin.rglob("*.rs"):
    prior,source=files.get(path,(path.read_text(),path.read_text()))
    def replace(match):
        global count
        count += 1
        return match.group(1)+"reserved_host_observer:None,"
    staged=pattern.sub(replace,source)
    if staged!=source:
        files[path]=prior,staged

edit(owner,'        if self.worker_retirement_pending() { return self.worker_retirement_demands(body); }','''        if self.worker_retirement_pending() { return self.worker_retirement_demands(body); }
        if let Some(observer) = &self.reserved_host_observer {
            return Ok(if observer.terminal_is_empty() { RetirementDemand { copy_bytes: size_of_val(&self.reserved_host_observer), depth: 1, ..Default::default() } }
                else { observer.retirement_demands() });
        }''')
edit(owner,'        if self.worker_retirement_pending() { return self.retire_worker_step(cx); }','''        if self.worker_retirement_pending() { return self.retire_worker_step(cx); }
        if let Some(observer) = self.reserved_host_observer.as_mut() {
            if observer.terminal_is_empty() {
                let copied_bytes = size_of_val(&self.reserved_host_observer);
                self.reserved_host_observer.take();
                return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes,..Default::default()}));
            }
            return observer.close_original(cx).map(|step| PluginLifecycleStep::Progress(step.progress()));
        }''')
edit(owner,'  if self.worker_retirement_pending(){return "its worker session, producer or refused admission"}',
'''  if self.worker_retirement_pending(){return "its worker session, producer or refused admission"}
  if self.reserved_host_observer.is_some(){return "its reserved host observer"}''')
edit(owner,'            && self.original_emission_caller.is_none() && self.original_emission_decoder.is_none() && self.original_emission_body.is_none()',
'''            && self.reserved_host_observer.is_none()
            && self.original_emission_caller.is_none() && self.original_emission_decoder.is_none() && self.original_emission_body.is_none()''')
edit(owner,'pub fn lease_retirement_ready(&self)->bool{self.stage==MountedTypedCommandFullOperationStage::Retiring&&',
     'pub fn lease_retirement_ready(&self)->bool{self.stage==MountedTypedCommandFullOperationStage::Retiring&&self.reserved_host_observer.is_none()&&')
drive=owner.parent/"🏭️producer/🦀️.rs"
edit(drive,' fn drive_original_producer(&mut self,cx:&mut semio_framework_job::StepContext<\'_>)->Result<PluginLifecycleStep,semio_framework_job::OriginalTurnFailure>{\n  let before=cx.retained_progress();let mut candidate=None;',
'''  /// 🔐️ Borrows the active reserved host port while the original mounted source remains current.
  pub fn visit_reserved_host_port<T>(&self,cx:&semio_framework_job::StepContext<'_>,
   visit: impl FnOnce(&dyn semio_plugin_decl_app::ArtifactReservedHostPort) -> T,
  ) -> Result<Option<T>,semio_framework_job::OriginalTurnFailure>{
   self.validate_original_producer_source(cx)?;
   Ok(self.reserved_host_observer.as_ref().and_then(|owner| owner.visit(visit)))
  }

  fn drive_original_producer(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<PluginLifecycleStep,semio_framework_job::OriginalTurnFailure>{
   let before=cx.retained_progress();let mut candidate=None;
   if let Some(producer)=self.reserved_producer.as_ref(){
    let had_observer=self.reserved_host_observer.is_some();
    let ready=producer.admit_host_observer(self.operation,&mut self.reserved_host_observer,cx)?;
    if !ready||(!had_observer&&self.reserved_host_observer.is_some()){
     return Ok(PluginLifecycleStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?));
    }
   }''')

for p,(a,b) in files.items():
    for line in b.splitlines():
        if "reserved_producer:" in line and "pub reserved_producer:" not in line:
            assert "reserved_host_observer:None," in line,(p,line[:300])
assert count>=12,count
output="".join("".join(difflib.unified_diff(a.splitlines(keepends=True),b.splitlines(keepends=True),fromfile=f"a/{p}",tofile=f"b/{p}")) for p,(a,b) in sorted(files.items()))
(ticket/"mounted-reserved-blob-observer.DRAFT.patch").write_text(output)
print(len(files),"files",count,"constructors")
