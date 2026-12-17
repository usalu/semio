import difflib,sys
from pathlib import Path
ticket,owner=map(Path,sys.argv[1:])
files={}
def edit(path,old,new):
 a,b=files.get(path,(path.read_text(),path.read_text()))
 assert b.count(old)==1,(path,old,b.count(old))
 files[path]=a,b.replace(old,new)
p=owner/"🧱️ownership/📦️producer/🦀️.rs"
edit(p,"\nuse super::*;","""\nuse super::*;

pub type ReservedHostPort = std::sync::Arc<dyn ArtifactReservedHostPort>;

/// 🔗️ App-created host-effect owner shared by the mounted reserved job and its actor.
pub trait ArtifactReservedHostPort: std::any::Any + Send + Sync {
    fn terminal_is_empty(&self) -> bool;
    fn release_allocation_bytes(&self) -> usize;
}""")
edit(p,'fn original_reserved_action_id(&self) -> Option<&str> { None }','''fn original_reserved_action_id(&self) -> Option<&str> { None }

    /// 🔗️ Shares an already funded port while the common producer frame is admitted.
    fn share_reserved_host_port(&self) -> Option<ReservedHostPort> { None }''')
edit(p,'    pub(super) operation:Option<semio_framework_job::Operation>,','''    pub(super) operation:Option<semio_framework_job::Operation>,
    pub(super) host_port: Option<ReservedHostPort>,''')
edit(p,'''        Self{state:ManuallyDrop::new(Some(std::sync::Arc::new(semio_framework_value::retirement::controlled::RetainedOwnerGate::new(ArtifactReservedToolJobState{inner:ManuallyDrop::new(Some(Box::new(job))),operation:None,lent:false})))),held:ManuallyDrop::new(None)}''','''        let host_port = job.share_reserved_host_port();
        Self{state:ManuallyDrop::new(Some(std::sync::Arc::new(semio_framework_value::retirement::controlled::RetainedOwnerGate::new(ArtifactReservedToolJobState{inner:ManuallyDrop::new(Some(Box::new(job))),operation:None,lent:false,host_port})))),held:ManuallyDrop::new(None)}''')
edit(p,'    fn close_demand(&self,kind:u8,copy:usize)->Result<usize,ValueError>{','''    /// 🔐️ Lends the port only while the producer still owns the given mounted operation.
    pub fn visit_reserved_host_port<T>(&self, operation: semio_framework_job::Operation,
        visit: impl FnOnce(&dyn ArtifactReservedHostPort) -> T,
    ) -> Result<Option<T>, ValueError> {
        let Some(source) = self.state.as_ref() else { return Ok(None); };
        let Ok(state) = source.try_lock() else { return Ok(None); };
        if state.operation != Some(operation) {
            return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "reserved host port operation changed"));
        }
        Ok(state.host_port.as_deref().map(visit))
    }

    fn close_demand(&self,kind:u8,copy:usize)->Result<usize,ValueError>{''')
edit(p,'        let Some(inner)=self.held.as_ref().or_else(||state.inner.as_ref())else{return Ok(if state.operation.is_some()','''        if self.held.is_none() && state.inner.is_none() {
            if let Some(port) = state.host_port.as_ref() {
                return Ok(match kind { 0 => size_of::<ReservedHostPort>(), 2 => port.release_allocation_bytes(), 3 => 1, _ => 0 });
            }
        }
        let Some(inner)=self.held.as_ref().or_else(||state.inner.as_ref())else{return Ok(if state.operation.is_some()''')
edit(p,'        if state.operation.is_some(){let demand=RetirementDemand{copy_bytes:size_of::<semio_framework_job::Operation>(),depth:1,..Default::default()};','''        if let Some(port) = state.host_port.as_ref() {
            if !port.terminal_is_empty() || std::sync::Arc::strong_count(port) != 1 || std::sync::Arc::weak_count(port) != 0 {
                return Ok(Step::Blocked);
            }
            let demand=RetirementDemand{copy_bytes:size_of::<ReservedHostPort>(),release_bytes:port.release_allocation_bytes(),depth:1,..Default::default()};
            return semio_framework_job::close_original_retained_step(cx,demand,|_|{
                drop(state.host_port.take());
                semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{
                    copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()
                })),work:1}
            });
        }
        if state.operation.is_some(){let demand=RetirementDemand{copy_bytes:size_of::<semio_framework_job::Operation>(),depth:1,..Default::default()};''')
