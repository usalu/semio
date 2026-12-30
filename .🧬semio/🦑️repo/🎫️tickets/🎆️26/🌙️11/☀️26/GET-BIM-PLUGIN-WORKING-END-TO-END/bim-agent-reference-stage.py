from pathlib import Path
from difflib import unified_diff
from hashlib import sha256
import re
root=Path(__file__).resolve().parents[7]
parent=Path(__file__).with_name('bim-funded-reference.patch')
assert sha256(parent.read_bytes()).hexdigest()=='aba9667dcc2ed5d566d7813c9abababdc801409d253da19d4d1191cc87282b12'
patch=parent.read_text().splitlines(keepends=True)
projected={};i=0
while i<len(patch):
 if not patch[i].startswith('--- a/'):
  i+=1;continue
 path=patch[i][6:].rstrip('\n');i+=2
 before=(root/path).read_text();old=before.splitlines(keepends=True);result=[];cursor=0
 while i<len(patch) and not patch[i].startswith('--- a/'):
  if not patch[i].startswith('@@ '):i+=1;continue
  match=re.match(r'@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@',patch[i]);assert match,patch[i]
  start=int(match.group(1))-1;result.extend(old[cursor:start]);cursor=start;i+=1
  while i<len(patch) and not patch[i].startswith(('@@ ','--- a/')):
   line=patch[i];kind=line[0];body=line[1:]
   if kind in ' -':assert old[cursor]==body,(path,cursor,line);cursor+=1
   if kind in ' +':result.append(body)
   i+=1
 result.extend(old[cursor:]);projected[path]=''.join(result)
files={}
def get(path):
 path=str(path)
 if path not in files:
  before=projected.get(path)
  if before is None:before=(root/path).read_text()
  files[path]=[before,before]
 return files[path][1]
def put(path,text):files[str(path)][1]=text
def rep(text,old,new,count=1):
 assert text.count(old)==count,(old,text.count(old),count)
 return text.replace(old,new)
p=Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin')
path=p/'🎮️command/🎟️typed/🦀️.rs'
s=get(path)
needle=' pub preview_frontier: Option<[u64; 4]>,'
s=rep(s,needle,needle+"""
 pub preview_reference_view:ManuallyDrop<Option<semio_plugin_decl_emission::ViewLease>>,
 pub preview_reference_view_bound:bool,
 pub preview_reference_capture:ManuallyDrop<Option<Box<dyn semio_plugin_window_config::OriginalWindowReferenceCapture>>>,
 pub preview_reference_authority:ManuallyDrop<Option<semio_plugin_window_config::WindowConfigAuthority>>,
 pub preview_reference_construction:OriginalConstructionAdmission,
 pub preview_reference_retirement:RetainedCloneClose,
 pub preview_reference_ready:bool,""")
