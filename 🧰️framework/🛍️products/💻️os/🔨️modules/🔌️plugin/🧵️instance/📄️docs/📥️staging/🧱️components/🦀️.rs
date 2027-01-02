//! 🩻️ The media transfer component of `instance-docs` (WP6, plan section 7.3); the envelope jobs live in `instance-docs-envelope`.
use semio_plugin_document_media::{ArtifactEnvelopeDecodeRefusal, ActiveArtifactEnvelopeDecode, ActiveArtifactEnvelopeIngress, ActiveArtifactStoreReplacement, ActiveDocumentArchiveLoad};
use semio_plugin_document_media::media_export::ActiveMediaExport;
#[cfg(any(test, feature = "artifact-app-testing"))]
use std::sync::Arc;
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_media::ArtifactDownloadOutput;
use semio_plugin_ownership::bounded_ownership::{ArtifactFixedRegistry, DOCUMENT_ARCHIVE_LOAD_SLOTS};
use semio_plugin_store_lifecycle::store_lifecycle::{ArtifactOwnedDisposer, ArtifactSnapshotCloseRetention};
use pack::snapshot::ArtifactPack;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_plugin_decl_emission::Emit;
use semio_framework::FaultFrom;
use semio_plugin_job::reserved_jobs::FrameworkReservedCommitPermit;
use std::future::Future;
use std::mem::ManuallyDrop;
use crate::docs_instance_root::MediaExportPreparation;
use store::{MemberFactory, Mutation, SpaceMember};
use protocol::OpText;
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_child::SnapshotReadReturnPump;
use semio_ui_contract::*;

/// 🩺️ Media transfers: the media exports, downloads, closures and snapshot retirements of the instance.
pub struct MediaTransfers<A: ArtifactApp> {
    pub original_picker: Option<Box<semio_plugin_instance_natural_publication::picker::PickerPublication>>,
    pub natural_source: Option<Box<semio_plugin_instance_natural_publication::NaturalFilePublication>>,
    /// 📎️ The id and arguments of the file action the current natural source belongs to.
    pub natural_action: Option<(String, Vec<u8>)>,
    pub pending_reserved_producer_permit:ManuallyDrop<Option<(FrameworkReservedCommitPermit,(semio_framework_job::OperationId,semio_framework_job::Generation,usize))>>,
    pub reserved_mount:ManuallyDrop<Option<Box<semio_plugin_retained_command_operation::typed_operation::original_emission::OriginalEmissionAdmission<A>>>>,
    pub reserved_mounted_construction:semio_framework::action_bus::ResidentConstruction<Box<semio_plugin_retained_command_operation::typed_operation::MountedTypedCommandFullOperation<A>>>,
    pub reserved_receipt:Option<semio_plugin_job::original_emission::OriginalEmissionReceipt>,
    /// 🏁️ The terminal publication of the operation the reserved mount issued: registered with its operation id when the operation is mounted, filled by the first accepted acknowledgement of its terminal page whoever sends it, and taken exactly once by the custody that waits for it.
    pub reserved_terminal:Option<(u64,Option<Result<(),semio_plugin_decl_app::tool_contract::ArtifactBoundedToolFault>>)>,
    pub reserved_mount_construction:semio_framework_job::OriginalConstructionAdmission,
    pub media_exports: ArtifactFixedRegistry<ActiveMediaExport>,
    /// ⏱️ Time one export poll keeps stepping before it answers with progress; zero admits exactly one job step per poll.
    pub media_poll_budget_us: u64,
    pub media_export_preparation:ManuallyDrop<Option<Box<MediaExportPreparation<A>>>>,
    pub media_download_preparation:ManuallyDrop<Option<semio_plugin_document_media::media_export::MediaDownloadPreparation>>,
    pub media_closures: ArtifactFixedRegistry<ActiveMediaExport>,
    pub snapshot_retirements: ArtifactFixedRegistry<ArtifactSnapshotCloseRetention>,
    pub current_media_export: Option<u64>,
    pub media_submission_refusal: std::mem::ManuallyDrop<Option<semio_plugin_document_media::media_operation_refusal::MediaOperationRefusal>>,
    pub media_submission_refusal_place: std::mem::ManuallyDrop<Option<semio_framework_job::OriginalDomainReservation<semio_plugin_document_media::media_operation_refusal::MediaOperationRefusal>>>,
    pub media_submission_refusal_identity: Option<(semio_framework_job::OperationId,semio_framework_job::Generation)>,
    pub media_submission_refusal_retirement: std::mem::ManuallyDrop<Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_plugin_document_media::media_operation_refusal::MediaOperationRefusal>>>,
    pub claimed_checkout: Option<semio_plugin_decl_media::OriginalDownloadCustody>,
    pub claimed_checkout_operation: Option<u64>,
    pub claimed_checkout_generation: Option<u64>,
    pub claimed_handle_reserved: bool,
    pub segmented_downloads: ArtifactFixedRegistry<ArtifactDownloadOutput>,
    pub segmented_closures: ArtifactFixedRegistry<semio_plugin_document_media::media_export::MediaDownloadRetirement>,
}

