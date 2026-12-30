from pathlib import Path
ROOT = Path(__file__).resolve().parents[7]
FIXTURE = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧬️mutation-fixtures-surface/🪟️editor-and-viewer-fixtures/🦀️.rs")
LAWS = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧬️mutation-fixtures-surface/📄️natural-file-reserved-job-laws/🦀️.rs")
anchor = "    const FILE_ACTIONS: &'static [crate::app_contract::FileActionSpec] = &[SURFACE_FILE_ACTION];"
replacement = r"""    const FILE_ACTIONS: &'static [crate::app_contract::FileActionSpec] = &[SURFACE_FILE_ACTION, crate::app_contract::FileActionSpec { action: "fixture.original", accept: ".csv", media_type: "text/csv", maximum_bytes: 4096 }];
    const ORIGINAL_PAGED_FILE_ACTIONS: &'static [&'static str] = &["fixture.original"];

    fn build_reserved_tool_job(request:&mut Option<ArtifactReservedToolJobRequest<EditorApp<Self>>>,body:&mut Option<Box<dyn semio_plugin_decl_app::tool_contract::ArtifactReservedJob+Send>>,construction:&mut semio_framework_job::OriginalConstructionAdmission,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if request.as_ref().is_some_and(|request|matches!(request.input.as_ref(),Some(ArtifactReservedToolInput::NaturalPaged{port,..}) if port=="fixture.original")) {
            return crate::tool_contract::admit_reserved_work::<EditorApp<Self>,SurfaceOriginalPagedWork>(request,body,construction,cx)
        }
        Self::build_default_reserved_tool_job(request,body,construction,cx)
    }"""
