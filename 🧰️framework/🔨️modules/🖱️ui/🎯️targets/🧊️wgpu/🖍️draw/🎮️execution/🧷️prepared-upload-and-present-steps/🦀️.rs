//! 🧷️ Prepared upload and present steps: the prepared upload step, the begin present and the prepared present advance. See [`super`].

use super::*;
use super::gpu_context_and_meshes::PreviewStage;

const PREVIEW_GPU_BYTES: u64 = 64 * 1024 * 1024;
const PREVIEW_COPY_STEP_BYTES: u64 = 256 * 1024;

fn preview_budget_admits(resident:u64,requested:u64)->bool { requested>0 && resident.checked_add(requested).is_some_and(|total|total<=PREVIEW_GPU_BYTES) }
fn preview_pages_equal(a:&semio_ui_prepared::PreparedMeshPreviewPage,b:&semio_ui_prepared::PreparedMeshPreviewPage)->bool { let a=a.as_slice();let b=b.as_slice();a.len()==b.len()&&a.iter().zip(b).all(|(x,y)|x.vertex==y.vertex&&x.position.iter().chain(x.normal.iter()).zip(y.position.iter().chain(y.normal.iter())).all(|(a,b)|a.to_bits()==b.to_bits())) }
fn preview_pending_witness(candidates:&[Option<(RasterTextureWitness,u32,bool,semio_ui_prepared::PreparedMeshPreviewPage)>],accepted:usize,witness:RasterTextureWitness)->bool{candidates.get(accepted..).is_some_and(|rows|rows.iter().flatten().any(|candidate|candidate.0==witness))}
fn preview_should_retire(last:Option<RasterTextureWitness>,invalid:bool,protected:Option<RasterTextureWitness>,current:RasterTextureWitness)->bool{protected!=Some(current)&&last!=Some(current)&&(last.is_some()||invalid)}
fn preview_commit_matches(owner:&semio_ui_prepared::PreparedMeshPreviewIdentity,handle:Option<semio_ui_prepared::PreparedMeshPreviewIdentity>,drawn:Option<RasterTextureWitness>,witness:RasterTextureWitness,key:&str,version:u64)->bool{handle==Some(*owner)&&drawn==Some(witness)&&owner.key()==key&&owner.version()==version}
fn preview_frame_cancelled(drawn:Option<RasterTextureWitness>,witness:Option<RasterTextureWitness>,cancelled:bool)->bool{witness.is_some()&&drawn==witness&&cancelled}
#[derive(Debug,PartialEq,Eq)]
enum PreviewFencePoll{Pending,Complete,Failed}
fn preview_fence_poll(result:Result<bool,gpu_device::ResourceFault>)->PreviewFencePoll{match result{Ok(false)=>PreviewFencePoll::Pending,Ok(true)=>PreviewFencePoll::Complete,Err(_)=>PreviewFencePoll::Failed}}

fn begin_preview_fence(device:&gpu_device::Device,queue:&gpu_device::Queue,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<gpu_device::Submission>,semio_framework_job::OriginalTurnFailure>{
    use semio_framework_value::retirement::allocation_return::{admit_shared_allocation,shared_allocation_value_demand,shared_allocation_work_demand};
    let demand=shared_allocation_value_demand::<std::sync::atomic::AtomicBool>()?;let work=shared_allocation_work_demand();
    let mut quote=cx.retained_grant();quote.maximum_items=1;quote.maximum_copy_bytes=demand.copy_bytes;quote.maximum_capacity_bytes=demand.capacity_bytes;quote.maximum_release_bytes=demand.release_bytes;quote.maximum_depth=demand.depth;
    let Some((result,_))=cx.with_original_effect(quote,|_,effect|->Result<Option<(gpu_device::Submission,semio_framework_job::RetainedCloneProgress)>,semio_framework_value::ValueError>{
        if !effect.funds(demand,work)?{return Ok(None)}
        if !effect.performed(work)?{return Err(semio_framework_value::ValueError::invariant("preview fence work refused"))}
        let allocation=admit_shared_allocation(std::sync::atomic::AtomicBool::new(false),effect.grant(),effect.actual());
        let (signal,progress)=allocation.result.map_err(|(error,_)|error)?;
        let encoder=device.create_command_encoder(&gpu_device::CommandEncoderDescriptor{label:Some("preview_retirement_fence")});
        let submission=queue.submit_with_completion(encoder.finish(),signal).map_err(|_|semio_framework_value::ValueError::invariant("preview fence session changed"))?;
        Ok(Some((submission,progress)))
    })? else{return Ok(None)};
    let Some((submission,progress))=result? else{return Ok(None)};cx.consume_retained(progress)?;cx.consume_fuel(1);Ok(Some(submission))
}

fn close_preview_fence(slot:&mut Option<gpu_device::Submission>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
    let Some(fence)=slot.as_ref() else{return Ok(true)};
    if !fence.completion_unshared(){return Ok(false)}
    let bytes=semio_framework_value::retirement::allocation_return::shared_allocation_bytes::<std::sync::atomic::AtomicBool>();
    let mut quote=cx.retained_grant();quote.maximum_items=1;quote.maximum_copy_bytes=std::mem::size_of::<gpu_device::Submission>();quote.maximum_capacity_bytes=0;quote.maximum_release_bytes=bytes;quote.maximum_depth=1;
    let mut closed=false;
    semio_ui_prepared::retirement::prepared_close_turn(cx,quote,|effect|{
        if !effect.performed(1)?{return Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress:Default::default()})}
        drop(slot.take());closed=true;
        Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress:semio_framework_job::RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<gpu_device::Submission>(),released_bytes:bytes,..Default::default()}})
    })?;Ok(closed)
}