impl<A: ArtifactApp> MediaTransfers<A> {
    /// 📏️ Quotes this component frame and its fixed original backing; input roots remain separately admitted.
    pub fn birth_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{semio_plugin_ownership::bounded_ownership::original_component_birth::<Self>(&[semio_plugin_ownership::bounded_ownership::original_registry_backing::<Self,_>(|owner|&owner.media_exports,64)?,semio_plugin_ownership::bounded_ownership::original_registry_backing::<Self,_>(|owner|&owner.media_closures,64)?,semio_plugin_ownership::bounded_ownership::original_registry_backing::<Self,_>(|owner|&owner.snapshot_retirements,64)?,semio_plugin_ownership::bounded_ownership::original_registry_backing::<Self,_>(|owner|&owner.segmented_downloads,64)?,semio_plugin_ownership::bounded_ownership::original_registry_backing::<Self,_>(|owner|&owner.segmented_closures,64)?])}

    /// 💉️ Builds the component from the parts the composer constructs first; every other field starts at its construction value.
    pub fn new() -> Self {Self::with_backing(true)}
    /// 🪹️ Empty cleanup custody retains no unneeded transfer backing.
    pub fn with_backing(backing:bool)->Self{
        Self {
            pending_reserved_producer_permit: ManuallyDrop::new(None),
            original_picker:None,
            natural_source:None,
            natural_action:None,
            reserved_mount:ManuallyDrop::new(None),
            reserved_mount_construction:Default::default(),
            reserved_mounted_construction:Default::default(),
            reserved_receipt:None,
            reserved_terminal:None,
            media_exports: if backing{ArtifactFixedRegistry::new()}else{ArtifactFixedRegistry::unallocated(64)},
            media_poll_budget_us: 50_000,
            media_export_preparation: ManuallyDrop::new(None),
            media_download_preparation: ManuallyDrop::new(None),
            media_closures: if backing{ArtifactFixedRegistry::new()}else{ArtifactFixedRegistry::unallocated(64)},
            snapshot_retirements: if backing{ArtifactFixedRegistry::new()}else{ArtifactFixedRegistry::unallocated(64)},
            current_media_export: None,
            media_submission_refusal: std::mem::ManuallyDrop::new(None),
            media_submission_refusal_place: std::mem::ManuallyDrop::new(None),
            media_submission_refusal_identity: None,
            media_submission_refusal_retirement: std::mem::ManuallyDrop::new(None),
            claimed_checkout: None,
            claimed_checkout_operation: None,
            claimed_checkout_generation: None,
            claimed_handle_reserved: false,
            segmented_downloads: if backing{ArtifactFixedRegistry::new()}else{ArtifactFixedRegistry::unallocated(64)},
            segmented_closures: if backing{ArtifactFixedRegistry::new()}else{ArtifactFixedRegistry::unallocated(64)},
        }
    }

    semio_framework_value::initialization::original_empty_fields!(EMPTY_FIELDS, empty_field_demands, initialize_empty_field_at;
        original_picker = None,
        natural_source = None,
        natural_action = None,
        pending_reserved_producer_permit = ManuallyDrop::new(None),
        reserved_mount = ManuallyDrop::new(None),
        reserved_mount_construction = Default::default(),
        reserved_mounted_construction = Default::default(),
        reserved_receipt = None,
        reserved_terminal = None,
        media_poll_budget_us = 50_000,
        current_media_export = None,
        claimed_checkout = None,
        claimed_checkout_operation = None,
        claimed_checkout_generation = None,
        claimed_handle_reserved = false,
        media_submission_refusal = ManuallyDrop::new(None),
        media_submission_refusal_place = ManuallyDrop::new(None),
        media_submission_refusal_identity = None,
        media_submission_refusal_retirement = ManuallyDrop::new(None),
    );

