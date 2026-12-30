from pathlib import Path
from difflib import unified_diff
from hashlib import sha256
from runpy import run_path
root=Path(__file__).resolve().parents[7]
p=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
files=run_path(str(Path(__file__).with_name("bim-reference-authority-stage.py")))["files"]
def get(path):
 path=str(path)
 if path not in files:
  text=(root/path).read_text();files[path]=[text,text]
 return files[path][1]
def put(path,text): files[str(path)][1]=text
def rep(text,old,new):
 assert text.count(old)==1,(old,text.count(old))
 return text.replace(old,new)
path=p/"🪟️window/🎚️config/🦀️.rs"
s=get(path)
needle='pub use owner_registry::WindowConfigOwnerRegistry;'
trait="""
/// 🎟️ A bounded read-only reference capture, retaining its original caller until paid closure.
pub trait OriginalWindowReferenceCapture: Send {
    fn advance(&mut self, registry: &mut WindowConfigOwnerRegistry, view: Option<&ViewModel>, target: (&str, &str), cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure>;
    fn take_into(&mut self, output: &mut Option<WindowConfigAuthority>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure>;
    fn close_demands(&self) -> Result<RetirementDemand, ValueError>;
    fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure>;
    fn terminal_is_empty(&self) -> bool;
    fn release_demands(&self) -> RetirementDemand;
}
"""
s=rep(s,needle,needle+trait);put(path,s)
path=p/"🧵️retained-command/🔄️full-operation/📥️emission/🦀️.rs"
s=get(path)
needle='/// 🧭️ Scalar publication coordinates are captured from the exact store lanes before mounting.'
adapter="""/// 🪟️ Keeps a read-only reference capture inside its original bounded command owner.
struct OriginalReferenceWindowCapture { capture: Option<semio_plugin_window_config_original::OriginalWindowConfigCapture> }
impl semio_plugin_window_config::OriginalWindowReferenceCapture for OriginalReferenceWindowCapture {
 fn advance(&mut self,registry:&mut semio_plugin_window_config::WindowConfigOwnerRegistry,view:Option<&semio_framework::ViewModel>,target:(&str,&str),cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if self.capture.is_none(){semio_plugin_window_config_original::OriginalWindowConfigCapture::admit(cx,&mut self.capture)?;return Ok(false)}
  self.capture.as_mut().unwrap().advance_target(registry,view,Some(target),cx)
 }
 fn take_into(&mut self,output:&mut Option<semio_plugin_window_config::WindowConfigAuthority>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  self.capture.as_mut().ok_or_else(||ValueError::invariant("reference capture is absent"))?.take_into(output,cx)
 }
 fn close_demands(&self)->Result<RetirementDemand,ValueError>{
  match self.capture.as_ref(){None=>Ok(Default::default()),Some(capture) if capture.terminal_is_empty()=>Ok(RetirementDemand{copy_bytes:size_of::<Option<semio_plugin_window_config_original::OriginalWindowConfigCapture>>(),depth:1,..Default::default()}),Some(capture)=>capture.close_demands()}
 }
 fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  let Some(capture)=self.capture.as_mut() else{return Ok(true)};
  if !capture.terminal_is_empty(){cx.with_original_retirement(|cx|capture.close_step(cx))?;return Ok(false)}
  let d=self.close_demands()?;retired(cx,d,|_|{self.capture.take();Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))})?;Ok(self.capture.is_none())
 }
 fn terminal_is_empty(&self)->bool{self.capture.is_none()}
 fn release_demands(&self)->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Box<dyn semio_plugin_window_config::OriginalWindowReferenceCapture>>>(),release_bytes:size_of::<Self>(),depth:1,..Default::default()}}
}
impl Drop for OriginalReferenceWindowCapture{fn drop(&mut self){assert!(std::thread::panicking()||self.capture.is_none(),"reference Window capture requires paid closure");}}

/// 🎟️ Places an erased reference owner only under the original receiving grant.
pub fn admit_original_reference_window_capture(cx:&mut semio_framework_job::StepContext<'_>,admission:&mut semio_framework_job::OriginalConstructionAdmission,output:&mut Option<Box<dyn semio_plugin_window_config::OriginalWindowReferenceCapture>>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
 if output.is_some(){return Ok(true)}
 let capacity=size_of::<OriginalReferenceWindowCapture>();let copy=capacity+2*size_of::<Box<dyn semio_plugin_window_config::OriginalWindowReferenceCapture>>();
 built(cx,admission,output,semio_framework_job::OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:capacity,release_bytes:0,depth:1},||Ok((Box::new(OriginalReferenceWindowCapture{capture:None}) as Box<dyn semio_plugin_window_config::OriginalWindowReferenceCapture>,RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:capacity,..Default::default()})))
}

"""
s=rep(s,needle,adapter+needle);put(path,s)
path=p/"🎮️command/📥️admission/🦀️.rs"
s=get(path)
needle='    pub context_ready:bool,'
s=rep(s,needle,needle+"""
    pub reference_capture:ManuallyDrop<Option<Box<dyn semio_plugin_window_config::OriginalWindowReferenceCapture>>>,
    pub reference_authority:ManuallyDrop<Option<semio_plugin_window_config::WindowConfigAuthority>>,
    pub reference_ready:bool,""")