#[cfg(test)]
mod preview_tests {
    use super::*;
    #[test]
    fn sample_identity_preserves_signed_zero() {
        let mut a=semio_ui_prepared::PreparedMeshPreviewPage::new();
        let mut b=semio_ui_prepared::PreparedMeshPreviewPage::new();
        let patch=semio_ui_prepared::PreparedMeshPreviewPatch{vertex:0,position:[0.0;3],normal:[0.0;3]};
        a.try_push(patch).unwrap();b.try_push(semio_ui_prepared::PreparedMeshPreviewPatch{position:[-0.0,0.0,0.0],..patch}).unwrap();
        assert!(preview_pages_equal(&a,&a));assert!(!preview_pages_equal(&a,&b));
    }
    #[test]
    fn abort_only_selects_unaccepted_witnesses(){
        let a=RasterTextureWitness{scene_revision:1,preview_generation:1,operation:1};let b=RasterTextureWitness{operation:2,..a};
        let pages=[Some((a,0,false,semio_ui_prepared::PreparedMeshPreviewPage::new())),Some((b,1,true,semio_ui_prepared::PreparedMeshPreviewPage::new()))];
        assert!(preview_pending_witness(&pages,0,a));assert!(!preview_pending_witness(&pages,1,a));assert!(preview_pending_witness(&pages,1,b));assert!(!preview_pending_witness(&pages,2,b));
    }
    #[test]
    fn accepted_owner_waits_for_first_use_and_retired_predecessor(){
        let a=RasterTextureWitness{scene_revision:1,preview_generation:1,operation:1};let b=RasterTextureWitness{operation:2,..a};
        assert!(!preview_should_retire(None,false,None,a));assert!(!preview_should_retire(Some(a),false,None,a));assert!(preview_should_retire(Some(a),false,None,b));assert!(preview_should_retire(None,true,None,b));assert!(!preview_should_retire(Some(b),true,None,b));
    }
    #[test]
    fn undrawn_replacement_preserves_the_previous_alias() {
        let a=RasterTextureWitness{scene_revision:1,preview_generation:1,operation:1};
        let b=RasterTextureWitness{operation:2,..a};
        for row in include_str!("🧪️tests/preview-retention.csv").lines(){
            let fields:Vec<_>=row.split(',').collect();
            let previous=if fields[1]=="1"{Some(a)}else{Some(b)};
            let protected=(fields[2]=="1").then_some(b);
            assert_eq!(preview_should_retire(previous,false,protected,b),fields[3]=="1","{}",fields[0]);
        }
    }
    #[test]
    fn presented_draw_requires_exact_receipt_and_witness() {
        let owner=semio_ui_prepared::PreparedMeshPreviewIdentity::new("@world-preview/a",7,"base",3).unwrap();
        let other=semio_ui_prepared::PreparedMeshPreviewIdentity::new("@world-preview/a",7,"other",3).unwrap();
        let witness=RasterTextureWitness{scene_revision:1,preview_generation:2,operation:3};
        for row in include_str!("🧪️tests/preview-presented.csv").lines(){
            let fields:Vec<_>=row.split(',').collect();
            let handle=Some(if fields[1]=="1"{owner}else{other});
            let key=if fields[2]=="1"{owner.key()}else{"@world-preview/b"};
            let version=if fields[3]=="1"{7}else{8};
            let drawn=match fields[4]{"1"=>Some(witness),"2"=>Some(RasterTextureWitness{operation:4,..witness}),_=>None};
            assert_eq!(preview_commit_matches(&owner,handle,drawn,witness,key,version),fields[5]=="1","{}",fields[0]);
        }
    }
    #[test]
    fn cancelled_draw_rejects_only_its_unpresented_witness() {
        let current=RasterTextureWitness{scene_revision:1,preview_generation:2,operation:3};
        let other=RasterTextureWitness{operation:4,..current};
        for row in include_str!("🧪️tests/preview-cancelled-frame.csv").lines() {
            let fields:Vec<_>=row.split(',').collect();
            let drawn=match fields[1]{"current"=>Some(current),"other"=>Some(other),_=>None};
            let witness=if fields[2]=="current"{Some(current)}else{None};
            assert_eq!(preview_frame_cancelled(drawn,witness,fields[3]=="1"),fields[4]=="1","{}",fields[0]);
        }
    }
    #[test]
    fn fence_poll_failure_is_terminal(){for row in include_str!("🧪️tests/fence.csv").lines(){let(input,expected)=row.split_once(',').unwrap();let result=match input{"pending"=>Ok(false),"complete"=>Ok(true),_=>Err(gpu_device::ResourceFault::Backend("lost"))};assert_eq!(format!("{:?}",preview_fence_poll(result)),expected);}}
}

// #region gpu
impl GpuContext {
    /// 🔎️ Whether committed packet mesh use must be tracked for preview retirement.
    pub fn preview_tracking_required(&self)->bool{self.preview_stage.is_some()||self.accepted_previews.iter().any(Option::is_some)}
    /// 👁️ Marks an exact alias used by the committed packet's bounded draw scan.
    pub(super) fn record_preview_draw(owners:&mut [Option<PreviewStage>],witness:Option<RasterTextureWitness>,key:&str,version:u64) {
        let Some(witness)=witness else{return};
        if let Some(owner)=owners.iter_mut().flatten().find(|owner|owner.identity.key()==key&&owner.identity.version()==version){owner.drawn=Some(witness)}
    }