needle='preview_sealed_context:ManuallyDrop::new(None),preview_frontier:None,'
s=rep(s,needle,needle+'preview_reference_view:ManuallyDrop::new(None),preview_reference_view_bound:false,preview_reference_capture:ManuallyDrop::new(None),preview_reference_authority:ManuallyDrop::new(None),preview_reference_construction:Default::default(),preview_reference_retirement:Default::default(),preview_reference_ready:false,')
needle='||self.runtime_input.is_some()||self.command.is_some()||self.admission.is_some()||self.preview_admission.is_some()||self.preview_context.is_some()||self.preview_sealed_context.is_some()'
s=rep(s,needle,needle+'||self.preview_reference_view.is_some()||self.preview_reference_capture.is_some()||self.preview_reference_authority.is_some()||!self.preview_reference_construction.terminal_is_empty()||!self.preview_reference_retirement.is_empty()',2)
needle=' /// 📥️ The fixed source is funded before its producer attaches any command or wire owner.'
methods=""" /// 🪟️ Borrows the exact preview view across re-decoded caller turns.
 pub fn preview_reference_view(&self)->Option<&semio_framework::ViewModel>{
  self.preview_reference_view.as_deref().or_else(||self.preview_context.as_ref().and_then(|context|context.view_state.as_deref())).or_else(||self.preview_sealed_context.as_ref().and_then(|context|context.get().view_state.as_deref()))
 }
 /// 🪪️ Admits one view lease and rejects a different caller context before capture or handoff.
 pub fn prepare_preview_reference_view(&mut self,view:Option<&std::sync::Arc<semio_framework::ViewModel>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;
  if self.preview_reference_view_bound {
   if self.preview_reference_view()!=view.map(|view|view.as_ref()){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"preview reference view changed across original turns").into())}
   return Ok(true)
  }
  let d=RetirementDemand{copy_bytes:2*size_of::<Option<semio_plugin_decl_emission::ViewLease>>()+size_of::<bool>(),depth:1,..Default::default()};
  stepped(cx,self,|source|&mut source.construction,d,|source|{*source.preview_reference_view=view.cloned().map(semio_plugin_decl_emission::ViewLease::new);source.preview_reference_view_bound=true;Ok(receipt(d))})?;
  Ok(self.preview_reference_view_bound)
 }
 /// ♻️ Returns the captured reference authority after its immutable snapshot enters the preview context.
 pub fn retire_preview_reference_authority(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;let body=self.body.ok_or_else(refused)?;
  if !self.preview_reference_retirement.is_empty(){let d=self.preview_reference_retirement.demands(body)?;retired(cx,d,|effect|plugin_settle_value(self.preview_reference_retirement.step_granted(body,effect)))?;return Ok(false)}
  if self.preview_reference_authority.is_some(){let d=self.preview_reference_retirement.next_owner_demands::<semio_plugin_window_config::WindowConfigAuthority>(true,&None,body)?;retired(cx,d,|effect|Ok(self.preview_reference_retirement.begin_granted(&mut self.preview_reference_authority,effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default()))))?;return Ok(false)}
  Ok(true)
 }
 /// 🪟️ Releases a fully closed reference-capture shell in the same original receiving turn.
 pub fn release_preview_reference_capture(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;let Some(capture)=self.preview_reference_capture.as_ref() else{return Ok(true)};
  if !capture.terminal_is_empty(){return Err(refused().into())}
  let d=capture.release_demands();retired(cx,d,|_|{self.preview_reference_capture.take();Ok(RetainedCloneStep::Complete(receipt(d)))})?;Ok(self.preview_reference_capture.is_none())
 }
"""
s=rep(s,needle,methods+needle)
needle='if !self.retirement.is_empty(){return self.retirement.demands(body)}if self.result.is_some()'
replacement='''if let Some(capture)=self.preview_reference_capture.as_ref(){return if capture.terminal_is_empty(){Ok(capture.release_demands())}else{capture.close_demands()}}if !self.preview_reference_retirement.is_empty(){return self.preview_reference_retirement.demands(body)}if self.preview_reference_authority.is_some(){return self.preview_reference_retirement.next_owner_demands::<semio_plugin_window_config::WindowConfigAuthority>(true,&None,body)}if !self.preview_reference_construction.terminal_is_empty(){return Ok(self.preview_reference_construction.close_demand())}if !self.retirement.is_empty(){return self.retirement.demands(body)}if self.preview_reference_view.is_some(){return self.retirement.next_owner_demands::<semio_plugin_decl_emission::ViewLease>(true,&None,body)}if self.result.is_some()'''
s=rep(s,needle,replacement)
needle='''if self.registration.is_none()&&self.wire.is_none()&&self.runtime_input.is_none()&&self.command.is_none()&&self.admission.is_none()&&self.preview_admission.is_none()&&self.preview_context.is_none()&&self.preview_sealed_context.is_none()&&self.metadata.is_none()&&self.result.is_none()&&self.retirement.is_empty()'''
s=rep(s,needle,needle+'&&self.preview_reference_view.is_none()&&self.preview_reference_capture.is_none()&&self.preview_reference_authority.is_none()&&self.preview_reference_retirement.is_empty()&&self.preview_reference_construction.terminal_is_empty()')
needle='''  let d=self.close_demands()?;let body=self.body.unwrap_or(0);
  retired(cx,d,|effect|{'''