s=rep(s,'self.context_metadata_is_empty()&&self.original_read_wake.is_none()','self.context_metadata_is_empty()&&self.reference_capture.is_none()&&self.reference_authority.is_none()&&self.original_read_wake.is_none()')
needle='if !self.metadata_retirement.is_empty(){return self.metadata_retirement.demands(self.original_body)}if self.original_context.is_some()'
replacement='''if !self.metadata_retirement.is_empty(){return self.metadata_retirement.demands(self.original_body)}if let Some(capture)=self.reference_capture.as_ref(){return if capture.terminal_is_empty(){Ok(capture.release_demands())}else{capture.close_demands()}}if self.reference_authority.is_some(){return self.metadata_retirement.next_owner_demands::<semio_plugin_window_config::WindowConfigAuthority>(true,&None,self.original_body)}if self.original_context.is_some()'''
s=rep(s,needle,replacement)
needle='''        else if self.original_context.is_some(){begun(cx,d,|effect|self.metadata_retirement.begin_granted(&mut self.original_context,effect))?;}'''
replacement='''        else if let Some(capture)=self.reference_capture.as_mut(){
            if !capture.terminal_is_empty(){capture.close_step(cx)?;}else{retired(cx,d,|_|{self.reference_capture.take();Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()}))})?;}
        }
        else if self.reference_authority.is_some(){begun(cx,d,|effect|self.metadata_retirement.begin_granted(&mut self.reference_authority,effect))?;}
'''+needle
s=rep(s,needle,replacement)
s=rep(s,'self.context_metadata_is_empty()&&self.meta.is_none()&&self.original_read_wake.is_none()','self.context_metadata_is_empty()&&self.meta.is_none()&&self.reference_capture.is_none()&&self.reference_authority.is_none()&&self.original_read_wake.is_none()')
needle='    pub fn metadata_close_demands(&self)'
method="""    /// 🪟️ Releases a finished reference capture shell under the original receiving budget.
    pub fn release_reference_capture(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        self.validate_original(cx)?;let Some(capture)=self.reference_capture.as_ref() else{return Ok(true)};
        if !capture.terminal_is_empty(){return Err(ValueError::invariant("reference capture is still live").into())}
        let d=capture.release_demands();retired(cx,d,|_|{self.reference_capture.take();Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()}))})?;Ok(self.reference_capture.is_none())
    }
"""
s=rep(s,needle,method+needle)
put(path,s)
path=p/"🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs"
s=get(path)
s=rep(s,'context_view:ManuallyDrop::new(None),context_ready:false,operation,','context_view:ManuallyDrop::new(None),context_ready:false,reference_capture:ManuallyDrop::new(None),reference_authority:ManuallyDrop::new(None),reference_ready:false,operation,')
put(path,s)
path=p/"🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs"
s=get(path)
needle='        let ready = match self.tools.advance_latest_wins_admission_unit'
insert="""        if !pending.closing && !pending.reference_ready {
            let result=(|| -> Result<(),semio_framework_job::OriginalTurnFailure> {
                if pending.reference_capture.is_some() && !pending.construction.terminal_is_empty(){semio_plugin_job::original_steps::unbuilt(cx,&mut pending.construction)?;return Ok(())}
                if pending.reference_authority.is_some() {
                    if pending.reference_capture.is_some(){
                        if pending.reference_capture.as_ref().is_some_and(|capture|capture.terminal_is_empty()){pending.release_reference_capture(cx)?;}else{pending.reference_capture.as_mut().unwrap().close_step(cx)?;}
                        return Ok(())
                    }
                } else {
                    let view=pending.meta.as_ref().and_then(|meta|meta.view_state.as_deref());
                    let target=match (pending.command.as_ref(),pending.admission.as_ref()) {
                        (Some(command),Some(admission))=>A::retained_typed_reference_window_config_target(&admission.verb,command.as_ref(),view).map_err(semio_framework_job::OriginalTurnFailure::from)?,
                        _=>None,
                    };
                    if let Some(target)=target {
                        if pending.reference_capture.is_none(){
                            semio_plugin_retained_command_operation::typed_operation::original_emission::admit_original_reference_window_capture(cx,&mut pending.construction,&mut *pending.reference_capture)?;
                            return Ok(())
                        }
                        let capture=pending.reference_capture.as_mut().unwrap();
                        if capture.advance(&mut self.stores.window_config_store,view,target,cx)? { capture.take_into(&mut *pending.reference_authority,cx)?; }
                        return Ok(())
                    }
                }
                let progress=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<bool>(),..Default::default()};
                if !cx.should_yield() && cx.fuel_remaining()>0 && progress.fits(cx.retained_grant()) {cx.consume_retained(progress)?;cx.consume_fuel(1);pending.reference_ready=true;}
                Ok(())
            })();
            self.tools.latest_wins_commands.insert_admitted(operation_id,pending);
            result?;
            return Ok(())
        }
"""
s=rep(s,needle,insert+needle)
put(path,s)
path=p/"👷️job/🦀️.rs"
s=get(path)
s=rep(s,'    pub reference_window_config_authority: Option<semio_plugin_window_config::WindowConfigAuthority>,\n','')
put(path,s)
path=p/"🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs"
s=get(path)
start=s.index('    /// 🔎️ Captures a separately declared read-only Window under the same caller metadata.')
end=s.index('    /// 📸️ The roots one typed command runs against',start)
s=s[:start]+s[end:]
s=rep(s,'        let reference_window_config_authority = self.capture_reference_window_config_authority(command, meta).await?;\n','')
needle='            window_config_authority,\n            reference_window_config_authority,\n            window_transient_authority,'
assert s.count(needle)==2
s=s.replace(needle,'            window_config_authority,\n            window_transient_authority,')
needle=') -> Result<bool, Fault> {\n        let operation_id=pending.operation.operation;'
s=rep(s,needle,') -> Result<bool, Fault> {\n        pending.validate_original(cx).map_err(|failure|plugin_sdk_fault(failure.diagnostic()))?;\n        let operation_id=pending.operation.operation;')
needle='        let captured_frontier = [config_generation, draft_generation, presence_generation, transient_generation];'
s=rep(s,needle,'        let reference_window_config_authority = pending.reference_authority.as_ref();\n'+needle)
s=rep(s,'                reference_window_config_authority,','                reference_window_config_authority: pending.reference_authority.take(),')
put(path,s)
path=p/"🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs"
s=get(path)
s=rep(s,'        let reference_window_config = roots.reference_window_config_authority.as_ref().map(|authority| &authority.snapshot);\n','')
s=rep(s,'(window_config, window_transient, reference_window_config),','(window_config, window_transient, None),')
s=rep(s,'\n                || context.reference_window_config.as_ref().map(|window| window.authority()) != reference_window_config.map(|window| window.authority())','')
s=rep(s,'reference_window_config: reference_window_config.map(|snapshot| snapshot.try_duplicate()).transpose().map_err(FaultFrom::into_fault)?','reference_window_config: None')
needle='        let roots = dispatch.capture_typed_command_roots(source.command.as_deref().unwrap(), meta).await?;'
check='''        if A::retained_typed_reference_window_config_target(&verb,source.command.as_deref().unwrap(),meta.view_state.as_deref())?.is_some(){
            return Err(plugin_sdk_fault("reference Window preview requires original retained capture").into());
        }
'''
s=rep(s,needle,check+needle)
put(path,s)
# The reference snapshot stays in the sealed context; no authority moves into publication.
for path in [p/"🧵️retained-command/🔄️full-operation/🦀️.rs",p/"🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs",p/"🧵️retained-command/🪟️mounted/♻️frontier/🦀️.rs",p/"🧪️tests/♻️publication-retirement-authority/🦀️.rs"]:
 get(path);files[str(path)][1]=files[str(path)][0]