    pub fn note_preview_use(&mut self,witness:RasterTextureWitness,key:&str,version:u64)->Result<(),&'static str>{
        let mut presented=false;
        if let Some(owner)=self.accepted_previews.iter_mut().flatten().find(|owner|preview_commit_matches(&owner.identity,owner.handle.as_ref().and_then(|handle|handle.identity()),owner.drawn,witness,key,version)){
            if owner.handle.as_ref().is_some_and(|handle|handle.acknowledge_presented()){owner.last_used=Some(witness);presented=true}
        }
        if !presented && semio_ui_prepared::PreparedMeshPreviewIdentity::is_preview_key(key) {
            for owner in self.accepted_previews.iter_mut().flatten().filter(|owner|owner.identity.key()==key){owner.protected=Some(witness)}
        }
        Ok(())
    }

    /// 🧹️ Retires one previously visible alias absent from the committed packet after its predecessor closes.
    pub fn retire_unreferenced_accepted_preview_step(&mut self,witness:RasterTextureWitness,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        let Some(identity)=self.accepted_previews.iter().flatten().find(|owner|preview_should_retire(owner.last_used,owner.handle.as_ref().is_some_and(|handle|matches!(handle.status(),semio_ui_prepared::PreparedMeshPreviewStatus::Invalid{..})),owner.protected,witness)).map(|owner|owner.identity) else{return Ok(true)};
        self.retire_accepted_preview_step(&identity,cx)
    }
    /// 📌️ Moves a fully accepted sample into bounded visible-owner custody.
    pub fn promote_preview_owner_step(&mut self,identity:&semio_ui_prepared::PreparedMeshPreviewIdentity,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if self.preview_stage.as_ref().is_some_and(|stage|stage.identity==*identity&&stage.handle.as_ref().is_some_and(|handle|handle.is_cancelled())){return self.retire_cancelled_preview_stage_step(identity,cx)}
        if self.accepted_previews.iter().flatten().any(|owner|owner.identity==*identity){return Ok(true)}
        let Some(stage)=self.preview_stage.as_ref() else{return Ok(false)};
        if stage.identity!=*identity||!stage.sequence.sealed()||stage.accepted!=stage.candidate_len||stage.handle.is_none(){return Ok(false)}
        let Some(index)=self.accepted_previews.iter().position(Option::is_none) else{return Ok(false)};
        let bytes=std::mem::size_of::<PreviewStage>();let grant=cx.retained_grant();
        if cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}
        cx.consume_retained(semio_framework_job::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);
        self.accepted_previews[index]=self.preview_stage.take();Ok(true)
    }

    /// 🧹️ Retires an accepted alias after its last referencing packet has closed.
    pub fn retire_accepted_preview_step(&mut self,identity:&semio_ui_prepared::PreparedMeshPreviewIdentity,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        let Some(index)=self.accepted_previews.iter().position(|owner|owner.as_ref().is_some_and(|owner|owner.identity==*identity)) else{return Ok(true)};
        let owner=self.accepted_previews[index].as_mut().expect("accepted preview exists");
        if !owner.fence_closed{
            if owner.retirement_fence.is_none(){owner.retirement_fence=begin_preview_fence(&self.roots.device,&self.roots.queue,cx)?;return Ok(false)}
            match preview_fence_poll(owner.retirement_fence.as_ref().expect("preview fence exists").poll()){PreviewFencePoll::Complete=>{},PreviewFencePoll::Pending=>return Ok(false),PreviewFencePoll::Failed=>{if let Some(handle)=owner.handle.as_ref(){handle.invalidate()}return Err(semio_framework_value::ValueError::invariant("preview retirement fence polling failed").into())}}
            owner.fence_closed=close_preview_fence(&mut owner.retirement_fence,cx)?;return Ok(false)
        }
        if let Some(handle)=owner.handle.as_mut(){
            handle.invalidate();let demand=handle.close_demand();let mut quote=cx.retained_grant();quote.maximum_items=1;quote.maximum_copy_bytes=demand.copy_bytes;quote.maximum_capacity_bytes=demand.capacity_bytes;quote.maximum_release_bytes=demand.release_bytes;quote.maximum_depth=demand.depth;let mut closed=false;
            semio_ui_prepared::retirement::prepared_close_turn(cx,quote,|effect|match handle.close_step(effect)?{Some(progress)=>{closed=true;Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress})},None=>Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress:Default::default()})})?;
            if closed{owner.handle=None}return Ok(false)
        }
        self.mesh_store.retire_preview(identity.key(),identity.version());self.accepted_previews[index]=None;Ok(false)
    }
    /// 🧹️ Closes the preview receipt and resources under the original caller's retirement grant.
    pub fn close_preview_owner_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if self.preview_stage.is_none(){if let Some(identity)=self.accepted_previews.iter().flatten().next().map(|owner|owner.identity){return self.retire_accepted_preview_step(&identity,cx)}return Ok(true)}
        let Some(stage)=self.preview_stage.as_mut() else{return Ok(true)};
        if !stage.fence_closed{
            if stage.retirement_fence.is_none(){stage.retirement_fence=begin_preview_fence(&self.roots.device,&self.roots.queue,cx)?;return Ok(false)}
            match preview_fence_poll(stage.retirement_fence.as_ref().expect("preview stage fence exists").poll()){PreviewFencePoll::Complete=>{},PreviewFencePoll::Pending=>return Ok(false),PreviewFencePoll::Failed=>{if let Some(handle)=stage.handle.as_ref(){handle.invalidate()}return Err(semio_framework_value::ValueError::invariant("preview stage retirement fence polling failed").into())}}
            stage.fence_closed=close_preview_fence(&mut stage.retirement_fence,cx)?;return Ok(false)
        }
        if let Some(handle)=stage.handle.as_mut(){
            handle.invalidate();
            let demand=handle.close_demand();
            let mut quote=cx.retained_grant();quote.maximum_items=1;quote.maximum_copy_bytes=demand.copy_bytes;quote.maximum_capacity_bytes=demand.capacity_bytes;quote.maximum_release_bytes=demand.release_bytes;quote.maximum_depth=demand.depth;
            let mut closed=false;
            semio_ui_prepared::retirement::prepared_close_turn(cx,quote,|effect|match handle.close_step(effect)?{Some(progress)=>{closed=true;Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress})},None=>Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress:Default::default()})})?;
            if closed{stage.handle=None}return Ok(false)
        }
        let identity=stage.identity;
        self.mesh_store.retire_preview(identity.key(),identity.version());
        self.preview_stage=None;
        Ok(false)
    }

    /// 🧹️ Retires only the superseded staging owner under the caller's grant.
    pub fn retire_cancelled_preview_stage_step(&mut self,identity:&semio_ui_prepared::PreparedMeshPreviewIdentity,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if self.preview_stage.as_ref().is_none_or(|stage|stage.identity!=*identity){return Ok(true)}
        self.close_preview_owner_step(cx)?;
        Ok(self.preview_stage.as_ref().is_none_or(|stage|stage.identity!=*identity))
    }

    /// 🏁️ Whether all GPU preview staging and receipt custody has closed.
    pub fn preview_owner_terminal_is_empty(&self)->bool{self.preview_stage.is_none()&&self.accepted_previews.iter().all(Option::is_none)}

    /// 🚫️ Invalidates and retires a sample containing an unaccepted page of this frame.
    pub fn abort_preview_candidate_step(&mut self,witness:RasterTextureWitness,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        let Some(stage)=self.preview_stage.as_ref() else{return Ok(true)};
        if !preview_pending_witness(&stage.candidates,stage.accepted,witness){return Ok(true)}
        self.close_preview_owner_step(cx)
    }
    /// 🤝️ Checks the exact completed candidate and its funded receipt before handoff.
    pub fn preview_handoff_state(&self,witness:RasterTextureWitness,identity:&semio_ui_prepared::PreparedMeshPreviewIdentity,page_index:u32,final_page:bool,patches:&semio_ui_prepared::PreparedMeshPreviewPage,acknowledger:&semio_ui_prepared::PreparedMeshPreviewAcknowledger)->Result<semio_ui_prepared::PreparedMeshPreviewHandoffState,&'static str>{
        use semio_ui_prepared::PreparedMeshPreviewHandoffState::{AlreadyAccepted,NeedFork,Ready};
        let stage=self.preview_stage.as_ref().ok_or("preview stage missing")?;
        if stage.identity!=*identity || acknowledger.identity()!=Some(*identity) { return Err("preview receipt identity changed"); }
        let same=|(w,p,f,values):&(RasterTextureWitness,u32,bool,semio_ui_prepared::PreparedMeshPreviewPage)|*w==witness&&*p==page_index&&*f==final_page&&preview_pages_equal(values,patches);
        if stage.candidates[..stage.accepted].iter().flatten().any(same) { return if stage.handle.as_ref()==Some(acknowledger){Ok(AlreadyAccepted)}else{Err("preview receipt changed")}; }
        if stage.accepted>=stage.candidate_len||!stage.candidates.get(stage.accepted).and_then(Option::as_ref).is_some_and(same)||final_page&&stage.mesh.is_some(){return Err("preview candidate incomplete");}
        match stage.handle.as_ref(){None=>Ok(NeedFork),Some(handle) if handle==acknowledger=>Ok(Ready),Some(_)=>Err("preview receipt changed")}
    }

    /// 🎟️ Transfers the paid presenter handle to its exact staging owner.
    pub fn accept_preview_handle(&mut self,identity:&semio_ui_prepared::PreparedMeshPreviewIdentity,handle:semio_ui_prepared::PreparedMeshPreviewAcknowledger)->Result<(),semio_ui_prepared::PreparedMeshPreviewAcknowledger>{
        let Some(stage)=self.preview_stage.as_mut() else{return Err(handle)};
        if stage.identity!=*identity||handle.identity()!=Some(*identity)||stage.handle.is_some(){return Err(handle)}
        stage.handle=Some(handle);Ok(())
    }

    /// ✅️ Commits a completed page only after its frame is accepted.
    pub fn commit_preview_page(&mut self,witness:RasterTextureWitness,identity:&semio_ui_prepared::PreparedMeshPreviewIdentity,page_index:u32,final_page:bool,patches:&semio_ui_prepared::PreparedMeshPreviewPage,acknowledger:&semio_ui_prepared::PreparedMeshPreviewAcknowledger)->Result<bool,&'static str>{
        use semio_ui_prepared::PreparedMeshPreviewHandoffState::{AlreadyAccepted,Ready};
        match self.preview_handoff_state(witness,identity,page_index,final_page,patches,acknowledger)?{AlreadyAccepted=>return Ok(true),Ready=>{},_=>return Err("preview receipt has no paid handle")}
        let stage=self.preview_stage.as_mut().expect("checked preview stage");
        match acknowledger.acknowledge(page_index,final_page){
            semio_ui_prepared::PreparedMeshPreviewAcknowledgement::Accepted=>{stage.accepted+=1;Ok(true)},
            semio_ui_prepared::PreparedMeshPreviewAcknowledgement::Cancelled=>Ok(false),
            semio_ui_prepared::PreparedMeshPreviewAcknowledgement::Refused=>Err("preview receipt rejected acknowledgement"),
        }
    }

    pub fn apply_prepared_upload_step(&mut self, packet: &PreparedRenderPacket, index: usize, candidate: RasterTextureWitness, expected: RasterTextureWitness) -> Result<bool, String> {
        let Some(upload) = packet.uploads().get(index) else { return Ok(true) };
        let complete = match upload {
            #[cfg(any(test, feature = "testkit"))]
            PreparedRenderUpload::GlyphAtlas { pixels, width, height } => {
                self.atlas_upload = None;
                self.pipelines.upload_glyph_atlas(&self.roots.queue, pixels, *width, *height);
                true
            }
            #[cfg(any(test, feature = "testkit"))]
            PreparedRenderUpload::IconAtlas { pixels, width, height } => {
                self.atlas_upload = None;
                self.pipelines.upload_icon_atlas(&self.roots.queue, pixels, *width, *height);
                true
            }
            PreparedRenderUpload::GlyphAtlasPages { pixels } => {
                let cursor = match self.atlas_upload {
                    Some(cursor) if cursor.generation == packet.preview_generation() && cursor.upload == index => cursor,
                    _ => PreparedAtlasUploadCursor { generation: packet.preview_generation(), upload: index, page: 0 },
                };
                let Some((bytes, start_row, rows)) = pixels.page(cursor.page) else {
                    self.atlas_upload = None;
                    return Ok(true);
                };
                self.pipelines.upload_glyph_atlas_page(&self.roots.queue, bytes, pixels.width(), start_row, rows);
                let page = cursor.page.checked_add(1).ok_or_else(|| "glyph atlas page cursor exhausted".to_string())?;
                if page == pixels.len() {
                    self.atlas_upload = None;
                    true
                } else {
                    self.atlas_upload = Some(PreparedAtlasUploadCursor { page, ..cursor });
                    false
                }
            }
            PreparedRenderUpload::IconAtlasPages { pixels } => {
                let cursor = match self.atlas_upload {
                    Some(cursor) if cursor.generation == packet.preview_generation() && cursor.upload == index => cursor,
                    _ => PreparedAtlasUploadCursor { generation: packet.preview_generation(), upload: index, page: 0 },
                };
                let Some((bytes, start_row, rows)) = pixels.page(cursor.page) else {
                    self.atlas_upload = None;
                    return Ok(true);
                };
                self.pipelines.upload_icon_atlas_page(&self.roots.queue, bytes, pixels.width(), start_row, rows);
                let page = cursor.page.checked_add(1).ok_or_else(|| "icon atlas page cursor exhausted".to_string())?;
                if page == pixels.len() {
                    self.atlas_upload = None;
                    true
                } else {
                    self.atlas_upload = Some(PreparedAtlasUploadCursor { page, ..cursor });
                    false
                }
            }
            #[cfg(any(test, feature = "testkit"))]
            PreparedRenderUpload::Raster { key, pixels, width, height } => {
                let identity = RasterContentIdentity::test_pixels(*width, *height, pixels).ok_or_else(|| "raster test identity overflowed".to_string())?;
                if !self.raster_store.prepare_admission_step(key, *width, *height,1, identity, candidate).map_err(str::to_owned)? {
                    return Ok(false);
                }
                self.ensure_raster_texture_step(key, RasterUploadPixels::Contiguous(pixels), *width, *height, candidate, expected).map_err(str::to_owned)?
            }
            PreparedRenderUpload::RasterPages { key, pixels } => {
                if pixels.frame_generation() != packet.preview_generation() {
                    return Err("prepared raster producer generation is stale".into());
                }
                if !self.raster_store.prepare_admission_step(key, pixels.width(), pixels.height(),1, pixels.content_identity(), candidate).map_err(str::to_owned)? {
                    return Ok(false);
                }
                self.ensure_raster_texture_step(key, RasterUploadPixels::Pages(pixels), pixels.width(), pixels.height(), candidate, expected).map_err(str::to_owned)?
            }
            PreparedRenderUpload::SceneRaster { key, lease } => {
                let descriptor = lease.identity().descriptor();
                if !self.raster_store.prepare_admission_step(key, descriptor.width, descriptor.height,RasterUploadPixels::Scene(lease).mip_levels(descriptor.width,descriptor.height), lease.identity().content(), candidate).map_err(str::to_owned)? {
                    return Ok(false);
                }
                self.ensure_raster_texture_step(key, RasterUploadPixels::Scene(lease), descriptor.width, descriptor.height, candidate, expected).map_err(str::to_owned)?
            }
            PreparedRenderUpload::Mesh { key, version, lease } => self.ensure_mesh_step(key, *version, *lease).map_err(str::to_owned)?,
            PreparedRenderUpload::MeshPreview { acknowledger: Some(owner), .. } if owner.is_cancelled() => true,
            PreparedRenderUpload::MeshPreview { identity, page_index, final_page, patches, .. } => self.apply_preview_step(candidate, *identity, *page_index, *final_page, patches)?,
            #[allow(unreachable_patterns)]
            _ => return Err("raw glyph, icon and raster uploads are testkit-only".to_string()),
        };
        Ok(complete)
    }

    /// 🧬️ Advances one admitted base-copy or sparse patch step for a candidate sample.
    pub fn apply_preview_step(&mut self, witness: RasterTextureWitness, identity: semio_ui_prepared::PreparedMeshPreviewIdentity, page_index:u32, final_page:bool, patches:&semio_ui_prepared::PreparedMeshPreviewPage)->Result<bool,String>{
        if patches.as_slice().is_empty(){return Err("empty preview page".into())}
        if self.preview_stage.is_none() {
            if page_index!=0 { return Err("preview starts with a nonzero page".into()); }
            let base=self.mesh_store.original_mesh(identity.base_key(),identity.base_version()).ok_or("preview base is not resident")?;
            let bytes=base.vertex_buffer.as_ref().map_or(0,|buffer|buffer.size()).checked_add(base.index_buffer.as_ref().map_or(0,|buffer|buffer.size())).ok_or("preview size overflow")?;
            let resident=self.mesh_store.preview_bytes().ok_or("preview ledger overflow")?;
            if !preview_budget_admits(resident,bytes) { return Err("preview GPU byte credits exhausted".into()); }
            let mesh=PreviewMeshGpu::new(&self.roots.device,identity.base_key(),identity.base_version(),base).map_err(str::to_owned)?;
            let mut candidates=std::array::from_fn(|_|None);candidates[0]=Some((witness,page_index,final_page,patches.clone()));
            self.preview_stage=Some(PreviewStage{identity,mesh:Some(mesh),sequence:Default::default(),candidates,candidate_len:0,patch:0,bytes,handle:None,accepted:0,last_used:None,drawn:None,protected:None,retirement_fence:None,fence_closed:false});
            return Ok(false);
        }
        let stage=self.preview_stage.as_mut().expect("preview stage exists");
        if stage.identity!=identity { return Err("another preview sample is staging".into()); }
        if stage.candidates[..stage.candidate_len].iter().flatten().any(|(w,p,f,values)|*w==witness&&*p==page_index&&*f==final_page&&preview_pages_equal(values,patches)){return Ok(true)}
        if stage.accepted==stage.candidate_len && stage.candidate_len>0 && u64::from(page_index)==stage.sequence.next_page(){stage.candidates=std::array::from_fn(|_|None);stage.candidate_len=0;stage.accepted=0;}
        if let Some((old_witness,old_page,old_final,old_patches))=stage.candidates.get(stage.candidate_len).and_then(Option::as_ref) {
            if *old_witness!=witness || *old_page!=page_index || *old_final!=final_page || !preview_pages_equal(old_patches,patches) { return Err("preview candidate changed before acceptance".into()); }
        } else {
            if stage.candidate_len==stage.candidates.len(){return Err("preview candidate credits exhausted".into())}
            match stage.sequence.classify(page_index,final_page,patches) {
                semio_ui_prepared::PreparedMeshPreviewPageDisposition::Duplicate => return Ok(true),
                semio_ui_prepared::PreparedMeshPreviewPageDisposition::Refused => return Err("preview page sequence refused".into()),
                semio_ui_prepared::PreparedMeshPreviewPageDisposition::Next => {}
            }
            stage.candidates[stage.candidate_len]=Some((witness,page_index,final_page,patches.clone()));
            stage.patch=0;
        }
        if stage.mesh.is_none() { return Ok(true); }
        let mesh=stage.mesh.as_mut().expect("preview staging mesh exists");
        let base=self.mesh_store.original_mesh(identity.base_key(),identity.base_version()).ok_or("preview base retired")?;
        if !mesh.copy_step(&self.roots.device,&self.roots.queue,identity.base_key(),identity.base_version(),base,PREVIEW_COPY_STEP_BYTES).map_err(str::to_owned)? { return Ok(false); }
        if let Some(patch)=patches.as_slice().get(stage.patch) {
            mesh.patch(&self.roots.queue,PreviewVertexPatch{vertex:patch.vertex,position:patch.position,normal:patch.normal}).map_err(str::to_owned)?;
            stage.patch+=1;
            return Ok(false);
        }
        if final_page {
            mesh.seal().map_err(str::to_owned)?;
            let mesh=stage.mesh.take().expect("sealed preview exists");
            if let Err(mesh)=self.mesh_store.install_preview(identity.key(),identity.version(),mesh) { stage.mesh=Some(mesh); return Err("preview publication refused".into()); }
        }
        if !stage.sequence.commit(page_index,final_page,patches){return Err("preview sequence changed".into())}
        stage.candidate_len+=1;stage.patch=0;Ok(true)
    }

    pub fn begin_prepared_present(&mut self, packet: &PreparedRenderPacket, witness: RasterTextureWitness) -> Result<PreparedGpuPresentCursor, String> {
        let mut cursor = PreparedGpuPresentCursor::begin(packet.scene_revision(), packet.preview_generation()).ok_or_else(|| "prepared GPU cursor generation or abandonment admission was exhausted".to_string())?;
        self.raster_store.begin_presenting(witness).map_err(str::to_owned)?;
        cursor.witness = Some(witness);
        self.accepted_offscreen = None;
        Ok(cursor)
    }

    /// 🚦 Advances one fixed command scalar or one bounded platform submission opportunity.
    ///
    /// 🖼️ **The swapchain is touched by exactly one phase.** `Present` acquires the surface texture,
    /// views it, blits the finished [`PreparedCompositeTarget`] onto it, submits and presents inside
    /// ONE call, because a browser expires the canvas's current texture at the end of the task that
    /// obtained it and presents whatever it held then. Every earlier phase composites offscreen, so
    /// a host pump may yield between any two of them without ever publishing an empty frame.
    ///
    /// ⚖️ A single over-ceiling wall sample is a MEASUREMENT, not a verdict — the ratified law of
    /// [`semio_framework_job::SUSTAINED_OVERRUN_QUARANTINE_STEPS`]. The first frame of a cold surface
    /// pays the platform's pipeline warm-up inside one opportunity (measured on Apple metal-3 through
    /// a browser `OffscreenCanvas`: `ClearScene` 2 601 µs against the 2 000 µs ceiling), and failing
    /// that one sample quarantined the whole surface before it had ever presented
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END). Only a RUN of consecutive over-ceiling
    /// opportunities is terminal; any under-ceiling opportunity clears the run.
    pub fn prepared_present_step(&mut self, packet: &PreparedRenderPacket, cursor: &mut PreparedGpuPresentCursor) -> Result<bool, String> {
        if !cursor.matches(packet) || cursor.phase == PreparedGpuPresentPhase::Closing {
            return Err("prepared GPU cursor was stale, uncredited, or closing".to_string());
        }
        if cursor.phase == PreparedGpuPresentPhase::Complete {
            return Ok(true);
        }
        let command = packet.command_pages().get(cursor.command).map(|command| (command.kind().code(), command.draw_cursor()));
        measure_prepared_gpu_opportunity(cursor, command, semio_framework_job::default_now_us, |cursor| {
            let complete = self.advance_prepared_present(packet, cursor)?;
            if !cursor.matches(packet) {
                return Err("prepared GPU cursor became stale after a platform call".to_string());
            }
            Ok(complete)
        })
    }

    fn advance_prepared_present(&mut self, packet: &PreparedRenderPacket, cursor: &mut PreparedGpuPresentCursor) -> Result<bool, String> {
        match cursor.phase {
            PreparedGpuPresentPhase::EnsureTarget => {
                self.ensure_prepared_targets();
                cursor.phase = PreparedGpuPresentPhase::ClearScene;
            }
            PreparedGpuPresentPhase::ClearScene => {
                let Some(scene) = self.scene_color.as_ref() else { return Err("prepared scene target was missing".to_string()) };
                let mut encoder = self.roots.device.create_command_encoder(&gpu_device::CommandEncoderDescriptor { label: Some("prepared_scene_packet") });
                let clear = if self.surface.is_none() { gpu_device::Color::TRANSPARENT } else { gpu_device::Color { r: 0.05, g: 0.05, b: 0.06, a: 1.0 } };
                self.pipelines.clear_prepared_scene(&mut encoder, scene, self.depth_view.as_ref(), clear);
                self.roots.queue.submit(encoder.finish()).expect("same-session recorded command");
                cursor.phase = PreparedGpuPresentPhase::InitializeComposite;
            }
            PreparedGpuPresentPhase::InitializeComposite => {
                let Some(scene) = self.scene_color.as_ref() else { return Err("prepared scene target was missing".to_string()) };
                let Some(composite) = self.composite_color.as_ref() else { return Err("prepared composite target was missing".to_string()) };
                let mut encoder = self.roots.device.create_command_encoder(&gpu_device::CommandEncoderDescriptor { label: Some("prepared_composite_packet") });
                self.pipelines.blit_prepared_scene(&self.roots.device, &mut encoder, composite.view(), scene);
                self.roots.queue.submit(encoder.finish()).expect("same-session recorded command");
                self.group_open.clear();
                self.scopes.recycle();
                cursor.phase = PreparedGpuPresentPhase::Commands;
            }
            PreparedGpuPresentPhase::Commands => {
                let candidate = if cursor.clip_piece == 0 {
                    match packet.command_pages().get(cursor.command) {
                        Some(command) => match command.draw_cursor() {
                            Some(draw_cursor @ DrawMeasureCursor::LayerUi { layer, item, overlay }) => {
                                let draw = if command.packet_overlay() { packet.overlay().ok_or_else(|| "prepared command overlay owner was missing".to_string())? } else { packet.draw() };
                                let owner = draw.layers.get(layer).ok_or_else(|| "prepared UI batch layer was stale".to_string())?;
                                let instances = if overlay { &owner.overlay_ui_instances } else { &owner.ui_instances };
                                instances.get(item).ok_or_else(|| "prepared UI batch instance was stale".to_string())?;
                                match (prepared_command_clip_piece(draw, draw_cursor, 0, self.logical_width, self.logical_height)?, prepared_command_clip_piece(draw, draw_cursor, 1, self.logical_width, self.logical_height)?) {
                                    (PreparedCommandClipPiece::Scissor(scissor), PreparedCommandClipPiece::Complete) => Some(PreparedUiBatch { layer, overlay, packet_overlay: command.packet_overlay(), start: item, count: 1, scissor: [scissor.x, scissor.y, scissor.w, scissor.h] }),
                                    _ => None,
                                }
                            }
                            _ => None,
                        },
                        None => None,
                    }
                } else { None };
                if let Some(batch) = cursor.ui_batch {
                    if !candidate.is_some_and(|next| batch.accepts(next.layer, next.overlay, next.packet_overlay, next.start, next.scissor)) {
                        self.encode_prepared_ui_batch(packet, batch)?;
                        cursor.ui_batch = None;
                        return Ok(false);
                    }
                }
                let Some(command) = packet.command_pages().get(cursor.command) else {
                    cursor.phase = PreparedGpuPresentPhase::Present;
                    return Ok(false);
                };
                if cursor.clip_piece == 0 {
                    let source = u32::try_from(command.source()).map_err(|_| "prepared command source exceeded fixed GPU record".to_string())?;
                    let digest = command.digest();
                    let record = [command.kind().code(), source, digest as u32, (digest >> 32) as u32];
                    let offset = u64::try_from(cursor.command).ok().and_then(|value| value.checked_mul(16)).ok_or_else(|| "prepared command buffer offset exhausted".to_string())?;
                    self.roots.queue.write_buffer(&self.roots.commands, offset, bytemuck::cast_slice(&record));
                }
                if let Some(candidate) = candidate {
                    if let Some(batch) = cursor.ui_batch.as_mut() {
                        batch.count += 1;
                    } else {
                        cursor.ui_batch = Some(candidate);
                    }
                    cursor.command = cursor.command.checked_add(1).ok_or_else(|| "prepared command cursor exhausted".to_string())?;
                    return Ok(false);
                }
                let Some(draw_cursor) = command.draw_cursor() else {
                    cursor.command = cursor.command.checked_add(1).ok_or_else(|| "prepared command cursor exhausted".to_string())?;
                    cursor.clip_piece = 0;
                    return Ok(false);
                };
                let draw = if command.packet_overlay() { packet.overlay().ok_or_else(|| "prepared command overlay owner was missing".to_string())? } else { packet.draw() };
                match prepared_command_clip_piece(draw, draw_cursor, cursor.clip_piece, self.logical_width, self.logical_height)? {
                    PreparedCommandClipPiece::Unclipped => {
                        self.encode_prepared_draw_scalar(packet, draw_cursor, command.packet_overlay(), None, cursor.witness)?;
                        cursor.command = cursor.command.checked_add(1).ok_or_else(|| "prepared command cursor exhausted".to_string())?;
                        cursor.clip_piece = 0;
                    }
                    PreparedCommandClipPiece::Empty => {
                        cursor.clip_piece = cursor.clip_piece.checked_add(1).ok_or_else(|| "prepared clip-piece cursor exhausted".to_string())?;
                    }
                    PreparedCommandClipPiece::Scissor(_scissor) if matches!(draw_cursor, DrawMeasureCursor::Glass(_)) => {
                        cursor.phase = PreparedGpuPresentPhase::SnapshotBackdrop;
                    }
                    PreparedCommandClipPiece::Scissor(scissor) => {
                        self.encode_prepared_draw_scalar(packet, draw_cursor, command.packet_overlay(), Some(scissor), cursor.witness)?;
                        cursor.clip_piece = cursor.clip_piece.checked_add(1).ok_or_else(|| "prepared clip-piece cursor exhausted".to_string())?;
                    }
                    PreparedCommandClipPiece::Complete => {
                        cursor.command = cursor.command.checked_add(1).ok_or_else(|| "prepared command cursor exhausted".to_string())?;
                        cursor.clip_piece = 0;
                    }
                }
            }
            PreparedGpuPresentPhase::SnapshotBackdrop => {
                let glass = prepared_glass_command(packet, cursor.command)?;
                let Some(scene) = self.scene_color.as_ref() else { return Err("prepared scene target was missing".to_string()) };
                let Some(composite) = self.composite_color.as_ref() else { return Err("prepared composite target was missing".to_string()) };
                let mut encoder = self.roots.device.create_command_encoder(&gpu_device::CommandEncoderDescriptor { label: Some("prepared_glass_backdrop") });
                self.pipelines.blit_prepared_composite(&self.roots.device, &mut encoder, scene.mip_view(0), composite);
                self.roots.queue.submit(encoder.finish()).expect("same-session recorded command");
                cursor.blur_mip = 1;
                cursor.phase = if glass.blur_px > 0.0 { PreparedGpuPresentPhase::BlurScene } else { PreparedGpuPresentPhase::CompositeGlass };
            }
            PreparedGpuPresentPhase::BlurScene => {
                if cursor.blur_mip >= SCENE_MIP_LEVELS {
                    cursor.phase = PreparedGpuPresentPhase::CompositeGlass;
                    return Ok(false);
                }
                let Some(scene) = self.scene_color.as_ref() else { return Err("prepared scene target was missing".to_string()) };
                self.pipelines.encode_prepared_blur_mip(&self.roots.device, &self.roots.queue, scene, cursor.blur_mip).map_err(str::to_owned)?;
                cursor.blur_mip = cursor.blur_mip.checked_add(1).ok_or_else(|| "prepared blur cursor exhausted".to_string())?;
            }
            PreparedGpuPresentPhase::CompositeGlass => {
                let glass = prepared_glass_command(packet, cursor.command)?;
                let command = packet.command_pages().get(cursor.command).ok_or_else(|| "prepared glass command was missing".to_string())?;
                let draw = if command.packet_overlay() { packet.overlay().ok_or_else(|| "prepared glass overlay owner was missing".to_string())? } else { packet.draw() };
                let Some(draw_cursor) = command.draw_cursor() else { return Err("prepared glass command cursor was missing".to_string()) };
                let piece = prepared_command_clip_piece(draw, draw_cursor, cursor.clip_piece, self.logical_width, self.logical_height)?;
                if matches!(piece, PreparedCommandClipPiece::Empty) {
                    cursor.clip_piece = cursor.clip_piece.checked_add(1).ok_or_else(|| "prepared glass clip-piece cursor exhausted".to_string())?;
                    return Ok(false);
                }
                if matches!(piece, PreparedCommandClipPiece::Complete) {
                    cursor.command = cursor.command.checked_add(1).ok_or_else(|| "prepared command cursor exhausted".to_string())?;
                    cursor.clip_piece = 0;
                    cursor.phase = PreparedGpuPresentPhase::Commands;
                    return Ok(false);
                }
                let PreparedCommandClipPiece::Scissor(scissor) = piece else { return Err("prepared glass command did not own a clipped color scalar".to_string()) };
                let Some(scene) = self.scene_color.as_ref() else { return Err("prepared scene target was missing".to_string()) };
                let Some(composite) = self.composite_color.as_ref() else { return Err("prepared composite target was missing".to_string()) };
                let mut encoder = self.roots.device.create_command_encoder(&gpu_device::CommandEncoderDescriptor { label: Some("prepared_glass_scalar") });
                let target = GpuContext::open_group_target(&self.group_targets, self.group_open.len()).map_or_else(|| composite.view(), |group| &group.view);
                self.pipelines.encode_prepared_glass_scalar(&self.roots.device, &self.roots.queue, &mut encoder, target, scene, &mut self.frame_buffers, glass, scissor, self.logical_width, self.logical_height).map_err(str::to_owned)?;
                self.roots.queue.submit(encoder.finish()).expect("same-session recorded command");
                cursor.clip_piece = cursor.clip_piece.checked_add(1).ok_or_else(|| "prepared glass clip-piece cursor exhausted".to_string())?;
            }
            PreparedGpuPresentPhase::Present => {
                if self.accepted_previews.iter().flatten().any(|owner|preview_frame_cancelled(owner.drawn,cursor.witness,owner.handle.as_ref().is_some_and(|handle|handle.is_cancelled()))) {
                    cursor.cancelled_preview = true;
                    return Ok(false);
                }
                self.scopes.end_frame();
                let Some(composite) = self.composite_color.as_ref() else { return Err("prepared composite target was missing".to_string()) };
                let Some(surface) = self.surface.as_ref() else {
                    cursor.phase = PreparedGpuPresentPhase::Complete;
                    self.accepted_offscreen = Some((cursor.scene_revision, cursor.preview_generation));
                    return Ok(true);
                };
                cursor.frame = Some(match surface.get_current_texture() {
                    gpu_device::CurrentSurfaceTexture::Success(frame) | gpu_device::CurrentSurfaceTexture::Suboptimal(frame) => frame,
                    outcome => return Err(format!("prepared surface acquisition: {outcome:?}")),
                });
                let Some(frame) = cursor.frame.as_ref() else { return Err("prepared surface owner was missing".to_string()) };
                cursor.view = Some(frame.texture.create_view(&gpu_device::TextureViewDescriptor { format: Some(self.color_target_format), ..Default::default() }));
                let Some(view) = cursor.view.as_ref() else { return Err("prepared surface view was missing".to_string()) };
                let mut encoder = self.roots.device.create_command_encoder(&gpu_device::CommandEncoderDescriptor { label: Some("prepared_surface_present") });
                self.pipelines.blit_prepared_composite(&self.roots.device, &mut encoder, view, composite);
                self.roots.queue.submit(encoder.finish()).expect("same-session recorded command");
                cursor.view = None;
                let Some(frame) = cursor.frame.take() else { return Err("prepared surface owner was missing before present".to_string()) };
                frame.present();
                cursor.phase = PreparedGpuPresentPhase::Complete;
            }
            PreparedGpuPresentPhase::Complete => return Ok(true),
            PreparedGpuPresentPhase::Closing => return Err("prepared GPU cursor was closing".to_string()),
        }
        Ok(cursor.phase == PreparedGpuPresentPhase::Complete)
    }

}
// #endregion gpu