edit(p,'assert!(original.inner.is_none()&&original.operation.is_none(),','assert!(original.inner.is_none()&&original.operation.is_none()&&original.host_port.is_none(),')
p=owner/"🎟️birth/🦀️.rs"
edit(p,'        let state=ArtifactReservedToolJobState{inner:ManuallyDrop::new(source.take()),operation:None,lent:false};','''        let host_port = source.as_ref().and_then(|job| job.share_reserved_host_port());
        let state=ArtifactReservedToolJobState{inner:ManuallyDrop::new(source.take()),operation:None,lent:false,host_port};''')
edit(p,'        let state=ArtifactReservedToolJobState{inner:ManuallyDrop::new(Some(body)),operation:None,lent:false};','''        let host_port = body.share_reserved_host_port();
        let state=ArtifactReservedToolJobState{inner:ManuallyDrop::new(Some(body)),operation:None,lent:false,host_port};''')
p=owner/"🧱️ownership/🦀️.rs"
edit(p,"ArtifactReservedJob,ArtifactReservedToolJob,ArtifactReservedToolJobState",
    "ArtifactReservedHostPort,ArtifactReservedJob,ArtifactReservedToolJob,ArtifactReservedToolJobState,ReservedHostPort")
p=owner/"🧵️reserved-tool-job/🦀️.rs"
edit(p,"ArtifactReservedJob,ArtifactReservedToolJob,ArtifactReservedToolJobState",
    "ArtifactReservedHostPort,ArtifactReservedJob,ArtifactReservedToolJob,ArtifactReservedToolJobState,ReservedHostPort")
p=owner/"🎟️request/🏭️reserved/🦀️.rs"
edit(p,"pub trait ArtifactReservedWork<A:ArtifactApp>:Default+Send+'static{", """pub trait ArtifactReservedWork<A:ArtifactApp>:Default+Send+'static{
 fn share_reserved_host_port(&self)->Option<super::ReservedHostPort>{None}""")
edit(p,"impl<A:ArtifactApp,W:ArtifactReservedWork<A>> ArtifactReservedJob for ArtifactReservedRequestJob<A,W>{", """impl<A:ArtifactApp,W:ArtifactReservedWork<A>> ArtifactReservedJob for ArtifactReservedRequestJob<A,W>{
 fn share_reserved_host_port(&self)->Option<super::ReservedHostPort>{
  self.work.as_ref().and_then(ArtifactReservedWork::share_reserved_host_port)
 }""")