path=p/"🧵️retained-command/🔄️full-operation/📥️emission/🦀️.rs"
s=get(path).replace('window_config_authority:None,reference_window_config_authority:None,','window_config_authority:None,')
put(path,s)
path=p/"🎮️command/📥️admission/🦀️.rs"
s=get(path)
s=rep(s,'    pub reference_authority:ManuallyDrop<Option<semio_plugin_window_config::WindowConfigAuthority>>,','    pub reference_authority:ManuallyDrop<Option<semio_plugin_window_config::WindowConfigAuthority>>,\n    pub reference_retirement:RetainedCloneClose,')
s=s.replace('self.reference_capture.is_none()&&self.reference_authority.is_none()','self.reference_capture.is_none()&&self.reference_authority.is_none()&&self.reference_retirement.is_empty()')
needle='if !self.metadata_retirement.is_empty(){return self.metadata_retirement.demands(self.original_body)}if let Some(capture)=self.reference_capture.as_ref()'
s=rep(s,needle,'if !self.metadata_retirement.is_empty(){return self.metadata_retirement.demands(self.original_body)}if !self.reference_retirement.is_empty(){return self.reference_retirement.demands(self.original_body)}if let Some(capture)=self.reference_capture.as_ref()')
s=rep(s,'else if let Some(capture)=self.reference_capture.as_mut(){','else if !self.reference_retirement.is_empty(){retired_poll(cx,d,|effect|self.reference_retirement.step_granted(body,effect))?;}\n        else if let Some(capture)=self.reference_capture.as_mut(){')
needle='    /// 🪟️ Releases a finished reference capture shell under the original receiving budget.'
method="""    /// ♻️ Returns the captured source after its sealed context has received the immutable snapshot.
    pub fn retire_reference_authority_parts(authority:&mut Option<semio_plugin_window_config::WindowConfigAuthority>,retirement:&mut RetainedCloneClose,body:usize,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if !retirement.is_empty(){let d=retirement.demands(body)?;retired_poll(cx,d,|effect|retirement.step_granted(body,effect))?;return Ok(false)}
        if authority.is_some(){let d=retirement.next_owner_demands::<semio_plugin_window_config::WindowConfigAuthority>(true,&None,body)?;begun(cx,d,|effect|retirement.begin_granted(authority,effect))?;return Ok(false)}
        Ok(true)
    }
"""
s=rep(s,needle,method+needle)
put(path,s)
path=p/"🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs"
s=get(path)
s=rep(s,'reference_authority:ManuallyDrop::new(None),reference_ready:false,','reference_authority:ManuallyDrop::new(None),reference_retirement:Default::default(),reference_ready:false,')
s=rep(s,'                reference_window_config_authority: pending.reference_authority.take(),\n','')
needle='                || !same_config(context.reference_window_config.as_ref(), reference_window_config_authority.as_ref().map(|authority| &authority.snapshot))'
replacement="""                || !match (context.reference_window_config.as_ref(), reference_window_config_authority) {
                    (None,None)=>true,
                    (Some(snapshot),authority)=>authority.is_none_or(|authority|same_config(Some(snapshot),Some(&authority.snapshot))) && self.stores.window_config_store.borrow(snapshot.window_kind_id(),snapshot.window_id()).is_some_and(|live| live.authority==snapshot.authority() && live.generation==snapshot.generation() && live.revision==snapshot.revision()),
                    _=>false,
                }"""