replacement="""  let d=self.close_demands()?;let body=self.body.unwrap_or(0);
  if let Some(capture)=self.preview_reference_capture.as_mut(){
   if !capture.terminal_is_empty(){cx.with_original_retirement(|cx|capture.close_step(cx))?;}else{retired(cx,d,|_|{self.preview_reference_capture.take();Ok(RetainedCloneStep::Complete(receipt(d)))})?;}
   return Ok(false)
  }
  if !self.preview_reference_retirement.is_empty(){retired(cx,d,|effect|plugin_settle_value(self.preview_reference_retirement.step_granted(body,effect)))?;return Ok(false)}
  if self.preview_reference_authority.is_some(){retired(cx,d,|effect|Ok(self.preview_reference_retirement.begin_granted(&mut self.preview_reference_authority,effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default()))))?;return Ok(false)}
  if !self.preview_reference_construction.terminal_is_empty(){unbuilt(cx,&mut self.preview_reference_construction)?;return Ok(false)}
  retired(cx,d,|effect|{"""
s=rep(s,needle,replacement)
needle='''   if self.result.is_some(){return Ok(self.retirement.begin_granted(&mut self.result,effect).result?.unwrap_or(idle))}'''
s=rep(s,needle,'''   if self.preview_reference_view.is_some(){return Ok(self.retirement.begin_granted(&mut self.preview_reference_view,effect).result?.unwrap_or(idle))}
'''+needle)
s=rep(s,'self.preview_frontier=None;self.body=None;', 'self.preview_frontier=None;self.preview_reference_view_bound=false;self.preview_reference_ready=false;self.body=None;')
put(path,s)
path=p/'🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs'
s=get(path)
# The funded interactive patch refused this lane; the following preview owner supersedes that guard.
guard="""        if A::retained_typed_reference_window_config_target(&verb,source.command.as_deref().unwrap(),meta.view_state.as_deref())?.is_some(){
            return Err(plugin_sdk_fault("reference Window preview requires original retained capture").into());
        }
"""
s=rep(s,guard,'')
needle='''        if self.original_typed_command.preview_context.is_some() {
            ArtifactOwnedContextHandle::stage_original_step('''
prep="""        if !self.original_typed_command.prepare_preview_reference_view(meta.view_state.as_ref(),cx)? { return Ok(()) }
        if !self.original_typed_command.preview_reference_ready {
            let source=&mut *self.original_typed_command;
            if source.preview_reference_capture.is_some() && !source.preview_reference_construction.terminal_is_empty(){
                semio_plugin_job::original_steps::unbuilt(cx,&mut source.preview_reference_construction)?;
                return Ok(())
            }
            if source.preview_reference_authority.is_some(){
                if source.preview_reference_capture.is_some(){
                    if source.preview_reference_capture.as_ref().is_some_and(|capture|capture.terminal_is_empty()){source.release_preview_reference_capture(cx)?;}else{source.preview_reference_capture.as_mut().unwrap().close_step(cx)?;}
                    return Ok(())
                }
            }else{
                let view=source.preview_reference_view.as_deref();
                let command=source.command.as_deref().ok_or_else(||plugin_sdk_fault("preview lost its original command"))?;
                if let Some(target)=A::retained_typed_reference_window_config_target(&verb,command,view)? {
                    let before=cx.retained_progress();
                    let ensured=self.stores.window_config_store.ensure_for_target(view,target.0,target.1,cx)?;
                    if !ensured||cx.retained_progress()!=before{return Ok(())}
                    if source.preview_reference_capture.is_none(){
                        semio_plugin_retained_command_operation::typed_operation::original_emission::admit_original_reference_window_capture(cx,&mut source.preview_reference_construction,&mut *source.preview_reference_capture)?;
                        return Ok(())
                    }
                    let capture=source.preview_reference_capture.as_mut().unwrap();
                    if capture.advance(&mut self.stores.window_config_store,view,target,cx)?{capture.take_into(&mut *source.preview_reference_authority,cx)?;}
                    return Ok(())
                }
            }
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<bool>(),..Default::default()};
            if !cx.should_yield()&&cx.fuel_remaining()>0&&progress.fits(cx.retained_grant()){cx.consume_retained(progress)?;cx.consume_fuel(1);source.preview_reference_ready=true;}
            return Ok(())
        }
"""
s=rep(s,needle,prep+needle)
s=rep(s,'let placement_bytes = size_of::<Option<ArtifactOwnedToolJobContext<A>>>() + size_of::<Option<[u64; 4]>>();','let placement_bytes = size_of::<Option<ArtifactOwnedToolJobContext<A>>>() + size_of::<Option<[u64; 4]>>() + size_of::<Option<semio_plugin_decl_emission::ViewLease>>();')
needle='        let window_transient = roots.window_transient_authority.as_ref().map(|authority| &authority.snapshot);'
new=needle+"""
        let reference_window_config=self.original_typed_command.preview_reference_authority.as_ref().map(|authority|&authority.snapshot).or_else(||self.original_typed_command.preview_sealed_context.as_ref().and_then(|context|context.get().reference_window_config.as_ref()));
        if let Some(snapshot)=reference_window_config {
            let live=self.stores.window_config_store.borrow(snapshot.window_kind_id(),snapshot.window_id());
            if !live.is_some_and(|live|live.authority==snapshot.authority()&&live.generation==snapshot.generation()&&live.revision==snapshot.revision()){
                return Err(plugin_sdk_fault("reference Window changed before preview admission").into());
            }
        }
"""
s=rep(s,needle,new)
s=rep(s,'''        if let Some(context) = self.original_typed_command.preview_sealed_context.as_mut() {
            let identity = artifact_owned_tool_job_context_identity_digest(
                meta.instance_id, meta.view_state.as_deref(), roots.canonical_base_revision,
                roots.draft_generation, roots.transient_generation, roots.children.identity_digest(),
                (window_config, window_transient, None),
            );''','''        if self.original_typed_command.preview_sealed_context.is_some() {
            let identity = artifact_owned_tool_job_context_identity_digest(
                meta.instance_id, meta.view_state.as_deref(), roots.canonical_base_revision,
                roots.draft_generation, roots.transient_generation, roots.children.identity_digest(),
                (window_config, window_transient, reference_window_config),
            );
            let context = self.original_typed_command.preview_sealed_context.as_mut().expect("preview context was present");''')