    /// 📋️ Counts absent transfers, fixed registry headers and other resident fields.
    pub const INITIAL_FIELDS:usize=7+Self::EMPTY_FIELDS;

    /// 📐️ Quotes one bounded media field before placing its original fixed backing.
    pub fn initial_field_demands(field:usize,offset:usize,body:usize,backing:bool)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
        use semio_framework_value::{initialization::absent_chunk_bytes,RetirementDemand};
        use semio_plugin_ownership::bounded_ownership::original_registry_backing;
        fn extent<S,T>(_:fn(&S)->&T)->usize{size_of::<T>()}
        if field<2{
            let bytes=if field==0{extent::<Self,_>(|owner|&owner.media_export_preparation)}else{extent::<Self,_>(|owner|&owner.media_download_preparation)};
            return Ok(RetirementDemand{copy_bytes:absent_chunk_bytes(bytes,offset,body.max(1))?,depth:1,..Default::default()});
        }
        macro_rules! quote_registry{
            ($key:ident)=>{RetirementDemand{copy_bytes:2*extent::<Self,_>(|owner|&owner.$key),capacity_bytes:if backing{original_registry_backing::<Self,_>(|owner|&owner.$key,64)?}else{0},depth:1,..Default::default()}}
        }
        Ok(match field{
            2=>quote_registry!(media_exports),
            3=>quote_registry!(media_closures),
            4=>quote_registry!(snapshot_retirements),
            5=>quote_registry!(segmented_downloads),
            6=>quote_registry!(segmented_closures),
            _=>return Self::empty_field_demands(field-7),
        })
    }

    /// 🌱️ Places a selected field directly in the caller's original media storage.
    /// # Safety
    /// The selected field must be exclusively owned, uninitialized storage; offsets must advance monotonically.
    pub unsafe fn initialize_field_at(target:*mut Self,field:usize,offset:usize,count:usize,backing:bool)->Result<bool,semio_framework_value::ValueError>{
        use semio_framework_value::initialization::initialize_absent_field_at;
        use std::ptr::addr_of_mut;
        unsafe{
            match field{
                0=>return initialize_absent_field_at(addr_of_mut!((*target).media_export_preparation).cast::<Option<Box<MediaExportPreparation<A>>>>(),offset,count),
                1=>return initialize_absent_field_at(addr_of_mut!((*target).media_download_preparation).cast::<Option<semio_plugin_document_media::media_export::MediaDownloadPreparation>>(),offset,count),
                7.. => return Self::initialize_empty_field_at(target,field-7,offset,count),
                _=>{},
            }
        }
        if offset!=0||count!=Self::initial_field_demands(field,0,count,backing)?.copy_bytes{
            return Err(semio_framework_value::ValueError::invariant("media registry requires its exact copy extent"));
        }
        macro_rules! place_registry{
            ($key:ident)=>{unsafe{addr_of_mut!((*target).$key).write(if backing{ArtifactFixedRegistry::new()}else{ArtifactFixedRegistry::unallocated(64)})}}
        }
        match field{
            2=>place_registry!(media_exports),
            3=>place_registry!(media_closures),
            4=>place_registry!(snapshot_retirements),
            5=>place_registry!(segmented_downloads),
            6=>place_registry!(segmented_closures),
            _=>unreachable!(),
        }
        Ok(true)
    }

    /// 📥️ Receives the exact claimed mounted completion into this original host slot.
    pub fn receive_claimed_checkout(&mut self, mounted:&semio_plugin_retained_command_operation::typed_operation::MountedTypedCommandFullOperation<A>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
        let operation=mounted.operation.operation.0;let generation=mounted.operation.generation.0;
        if operation==0{return Err(ValueError::invariant("claimed host checkout operation is zero").into())}
        if self.claimed_checkout.is_some(){return if self.claimed_checkout_operation==Some(operation)&&self.claimed_checkout_generation==Some(generation){Ok(true)}else{Err(ValueError::invariant("claimed host checkout changed operation or generation").into())}}
        if self.claimed_checkout_operation.is_some()||self.claimed_checkout_generation.is_some(){return Err(ValueError::invariant("claimed host checkout lost its owner").into())}
        let bytes=2*std::mem::size_of::<Option<u64>>()+std::mem::size_of::<bool>();let d=RetirementDemand{copy_bytes:bytes+2*std::mem::size_of::<Option<semio_plugin_decl_media::OriginalDownloadCustody>>(),depth:1,..Default::default()};
        if cx.retained_grant().maximum_items<2||cx.fuel_remaining()<2||!cx.retained_work_can_enter(d){return Ok(false)}
        let completion=mounted.completion.as_ref().ok_or_else(||ValueError::invariant("claimed host checkout lost its original completion"))?;
        let result=completion.take_claimed_download_original(&mut self.claimed_checkout,cx);
        if self.claimed_checkout.is_some(){
            self.claimed_checkout_operation=Some(operation);self.claimed_checkout_generation=Some(generation);
            if cx.is_cancelled(){
                if !cx.with_original_retirement(|cx|Ok(cx.charge_retirement_retained_item(bytes,0,0)?))?{return Err(ValueError::invariant("claimed host checkout lost its paid header").into())}
            }else{
                if !cx.charge_work_unit(){return Err(ValueError::invariant("claimed host checkout lost its paid header").into())}
                cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;
            }
        }
        result
    }
    /// 📤️ Returns the same host checkout under its Source for delivery or rollback.
    pub fn take_claimed_checkout(&mut self,operation:u64,output:&mut Option<semio_plugin_decl_media::OriginalDownloadCustody>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
        if self.claimed_checkout_operation!=Some(operation)||self.claimed_checkout.is_none(){return Err(ValueError::invariant("claimed host checkout operation changed").into())}
        let bytes=2*std::mem::size_of::<Option<u64>>()+std::mem::size_of::<bool>();let d=RetirementDemand{copy_bytes:bytes+2*std::mem::size_of::<Option<semio_plugin_decl_media::OriginalDownloadCustody>>(),depth:1,..Default::default()};
        if cx.retained_grant().maximum_items<2||cx.fuel_remaining()<2||!cx.retained_work_can_enter(d){return Ok(false)}
        if cx.is_cancelled(){self.claimed_checkout.as_mut().unwrap().begin_close()}
        let result=if cx.is_cancelled(){cx.with_original_retirement(|cx|semio_plugin_decl_media::OriginalDownloadCustody::transfer(&mut self.claimed_checkout,output,cx))}else{semio_plugin_decl_media::OriginalDownloadCustody::transfer(&mut self.claimed_checkout,output,cx)};
        if self.claimed_checkout.is_none(){
            self.claimed_checkout_operation=None;self.claimed_checkout_generation=None;self.claimed_handle_reserved=false;
            if cx.is_cancelled(){
                if !cx.with_original_retirement(|cx|Ok(cx.charge_retirement_retained_item(bytes,0,0)?))?{return Err(ValueError::invariant("claimed host checkout lost its paid header").into())}
            }else{
                if !cx.charge_work_unit(){return Err(ValueError::invariant("claimed host checkout lost its paid header").into())}
                cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;
            }
        }
        result
    }

    /// 📥️ Prepares one claimed page in host custody without donating its allocation.
    pub fn prepare_claimed_checkout_page(&mut self,operation:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_value::ValueError;
        if self.claimed_checkout_operation!=Some(operation){return Err(ValueError::invariant("claimed page operation changed").into())}
        self.claimed_checkout.as_mut().ok_or_else(||ValueError::invariant("claimed page host owner is missing"))?.prepare_claimed_page(cx)
    }
    /// 📖️ Borrows the exact resident claimed page during an original Source turn.
    pub fn with_claimed_checkout_page<R>(&mut self,operation:u64,cx:&mut semio_framework_job::StepContext<'_>,read:impl FnOnce(&[u8])->R)->Result<Option<R>,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_value::ValueError;
        if self.claimed_checkout_operation!=Some(operation){return Err(ValueError::invariant("claimed page operation changed").into())}
        let owner=self.claimed_checkout.as_mut().ok_or_else(||ValueError::invariant("claimed page host owner is missing"))?;
        owner.with_claimed_page(cx,read)
    }

    /// 🌊️ Drives one source-bound mounted download page or its exact retirement.
    pub fn mounted_download_step(&mut self,operation:u64,generation:u64,offset:u64,length:u32,action:u8,cx:&mut semio_framework_job::StepContext<'_>)->Result<(Option<(u64,Option<Vec<u8>>,bool)>,bool,bool),semio_framework_job::OriginalTurnFailure>{
        use semio_framework_value::ValueError;
        if operation==0||self.claimed_checkout_operation!=Some(operation)||self.claimed_checkout_generation!=Some(generation){return Err(ValueError::invariant("mounted download handle changed operation or generation").into())}
        match action{
            0=>{if length!=0{return Err(ValueError::invariant("mounted read carries a page length").into())}if !self.claimed_checkout.as_mut().ok_or_else(||ValueError::invariant("mounted download owner is missing"))?.claimed_page_position(offset,cx)?{return Ok((None,false,false))}let owner=self.claimed_checkout.as_mut().ok_or_else(||ValueError::invariant("mounted download owner is missing"))?;Ok((owner.read_claimed_page(offset,cx)?,false,false))},
            1=>{if length==0||length>4096{return Err(ValueError::invariant("mounted acknowledgement length is invalid").into())}let owner=self.claimed_checkout.as_mut().ok_or_else(||ValueError::invariant("mounted download owner is missing"))?;Ok((None,owner.acknowledge_claimed_page(offset,length as usize,cx)?,false))},
            2=>{let owner=self.claimed_checkout.as_mut().ok_or_else(||ValueError::invariant("mounted download owner is missing"))?;if length!=0||(!owner.is_closing()&&(!owner.claimed_page_position(offset,cx)?||owner.claimed_page_eof(cx)?!=Some(true))){return Err(ValueError::invariant("mounted download is not at EOF").into())}Ok((None,false,self.close_claimed_checkout(cx)?))},
            3=>{if length!=0{return Err(ValueError::invariant("mounted cancellation carries a page length").into())}Ok((None,false,self.close_claimed_checkout(cx)?))},
            _=>Err(ValueError::invariant("mounted download action is invalid").into()),
        }
    }
    /// 🧹️ Retires an unclaimed host checkout on its original Source; held claims remain resident.
    pub fn close_claimed_checkout(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        cx.with_original_retirement(|cx|self.close_claimed_checkout_retirement(cx))
    }
    fn close_claimed_checkout_retirement(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
        let Some(owner)=self.claimed_checkout.as_mut() else{return if self.claimed_checkout_operation.is_none()&&self.claimed_checkout_generation.is_none(){Ok(true)}else{Err(ValueError::invariant("claimed host checkout lost its owner").into())}};
        owner.validate_source(cx)?;owner.begin_close();if owner.has_claim(){if owner.return_claim_to_source(cx)?{owner.retire_reserved_download(cx)?;}return Ok(false)}
        if !owner.terminal_is_empty(){owner.close_step(cx)?;return Ok(false)}
        let bytes=2*std::mem::size_of::<Option<u64>>()+std::mem::size_of::<bool>()+std::mem::size_of::<Option<semio_plugin_decl_media::OriginalDownloadCustody>>();let d=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
        if !cx.retained_work_can_enter(d)||!cx.charge_retirement_retained_item(bytes,0,0)?{return Ok(false)}
        self.claimed_checkout.take();self.claimed_checkout_operation=None;self.claimed_checkout_generation=None;self.claimed_handle_reserved=false;Ok(true)
    }

    pub async fn take_media_export_chunk(&mut self,handle:semio_plugin_decl_media::ArtifactMediaExportHandleLoan<'_>,receiver:&mut Option<Vec<u8>>,terminal:&mut bool,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        cx.original_source_parent()?;if receiver.is_some(){return Ok(true)}let operation_id=handle.operation_id.0;
        if *terminal&&self.segmented_downloads.get(operation_id).is_none(){return Ok(true)}
        self.snapshot_retirements.get(operation_id).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download chunk receiving lost its original source"))?.validate(cx)?;
        let output=self.segmented_downloads.get(operation_id).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download chunk receiving has no exact output"))?;
        if !output.owns_media_export_loan(handle){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download chunk receiving requires its exact handle").into())}
        if self.media_closures.get(operation_id).is_some_and(|active| active.download_completion.awaits_original_poll()) {
            return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "download chunks require acknowledged media export completion").into());
        }
        if !*terminal{if !output.chunks.take_chunk_original(receiver,terminal,cx)?{return Ok(false)}return Ok(receiver.is_some())}
        if !output.terminal_is_empty(){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download EOF retains unread original chunks").into())}
        let grant=cx.retained_grant();let bytes=size_of::<semio_plugin_decl_media::ArtifactDownloadOutput>()+size_of::<semio_plugin_document_media::media_export::MediaDownloadRetirement>();if cx.should_yield()||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(false)}
        if !self.segmented_closures.can_insert(operation_id){return Ok(false)}let output=self.segmented_downloads.remove(operation_id).expect("checked exact original download");self.segmented_closures.insert_admitted(operation_id,semio_plugin_document_media::media_export::MediaDownloadRetirement::pending(output));cx.consume_retained(semio_framework_value::retained_clone::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);Ok(true)
    }

    /// 🔎️ Borrows the exact unretired terminal lineage only while its original actor frontier remains live.
    pub fn terminal_media_export_eligible<'a>(&'a self,stores:&semio_plugin_instance_stores::stores_components::InstanceStores<A>,handle:semio_plugin_decl_media::ArtifactMediaExportHandleLoan<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<&'a semio_plugin_decl_media::ArtifactMediaExportLineage>,semio_framework_job::OriginalTurnFailure>{
        cx.original_source_parent()?;
        if cx.should_yield()||cx.is_cancelled(){return Ok(None)}
        let operation=handle.operation_id.0;
        let Some(source)=self.snapshot_retirements.get(operation)else{return Ok(None)};
        source.validate(cx)?;
        let Some(output)=self.segmented_closures.get(operation).and_then(|owner|owner.unopened_media_output(handle))else{return Ok(None)};
        let Some(lineage)=output.media_export_lineage.as_ref()else{return Ok(None)};
        if !crate::docs_render::media_export_witness_is_live(stores,handle.parent_document_id,&lineage.witness,lineage.window_id.as_deref()){return Ok(None)}
        Ok(Some(lineage))
    }

    /// 🛑️ Transfers one exact action download to the existing bounded retirement lane.
    pub fn retire_segmented_download(&mut self, operation_id: u64) -> Result<(), semio_framework::Fault> {
        let error = |message| semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new("interactive-job.unknown-segmented-download"), message);
        if self.segmented_closures.get(operation_id).is_some() { return Ok(()); }
        let output = self.segmented_downloads.get(operation_id).ok_or_else(|| error("unknown segmented download operation"))?;
        if output.media_export_handle.is_some() { return Err(error("media export requires its full handle")); }
        if !self.segmented_closures.can_insert(operation_id) { return Err(error("segmented download retirement is saturated")); }
        let output = self.segmented_downloads.remove(operation_id).ok_or_else(|| error("segmented download changed before retirement"))?;
        self.segmented_closures.insert_admitted(operation_id,semio_plugin_document_media::media_export::MediaDownloadRetirement::pending(output));
        Ok(())
    }

    pub async fn take_segmented_download_chunk(&mut self, operation_id: u64) -> Result<Option<Vec<u8>>, semio_framework::Fault> {
        let output = self.segmented_downloads.get(operation_id).ok_or_else(|| semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new("interactive-job.unknown-segmented-download"), format!("unknown segmented download operation {operation_id}")))?;
        if output.media_export_handle.is_some() {
            return Err(semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new("interactive-job.segmented-download-authority"), "media export requires its full handle"));
        }
        let chunk = output.chunks.take_chunk()?;
        if chunk.is_none() {
            let output =
                self.segmented_downloads.remove(operation_id).ok_or_else(|| semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new("interactive-job.segmented-download-authority"), "terminal segmented download changed before exact removal"))?;
            if !output.terminal_is_empty() {
                self.segmented_downloads.insert_admitted(operation_id, output);
                return Err(semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new("interactive-job.segmented-download-terminal-not-empty"), "terminal segmented download retained unread chunks"));
            }
            drop(output);
        }
        Ok(chunk)
    }
}

pub use semio_plugin_instance_docs_envelope::{EnvelopeJobs, ReplayIngressPoll};