s=rep(s,needle,replacement)
needle='        let mut request_snapshot_read = if app_owned_retained_route'
insert="""        if pending.reference_authority.is_some() || !pending.reference_retirement.is_empty() {
            PendingLatestWinsCommand::<A>::retire_reference_authority_parts(&mut *pending.reference_authority,&mut pending.reference_retirement,original_body,cx).map_err(|failure|plugin_sdk_fault(failure.diagnostic()))?;
            return Ok(false)
        }
"""
s=rep(s,needle,insert+needle)
needle='        let command=pending.command.take().expect("typed mount keeps its original command until every fallible step passed");'
check="""        if let Some(snapshot)=pending.sealed_context.as_ref().and_then(|context|context.get().reference_window_config.as_ref()) {
            let current=self.stores.window_config_store.borrow(snapshot.window_kind_id(),snapshot.window_id());
            if !current.is_some_and(|live| live.authority==snapshot.authority() && live.generation==snapshot.generation() && live.revision==snapshot.revision()) {
                return Err(plugin_sdk_fault("reference Window changed before worker admission"));
            }
        }
"""
s=rep(s,needle,check+needle)
put(path,s)
path=p/"🪟️window/🎚️config/🦀️.rs"
s=get(path)
needle='/// 🎟️ A bounded read-only reference capture, retaining its original caller until paid closure.'
helper="""/// 🪪️ Checks that a read-only Window snapshot still names the same committed partition.
pub fn reference_window_snapshot_is_current(snapshot:&WindowConfigSnapshot,live:Option<&WindowConfigBorrow<'_>>)->bool{
 live.is_some_and(|live|live.authority==snapshot.authority()&&live.window_id==snapshot.window_id()&&live.window_kind_id==snapshot.window_kind_id()&&live.generation==snapshot.generation()&&live.revision==snapshot.revision())
}

"""
s=rep(s,needle,helper+needle);put(path,s)
path=p/"🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs"
s=get(path)
needle='self.stores.window_config_store.borrow(snapshot.window_kind_id(),snapshot.window_id()).is_some_and(|live| live.authority==snapshot.authority() && live.generation==snapshot.generation() && live.revision==snapshot.revision())'
s=rep(s,needle,'semio_plugin_window_config::reference_window_snapshot_is_current(snapshot,self.stores.window_config_store.borrow(snapshot.window_kind_id(),snapshot.window_id()).as_ref())')
needle='!current.is_some_and(|live| live.authority==snapshot.authority() && live.generation==snapshot.generation() && live.revision==snapshot.revision())'
s=rep(s,needle,'!semio_plugin_window_config::reference_window_snapshot_is_current(snapshot,current.as_ref())')
put(path,s)
path=p/"🪟️window/🎚️config/🎟️capture/🧪️tests/🦀️.rs"
s=get(path)
needle='     assert_eq!(authority.snapshot.get::<O>().unwrap(), &crate::original_genesis_tests::State::default());'
extra="""
     let live=registry.borrow(O::WINDOW_KIND_ID,&authority.window_id).unwrap();
     assert!(semio_plugin_window_config::reference_window_snapshot_is_current(&authority.snapshot,Some(&live)));
     assert!(!semio_plugin_window_config::reference_window_snapshot_is_current(&authority.snapshot,None));
     let changed=semio_plugin_window_config::WindowConfigBorrow { revision: [255;32], ..live };
     assert!(!semio_plugin_window_config::reference_window_snapshot_is_current(&authority.snapshot,Some(&changed)));
"""
s=rep(s,needle,needle+extra);put(path,s)
# Application test fixtures construct the same closed context explicitly.
import re
for path in [
 Path("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖌️paint/🧪️tests/🔬️unit/🦀️.rs"),
 Path("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🧪️tests/🔬️unit/🦀️.rs"),
 Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/✏️editor/🧪️tests/🔬️unit/🦀️.rs"),
 Path("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️budgets/🎟️session-and-step-budget-laws/🦀️.rs"),
 Path("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🍞️geometry-cache-and-step-budget-laws/🦀️.rs")]:
 s=get(path)
 def add_reference(match):
  block=match.group(0)
  assert block.count('window_config: None,')==1
  return block.replace('window_config: None,','window_config: None, reference_window_config: None,')
 s,count=re.subn(r'ArtifactOwnedToolJobSnapshots\s*\{[^{}]*\}',add_reference,s)
 assert count==1,path
 put(path,s)
patch=[]
for path,(before,after) in files.items():
 patch.extend(unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+path,tofile="b/"+path))
Path(__file__).with_name("bim-funded-reference.patch").write_text("".join(patch))
Path(__file__).with_name("bim-funded-reference-pins.md").write_text("# Funded reference source pins\n\n"+"\n".join("- "+path+": "+sha256(before.encode()).hexdigest()+" -> "+sha256(after.encode()).hexdigest() for path,(before,after) in files.items())+"\n")