p=owner/"🧱️ownership/📦️producer/🦀️.rs"
edit(p,"/// 🧬️ A clone shares the gated state only;", """/// 🔗️ Keeps the actor-side port visible after the reserved producer is transferred to a worker.
pub struct ArtifactReservedHostObserver {
    source: ManuallyDrop<Option<std::sync::Arc<semio_framework_value::retirement::controlled::RetainedOwnerGate<ArtifactReservedToolJobState>>>>,
    operation: semio_framework_job::Operation,
}

impl ArtifactReservedHostObserver {
    /// 🔐️ Visits the port only after the wrapper's business operation has been bound.
    pub fn visit<T>(&self, visit: impl FnOnce(&dyn ArtifactReservedHostPort) -> T) -> Option<T> {
        let state = self.source.as_ref()?.try_lock().ok()?;
        if state.operation != Some(self.operation) { return None; }
        state.host_port.as_deref().map(visit)
    }

    /// ♻️ Quotes a possible final release before the worker and actor race to return their shares.
    pub fn retirement_demands(&self) -> RetirementDemand {
        RetirementDemand {
            copy_bytes: size_of::<Self>(),
            release_bytes: ArtifactReservedToolJob::original_shared_frame_bytes(),
            depth: 1,
            ..Default::default()
        }
    }

    pub fn terminal_is_empty(&self) -> bool { self.source.is_none() }

    /// ♻️ Returns the observing share, never advancing the worker's private close ladder.
    pub fn close_original(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let demand = self.retirement_demands();
        semio_framework_job::close_original_retained_turn(cx, demand, |_| {
            let frame = std::sync::Arc::into_inner(self.source.take().unwrap());
            let mut released_bytes = 0;
            if let Some(frame) = frame {
                let frame = frame.into_inner();
                assert!(frame.inner.is_none() && frame.host_port.is_none() && frame.operation.is_none() && !frame.lent,
                    "reserved worker must settle its original frame before actor retirement");
                drop(frame);
                released_bytes = demand.release_bytes;
            }
            semio_framework_value::RetainedWorkOutcome {
                result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                    copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes, ..Default::default()
                })),
                work: 1,
            }
        })
    }
}

impl Drop for ArtifactReservedHostObserver {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "reserved host observer requires funded return");
    }
}

/// 🧬️ A clone shares the gated state only;""")
edit(p,"    fn close_demand(&self,kind:u8,copy:usize)->Result<usize,ValueError>{", """    /// 🔗️ Gives the actor its own Source-funded share before handing the concrete producer to a worker.
    pub fn admit_host_observer(&self, operation: semio_framework_job::Operation,
        output: &mut Option<ArtifactReservedHostObserver>, cx: &mut StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if let Some(observer) = output.as_ref() {
            if observer.operation != operation {
                return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,
                    "reserved host observer operation changed").into());
            }
            return Ok(true);
        }
        let Some(source) = self.state.as_ref() else { return Ok(false); };
        let Ok(state) = source.try_lock() else { return Ok(false); };
        if state.host_port.is_none() { return Ok(true); }
        if state.operation.is_some_and(|bound| bound != operation) {
            return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,
                "reserved host observer needs its exact operation").into());
        }
        let bytes = size_of::<ArtifactReservedHostObserver>();
        let grant = cx.retained_grant();
        if cx.should_yield() || grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 {
            return Ok(false);
        }
        *output = Some(ArtifactReservedHostObserver { source: ManuallyDrop::new(Some(std::sync::Arc::clone(source))), operation });
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(true)
    }

    fn close_demand(&self,kind:u8,copy:usize)->Result<usize,ValueError>{""")
for p in [owner/"🧱️ownership/🦀️.rs",owner/"🧵️reserved-tool-job/🦀️.rs"]:
    edit(p,"ArtifactReservedHostPort,ArtifactReservedJob","ArtifactReservedHostObserver,ArtifactReservedHostPort,ArtifactReservedJob")
p=owner/"🎟️request/🏭️reserved/🦀️.rs"
edit(p," fn share_reserved_host_port(&self)->Option<super::ReservedHostPort>{None}", """ /// 📏️ Quotes the extra shared host owner before the concrete frame may be built.
 fn reserved_host_port_birth_bytes(_request:&ArtifactReservedToolJobRequest<A>)->usize{0}
 /// 🔗️ Builds the state under the already funded constructor for the exact request.
 fn initialize_reserved_work(_request:&ArtifactReservedToolJobRequest<A>,_turn:Option<semio_framework_job::OriginalSourceTurnIdentity>)->Self{Self::default()}
 fn share_reserved_host_port(&self)->Option<super::ReservedHostPort>{None}""")
edit(p," let binding=original.source_binding;let bytes=size_of::<ArtifactReservedRequestJob<A,W>>();", """ let binding=original.source_binding;
 let port_bytes=W::reserved_host_port_birth_bytes(original);
 if port_bytes!=0{cx.original_source_parent()?.validate_borrowed_context(cx)?;}
 let turn=cx.original_source_turn_identity();
 if port_bytes!=0 && turn.is_none(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"reserved host port requires its original birth dispatch").into())}
 let bytes=size_of::<ArtifactReservedRequestJob<A,W>>().checked_add(port_bytes)
  .ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"reserved work and host port allocation exceeds its bound"))?;""")