needle='''                meta.instance_id, meta.view_state.clone(), roots.canonical_base_revision,'''
s=rep(s,needle,'''                meta.instance_id, self.original_typed_command.preview_reference_view.take().map(semio_plugin_decl_emission::ViewLease::into_arc), roots.canonical_base_revision,''')
s=rep(s,'            let context = ArtifactOwnedToolJobContext::new(','''            let reference_window_config = self.original_typed_command.preview_reference_authority.as_ref().map(|authority|authority.snapshot.try_duplicate()).transpose().map_err(FaultFrom::into_fault)?;
            let context = ArtifactOwnedToolJobContext::new(''')
s=rep(s,'window_config, window_transient, reference_window_config: None,','window_config, window_transient, reference_window_config,')
needle='''        let handoff_bytes = self.original_typed_command.preview_handoff_copy_bytes()'''
insert="""        if self.original_typed_command.preview_reference_authority.is_some()||!self.original_typed_command.preview_reference_retirement.is_empty(){
            self.original_typed_command.retire_preview_reference_authority(cx)?;
            return Ok(())
        }

"""
s=rep(s,needle,insert+needle)
needle='''        let operation = semio_framework_job::Operation::new(key.operation_id, roots.base_revision, roots.generation, (seed_handle.0 as u64) ^ ((seed_handle.0 >> 64) as u64));'''
check="""        if let Some(snapshot)=self.original_typed_command.preview_sealed_context.as_ref().and_then(|context|context.get().reference_window_config.as_ref()){
            let live=self.stores.window_config_store.borrow(snapshot.window_kind_id(),snapshot.window_id());
            if !live.is_some_and(|live|live.authority==snapshot.authority()&&live.generation==snapshot.generation()&&live.revision==snapshot.revision()){
                return Err(plugin_sdk_fault("reference Window changed before preview producer handoff").into());
            }
        }
"""
s=rep(s,needle,check+needle)
put(path,s)
path=p/'🎮️command/🎟️typed/🧪️tests/🦀️.rs'
s=get(path)
s+='\n'+Path(__file__).with_name('bim-agent-reference-fixture.rs').read_text()
put(path,s)
output=[]
for path,(before,after) in files.items():output.extend(unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile='a/'+path,tofile='b/'+path))
Path(__file__).with_name('bim-agent-reference.patch').write_text(''.join(output))
Path(__file__).with_name('bim-agent-reference-pins.md').write_text('# Agent preview reference source pins\n\n'+'\n'.join('- '+path+': '+sha256(before.encode()).hexdigest()+' -> '+sha256(after.encode()).hexdigest() for path,(before,after) in files.items())+'\n')
