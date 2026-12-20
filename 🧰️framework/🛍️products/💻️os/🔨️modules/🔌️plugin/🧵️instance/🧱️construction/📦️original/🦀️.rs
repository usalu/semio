//! 📦️ The original mounted App box remains owned until its actual close ladder and physical release finish.
use semio_plugin_instance_app::VcsArtifactApp;
use semio_plugin_decl_app::ArtifactApp;
use semio_os_kernel::{ReferenceSpaceMember,MemberFactory};
use semio_plugin_reactor_app::{PluginApp,PluginAppDelegate};
use semio_plugin_ownership::bounded_ownership::{PluginLifecycleStep,PluginLifecycleFailure,original_lifecycle_step};
use semio_plugin_mounted_owner::{MountedOwnerPhaseV1,MountedOwnerTurnV1};
use semio_framework_job::StepContext;
use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneGrant,RetainedCloneProgress}};
use std::mem::{ManuallyDrop,size_of};
/// 🧳️ A native host recipient keeps the exact constructed allocation without a second App materialization.
pub struct OriginalVcsApp<A:ArtifactApp,M:ReferenceSpaceMember+MemberFactory+Send+'static>{original:ManuallyDrop<Option<Box<VcsArtifactApp<A,M>>>>}
impl<A:ArtifactApp,M:ReferenceSpaceMember+MemberFactory+Send+'static> From<Box<VcsArtifactApp<A,M>>> for OriginalVcsApp<A,M>{fn from(original:Box<VcsArtifactApp<A,M>>)->Self{Self{original:ManuallyDrop::new(Some(original))}}}
impl<A:ArtifactApp,M:ReferenceSpaceMember+MemberFactory+Send+'static> OriginalVcsApp<A,M>{
 /// 👁️ Borrows the unchanged live App; no owner or snapshot is copied.
 pub fn get(&self)->Option<&VcsArtifactApp<A,M>>{self.original.as_deref()}
 /// 🕳️ Terminal custody includes physical release of the original mounted allocation.
 pub fn custody_is_closed(&self)->bool{self.original.is_none()}
 fn frame_demands()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Box<VcsArtifactApp<A,M>>>>(),release_bytes:VcsArtifactApp::<A,M>::heap_bytes(),depth:1,..Default::default()}}
 fn release_frame(&mut self,cx:&mut StepContext<'_>,loan:RetainedCloneGrant)->Result<PluginLifecycleStep,PluginLifecycleFailure>{if self.original.is_none(){return Ok(PluginLifecycleStep::Complete(Default::default()))}let demand=Self::frame_demands();original_lifecycle_step(cx,loan,demand,|_,_|{self.original.take();Ok((PluginLifecycleStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}),true))})}
 fn closed()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"closed original App cannot continue its close ladder")}
 fn finish_step(&self,first:PluginLifecycleStep,last:PluginLifecycleStep)->Result<PluginLifecycleStep,PluginLifecycleFailure>{let progress=first.progress().unwrap_or_default().checked_add(last.progress().unwrap_or_default())?;Ok(if self.custody_is_closed(){PluginLifecycleStep::Complete(progress)}else{PluginLifecycleStep::Progress(progress)})}
}
impl<A:ArtifactApp,M:ReferenceSpaceMember+MemberFactory+Send+'static> PluginAppDelegate for OriginalVcsApp<A,M>{
 type Target=VcsArtifactApp<A,M>;
 fn document_incarnation(&self)->Option<u64>{self.original.as_deref().and_then(PluginApp::document_incarnation)}
 fn document_witness_state(&self)->Option<(u64,u64)>{self.original.as_deref().and_then(PluginApp::document_witness_state)}
 fn delegate_ref(&self)->&Self::Target{self.original.as_deref().expect("closed original App cannot serve another live request")}
 fn delegate_mut(&mut self)->&mut Self::Target{self.original.as_deref_mut().expect("closed original App cannot serve another live request")}
 fn close_retirement_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{match self.original.as_deref(){None=>Ok(Default::default()),Some(original)if PluginApp::close_terminal_is_empty(original)=>Ok(Self::frame_demands()),Some(original)=>PluginApp::close_retirement_demands(original,body)}}
 fn close_step(&mut self,cx:&mut StepContext<'_>,loan:RetainedCloneGrant)->Result<PluginLifecycleStep,PluginLifecycleFailure>{if self.custody_is_closed(){return Ok(PluginLifecycleStep::Complete(Default::default()))}let demand=PluginAppDelegate::close_retirement_demands(self,loan.maximum_copy_bytes)?;original_lifecycle_step(cx,loan,demand,|cx,grant|{let first=PluginApp::close_step(self.original.as_deref_mut().ok_or_else(Self::closed)?,cx,grant)?;if !matches!(first,PluginLifecycleStep::Complete(_)){return Ok((first,false))}let last=self.release_frame(cx,grant)?;let step=self.finish_step(first,last)?;Ok((step,self.custody_is_closed()))})}
 fn close_terminal_is_empty(&self)->bool{self.custody_is_closed()}
 fn close_diagnostic(&self)->String{self.original.as_deref().map_or_else(String::new,PluginApp::close_diagnostic)}
 fn maintenance_retirement_demands(&self,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{self.original.as_deref().map_or(Ok(Default::default()),|original|PluginApp::maintenance_retirement_demands(original,body,maximum_work_units))}
 fn maintenance_terminal_is_empty(&self)->bool{self.original.as_deref().is_none_or(PluginApp::maintenance_terminal_is_empty)}
 fn maintenance_quiescent_under_live_preview(&self)->bool{self.original.as_deref().is_none_or(PluginApp::maintenance_quiescent_under_live_preview)}
 fn maintenance_under_pressure(&self)->bool{self.original.as_deref().is_some_and(PluginApp::maintenance_under_pressure)}
 /// 🪹️ A closed original keeps no maintenance source: the live cleanup job's drain may still ask after the close ladder released the frame, and must read it as drained instead of panicking.
 fn maintenance_source_close_demands(&self,body:usize,cx:&StepContext<'_>)->Result<RetirementDemand,ValueError>{self.original.as_deref().map_or(Ok(Default::default()),|original|PluginApp::maintenance_source_close_demands(original,body,cx))}
 fn maintenance_source_close_step(&mut self,cx:&mut StepContext<'_>,loan:RetainedCloneGrant)->Result<PluginLifecycleStep,PluginLifecycleFailure>{self.original.as_deref_mut().map_or(Ok(PluginLifecycleStep::Complete(Default::default())),|original|PluginApp::maintenance_source_close_step(original,cx,loan))}
 fn maintenance_source_terminal_is_empty(&self,cx:&StepContext<'_>)->bool{self.original.as_deref().is_none_or(|original|PluginApp::maintenance_source_terminal_is_empty(original,cx))}
 fn maintenance_step(&mut self,cx:&mut StepContext<'_>,loan:RetainedCloneGrant)->Result<PluginLifecycleStep,PluginLifecycleFailure>{self.original.as_deref_mut().map_or(Ok(PluginLifecycleStep::Complete(Default::default())),|original|PluginApp::maintenance_step(original,cx,loan))}
 fn retire_abandoned_document_archive_load(&mut self,operation:u64,cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{self.original.as_deref_mut().map_or(Ok(true),|app|PluginApp::retire_abandoned_document_archive_load(app,operation,cx))}
 fn mounted_owner_maintenance_phase(&self)->Result<MountedOwnerPhaseV1,semio_framework::Fault>{self.original.as_deref().map_or(Ok(MountedOwnerPhaseV1::Maintenance),PluginApp::mounted_owner_maintenance_phase)}
 fn mounted_owner_maintenance_step(&mut self,turn:&mut MountedOwnerTurnV1<'_,'_>)->Result<PluginLifecycleStep,PluginLifecycleFailure>{self.original.as_deref_mut().map_or(Ok(PluginLifecycleStep::Complete(Default::default())),|original|PluginApp::mounted_owner_maintenance_step(original,turn))}
 fn take_mounted_pending_effects_retry(&mut self,instance_id:u32)->bool{self.original.as_deref_mut().is_some_and(|original|PluginApp::take_mounted_pending_effects_retry(original,instance_id))}
 fn mounted_deferred_retirement_pending(&self,instance_id:u32)->bool{self.original.as_deref().is_some_and(|original|PluginApp::mounted_deferred_retirement_pending(original,instance_id))}
 fn mounted_owner_close_step(&mut self,turn:&mut MountedOwnerTurnV1<'_,'_>)->Result<PluginLifecycleStep,PluginLifecycleFailure>{if self.custody_is_closed(){return Ok(PluginLifecycleStep::Complete(Default::default()))}let baseline=turn.grant();let original=self.original.as_deref_mut().ok_or_else(Self::closed)?;let first=PluginApp::mounted_owner_close_step(original,turn)?;if !matches!(first,PluginLifecycleStep::Complete(_)){return Ok(first)}let last=turn.advance_covering_lifecycle(PluginLifecycleStep::with_progress, |cx,loan|{let covered=semio_plugin_mounted_owner::covering_close_grant(loan,baseline,Self::frame_demands(),cx.retained_grant());self.release_frame(cx,covered)})?;self.finish_step(first,last)}
}
impl<A:ArtifactApp,M:ReferenceSpaceMember+MemberFactory+Send+'static> Drop for OriginalVcsApp<A,M>{fn drop(&mut self){assert!(std::thread::panicking()||self.custody_is_closed(),"original App recipient retains its actual allocation until paid physical closure")}}