law=r"""
use semio_plugin_decl_media::original_media::natural_source::{NaturalFileNoticeSlot,NaturalFilePagedSource,NaturalPagedRead};
const SURFACE_PAGED_MAX:usize=semio_plugin_decl_media::original_media::natural_source_gate::NATURAL_SOURCE_TRANSPORT_MAXIMUM_BYTES as usize;
thread_local! { static SURFACE_PAGED_RETURNED:std::cell::Cell<usize>=const{std::cell::Cell::new(0)}; static SURFACE_PAGED_READY:std::cell::Cell<bool>=const{std::cell::Cell::new(false)}; }
#[derive(Default)]
struct SurfaceOriginalPagedWork {
    reader:Option<NaturalPagedRead<SURFACE_PAGED_MAX>>,
    source:Option<NaturalFilePagedSource>,
    metadata:Option<(String,Option<Vec<u8>>,NaturalFileNoticeSlot)>,
    returned:Option<ArtifactReservedToolInput>,
    retirement:semio_framework_value::retained_clone::RetainedCloneClose,
    pointer:usize,
    closing:bool,
}
impl crate::tool_contract::ArtifactReservedWork<EditorApp<SurfaceEditorFixture>> for SurfaceOriginalPagedWork {
    fn step<'a>(&'a mut self,request:&'a mut ArtifactReservedToolJobRequest<EditorApp<SurfaceEditorFixture>>,cx:&mut semio_framework_job::StepContext<'_>,_:&mut semio_framework_job::OriginalJobReturnClaim<'_>)->semio_framework_job::InteractiveJobStep<'a>{
        let result=(||->Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>,semio_framework_job::OriginalTurnFailure>{
            assert!(request.source_binding.matches(cx));
            assert!(request.snapshot_read.try_get().is_some()&&request.snapshot_read.lease_identity().is_some());
            if self.metadata.is_none(){
                let size=std::mem::size_of::<ArtifactReservedToolInput>();let grant=cx.retained_grant();
                if cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<size||grant.maximum_depth==0{return Ok(None)}
                let Some(ArtifactReservedToolInput::NaturalPaged{port,source,args,notice})=request.input.take() else {panic!("fixture requires the original paged input")};
                self.pointer=source.original().unwrap().retained_bytes().contiguous_at(0).unwrap().as_ptr() as usize;
                self.source=Some(source);self.metadata=Some((port,args,notice));
                cx.consume_fuel(1);cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:size,..Default::default()})?;
                return Ok(None)
            }
            if self.reader.is_none(){
                if NaturalPagedRead::admit(&mut self.source,&mut self.reader,cx)? {SURFACE_PAGED_READY.with(|value|value.set(true));}
                return Ok(None)
            }
            Ok(None)
        })();
        semio_framework_job::InteractiveJobStep::from_callback(result)
    }
    fn borrow_outcome<'a>(&'a self,descriptor:&'a semio_framework_job::JobOutcomeDescriptor)->Result<semio_framework_job::JobOutcomeView<'a>,semio_framework_value::ValueError>{descriptor.complete(None,None)}
    fn begin_close(&mut self){self.closing=true;}
    fn close_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
        if self.reader.is_some()||self.metadata.is_some(){return Ok(semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<(Option<NaturalFilePagedSource>,Option<NaturalFilePagedSource>)>().max(std::mem::size_of::<ArtifactReservedToolInput>()),depth:1,..Default::default()})}
        self.retirement.next_owner_demands::<ArtifactReservedToolInput>(self.returned.is_some(),&None,body)
    }
    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_job::InteractiveJobCloseStep as Close;
        if let Some(reader)=self.reader.as_mut(){
            let moved=cx.with_original_retirement(|same|reader.return_source(&mut self.source,same))?;
            if !moved{return Ok(Close::Blocked)}
            let source=self.source.as_ref().and_then(|owner|owner.original()).expect("returned original page owner");
            let pointer=source.retained_bytes().contiguous_at(0).unwrap().as_ptr() as usize;assert_eq!(pointer,self.pointer);
            SURFACE_PAGED_RETURNED.with(|value|value.set(pointer));self.reader=None;
            return Ok(Close::Pending{progress:semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<(Option<NaturalFilePagedSource>,Option<NaturalFilePagedSource>)>(),..Default::default()}})
        }
        if self.metadata.is_some(){
            let size=std::mem::size_of::<ArtifactReservedToolInput>();
            return semio_framework_job::close_original_retained_effect_step(cx,semio_framework_value::RetirementDemand{copy_bytes:size,depth:1,..Default::default()},|effect|{
                if !effect.performed(1)?{return Ok::<_,semio_framework_value::ValueError>(semio_framework_value::RetainedCloneStep::Progress(Default::default()))}
                let(port,args,notice)=self.metadata.take().unwrap();self.returned=Some(ArtifactReservedToolInput::NaturalPaged{port,source:self.source.take().unwrap(),args,notice});
                Ok(semio_framework_value::RetainedCloneStep::Progress(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:size,..Default::default()}))
            })
        }
        let demand=<Self as crate::tool_contract::ArtifactReservedWork<EditorApp<SurfaceEditorFixture>>>::close_demands(self,cx.retained_grant().maximum_copy_bytes)?;
        let body=cx.retained_grant().maximum_copy_bytes;semio_framework_job::close_original_effect_step(cx,demand,|effect|if self.retirement.is_empty(){let turn=self.retirement.begin_granted(&mut self.returned,effect);semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(semio_framework_value::RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),work:turn.work})}else{self.retirement.step_granted(body,effect)})
    }
    fn terminal_is_empty(&self)->bool{self.closing&&self.reader.is_none()&&self.source.is_none()&&self.metadata.is_none()&&self.returned.is_none()&&self.retirement.is_empty()}
}

#[semio_framework_async_macros::async_test]
async fn opted_paged_dispatch_retains_store_read_and_returns_exact_source_after_cancel(){
    use crate::app_contract::ArtifactApp;
    SURFACE_PAGED_READY.with(|value|value.set(false));SURFACE_PAGED_RETURNED.with(|value|value.set(0));
    let mut caller=crate::app_testing::artifact_app_laws::OriginalFixtureCaller::admit().unwrap();let mut original=caller.context();let cx=&mut original;
    let mut app=new_app::<EditorApp<SurfaceEditorFixture>>(protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()),crate::app_testing::artifact_app_laws::fixture_mounted_policy(),&mut crate::app_testing::artifact_app_laws::fixture_identity()).await;
    let(mut request,completion,snapshot,history)=surface_reserved_request(app.stores.store.snapshot_read_original().unwrap(),Vec::new(),64,cx);
    let source=semio_framework_value::paged::PagedBytes::<SURFACE_PAGED_MAX>::try_from_slice(b"id,name\n1,part\n").unwrap();
    let pointer=source.retained_bytes().contiguous_at(0).unwrap().as_ptr() as usize;
    request.tool_id=crate::tool_contract::NATURAL_SOURCE_TOOL_ID.into();request.payload_schema_id=crate::tool_contract::NATURAL_SOURCE_TOOL_SCHEMA.into();request.contract=crate::tool_contract::NATURAL_SOURCE_TOOL_CONTRACT;
    request.input=Some(ArtifactReservedToolInput::NaturalPaged{port:"fixture.original".into(),source:semio_framework_value::retirement::controlled::ControlledRetirement::new(source).unwrap_or_else(|_|panic!("controlled source")),args:Some(b"null".to_vec()),notice:NaturalFileNoticeSlot::default()});
    let lease=request.snapshot_read.lease_identity().expect("original Store read");let mut request=Some(request);let mut body=None;let mut job=None;let mut construction=semio_framework_job::OriginalConstructionAdmission::default();
    let denied=semio_framework_job::RetainedCloneGrant{maximum_items:0,..SURFACE_STEP_POLICY};
    assert!(!cx.with_retained_loan(denied,|same|<EditorApp<SurfaceEditorFixture> as ArtifactApp>::build_reserved_tool_job(&mut request,&mut body,&mut construction,same)).unwrap());
    assert_eq!(request.as_ref().unwrap().snapshot_read.lease_identity(),Some(lease));assert!(body.is_none());
    for _ in 0..crate::app_testing::artifact_app_laws::OriginalFixtureCaller::maximum_turns(){if job.is_some(){break}cx.with_retained_loan(SURFACE_STEP_POLICY,|same|{if body.is_none(){<EditorApp<SurfaceEditorFixture> as ArtifactApp>::build_reserved_tool_job(&mut request,&mut body,&mut construction,same)?;}else{ArtifactReservedToolJob::admit_boxed_original(&mut body,&mut job,same)?;}Ok(())}).unwrap();}
    assert!(request.is_none()&&body.is_none());retire_construction(&mut construction,cx);let mut job=job.expect("opted editor work admitted");surface_admit_job_origin(&mut job,cx);
    for _ in 0..64{if SURFACE_PAGED_READY.with(|value|value.get()){break}let _=surface_natural_file_step(&mut job,cx);}
    assert!(SURFACE_PAGED_READY.with(|value|value.get()),"real NaturalPaged reader admitted");
    cx.original_cancel_token().cancel_now();assert!(matches!(surface_natural_file_outcome(&mut job,cx),crate::app_testing::artifact_app_laws::FixtureStepOutcome::Cancelled));
    close_surface_natural_file_job(&mut job,cx);assert_eq!(SURFACE_PAGED_RETURNED.with(|value|value.get()),pointer);assert!(completion.take_emit().unwrap().is_none());
    drop((snapshot,history));crate::app_testing::mutation_fixture::job_close::retire_completion(completion,cx,SURFACE_JOB_POLICY);
    close_registered_fixture_app(&mut app,crate::app_testing::artifact_app_laws::fixture_mounted_policy(),cx).unwrap();let fuel=cx.fuel_remaining();drop(original);caller.retire(fuel).unwrap();
}
"""
fixture=(ROOT/FIXTURE).read_text()
if fixture.count(anchor)!=1: raise RuntimeError("fixture anchor changed")
new_fixture=fixture.replace(anchor,replacement,1)
new_laws=(ROOT/LAWS).read_text()+law
print(f"Guarded dry run: fixture anchor present; staged {len(law)} characters of integration law; no native files written.")