edit(p,"let owner=ArtifactReservedRequestJob{source:binding,decoder,request:ManuallyDrop::new(source.take()),work:ManuallyDrop::new(Some(W::default())),",
    "let work=W::initialize_reserved_work(source.as_ref().unwrap(),turn);let owner=ArtifactReservedRequestJob{source:binding,decoder,request:ManuallyDrop::new(source.take()),work:ManuallyDrop::new(Some(work)),")
module=owner/"🧱️ownership/📦️blob-pages"
src=(ticket/"draw-spb1-source-guard.rs").read_text().replace(
    "use semio_framework_value_control_contract::{OriginalSourceTurnIdentity,OriginalSourceTurnIssuerIdentity};",
    "use semio_framework_job::OriginalSourceTurnIdentity;").replace("issuer:OriginalSourceTurnIssuerIdentity","source:OriginalSourceTurnIdentity").replace("issuer:turn.issuer()","source:turn").replace("self.issuer","self.source.issuer()")
exchange=(ticket/"draw-spb1-actor-exchange.rs").read_text()
a=exchange.index("use std::{cell::UnsafeCell")
b=exchange.index("use semio_framework_value::{",a)
exchange=exchange[:a]+"use semio_framework_value::retirement::controlled::RetainedOwnerGate;\n"+exchange[b:]
exchange=exchange.replace("semio_framework_value_control_contract::OriginalSourceTurnIdentity","semio_framework_job::OriginalSourceTurnIdentity").replace("Exclusive<","RetainedOwnerGate<").replace("Exclusive::new","RetainedOwnerGate::new").replace(".try_write()",".try_lock()").replace(".try_read()",".try_lock()")
exchange += """
impl<R: Send + 'static> crate::ArtifactReservedHostPort for PageExchange<R> {
    fn terminal_is_empty(&self) -> bool { PageExchange::terminal_is_empty(self) }
    fn release_allocation_bytes(&self) -> usize { Self::allocation_bytes() }
}

impl<R> PageExchange<R> {
    /// 📏️ Quotes the shared page exchange before the original constructor allocates it.
    pub fn allocation_bytes() -> usize {
        semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<Self>()
    }
}
"""
modules="""//! 📦️ Scoped bounded blob page exchange shared by a reserved producer and its actor.
#[path = "exchange.rs"]
pub mod exchange;
#[path = "source.rs"]
pub mod guard;
#[path = "receipt.rs"]
pub mod reply;
"""
for path,contents in [(module/"🦀️.rs",modules),(module/"exchange.rs",exchange),
                      (module/"source.rs",src),(module/"receipt.rs",(ticket/"draw-spb1-host-reply.rs").read_text())]:
    assert not path.exists(),path
    files[path]="",contents
p=owner/"🧱️ownership/🦀️.rs"
edit(p,"pub use producer::{", '#[path = "📦️blob-pages/🦀️.rs"]\npub mod reserved_blob_pages;\npub use producer::{')
p=owner/"🧵️reserved-tool-job/🦀️.rs"
edit(p,"pub use semio_plugin_original_job_ownership::{", "pub use semio_plugin_original_job_ownership::reserved_blob_pages;\npub use semio_plugin_original_job_ownership::{")
p=owner.parents[1]/"📦️packages/🦀️rust/🦀️.rs"
edit(p,"pub use component::*;", """pub use component::*;

pub mod reserved_blob_pages {
    pub use semio_plugin_decl_app::reserved_blob_pages::{exchange, guard, reply};
    pub use semio_plugin_decl_app::{ArtifactReservedHostPort, ReservedHostPort};
    pub use semio_plugin_actor_host::requests::SharedRequestReceiver;
    pub type ReservedBlobPageExchange = exchange::PageExchange<SharedRequestReceiver>;
}""")
out="".join("".join(difflib.unified_diff(a.splitlines(keepends=True),b.splitlines(keepends=True),fromfile=f"a/{p}",tofile=f"b/{p}")) for p,(a,b) in sorted(files.items()))
(ticket/"reserved-host-page-port.DRAFT.patch").write_text(out)
print(len(files),"files with exact anchors")
