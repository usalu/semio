//! 📥️ The download-metadata receiving of the media transfers: a retained export result is copied into its fixed download registry under paid work.

use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_media::{ArtifactDownloadOutput, ArtifactMediaExportHandle, ArtifactMediaExportPoll};
use semio_framework_value::{RetainedCloneProgress, ValueError};
use std::mem::{size_of, ManuallyDrop};
use crate::docs_components::MediaTransfers;
use semio_plugin_document_media::media_export::{MediaDownloadCompletion, MediaDownloadPreparation};
use semio_plugin_instance_stores::stores_components::InstanceStores;

impl<A: ArtifactApp> MediaTransfers<A> {
    pub async fn retain_media_export_result(&mut self,stores:&InstanceStores<A>,handle:semio_plugin_decl_media::ArtifactMediaExportHandleLoan<'_>,source:&mut Option<ArtifactMediaExportPoll>,status:&mut Option<semio_plugin_decl_media::ArtifactMediaExportPublishedStatus>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        let operation_id=handle.operation_id.0;let identity=(cx.operation(),cx.generation(),cx.original_source_parent()?.source_identity()?);
        if handle.parent_document_id.len()>semio_plugin_decl_media::ARTIFACT_OUTPUT_METADATA_BYTES{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"download handle document metadata exceeds its original limit").into())}
        self.snapshot_retirements.get(operation_id).ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download receiving lost its original source"))?.validate(cx)?;
        if self.media_download_preparation.is_none()&&status.is_some()&&source.is_none(){return if self.segmented_downloads.get(operation_id).is_some_and(|output|output.owns_media_export_loan(handle)){Ok(true)}else{Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"published download lost its exact registry recipient").into())}}
        if self.media_download_preparation.is_none(){
            let active=self.media_closures.get(operation_id).ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download receiving lost its original completed operation"))?;
            if active.handle.original_loan()!=handle{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download receiving requires its exact completed business handle").into())}
            if let Some(ArtifactMediaExportPoll::Complete(result))=source.as_ref(){if !result.chunks.same_operation(&active.output_chunks){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download receiving requires its original supplied chunks").into())}}
        }
        let grant=cx.retained_grant();if cx.should_yield()||cx.is_cancelled(){return Ok(false)}
        if self.media_download_preparation.is_none(){
            if self.media_closures.get(operation_id).is_some_and(|active| active.download_completion == MediaDownloadCompletion::Cancelled) {
                let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<MediaDownloadCompletion>(), ..Default::default() };
                if grant.maximum_depth == 0 || !receipt.fits(grant) { return Ok(false); }
                cx.consume_retained(receipt)?;
                cx.consume_fuel(1);
                self.media_closures.get_mut(operation_id).expect("exact download close owner was checked").download_completion = MediaDownloadCompletion::Idle;
                return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled, "media export cancelled before download delivery").into());
            }
            if status.is_some()||!self.segmented_downloads.can_insert(operation_id){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download receiving slot is occupied").into())}
            let Some(ArtifactMediaExportPoll::Complete(result))=source.as_ref()else{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download receiving requires its retained completion").into())};
            let bytes=size_of::<semio_plugin_document_media::media_export::MediaDownloadPreparation>();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(false)}
            let active=self.media_closures.get(operation_id).ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download metadata lost its original media port"))?;
            *self.media_download_preparation=Some(semio_plugin_document_media::media_export::MediaDownloadPreparation{operation_id,source_identity:identity,window_identity:active.commit_window_id.as_ref().map(|id|(id.as_ptr() as usize,id.len())),document_identity:(handle.parent_document_id.as_ptr()as usize,handle.parent_document_id.len()),mime_identity:(result.mime_type.as_ptr()as usize,result.mime_type.len()),schema_identity:(result.schema.as_ptr()as usize,result.schema.len()),port_identity:(active.port.as_ptr()as usize,active.port.len()),chunks_identity:result.chunks.original_identity(),coordinates:(handle.app_instance_id,handle.base_revision,handle.generation),buffers:ManuallyDrop::new(Some(std::array::from_fn(|_|Vec::new()))),buffers_close:ManuallyDrop::new(None),stage:0,handle:ManuallyDrop::new(None),handle_close:ManuallyDrop::new(None),output:ManuallyDrop::new(None),output_close:ManuallyDrop::new(None),published:false,refused:false});
            cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)
        }
        let original=self.media_download_preparation.as_mut().ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download publication lost its retained preparation"))?;if original.operation_id!=operation_id||original.source_identity!=identity||original.coordinates!=(handle.app_instance_id,handle.base_revision,handle.generation)||original.document_identity!=(handle.parent_document_id.as_ptr()as usize,handle.parent_document_id.len()){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download publication requires its unchanged original source and handle").into())}
        if let Some(ArtifactMediaExportPoll::Complete(result))=source.as_ref(){if original.chunks_identity!=result.chunks.original_identity(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download receiving lost its same actual result root").into())}}
        let active = self.media_closures.get(operation_id).ok_or_else(|| ValueError::invariant("download publication lost its original close owner"))?;
        let cancelled = active.download_completion.refuses_publication(original.published, self.segmented_downloads.get(operation_id).is_some_and(|output| output.owns_media_export_loan(handle)));
        if original.refused || cancelled {
            if original.close_step(cx, grant)?.is_some() { return Ok(false); }
            let bytes = size_of::<MediaDownloadPreparation>() + size_of::<MediaDownloadCompletion>();
            let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
            if grant.maximum_depth == 0 || !receipt.fits(grant) { return Ok(false); }
            let active = self.media_closures.get_mut(operation_id).ok_or_else(|| ValueError::invariant("refused download lost its original close owner"))?;
            cx.consume_retained(receipt)?;
            cx.consume_fuel(1);
            active.download_completion = MediaDownloadCompletion::Idle;
            self.media_download_preparation.take();
            let reason = if cancelled { "media export cancelled before download delivery" } else { "document or window configuration changed before download publication" };
            return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled, reason).into());
        }
        if original.published {
            if source.is_some() || status.is_none() { return Err(ValueError::invariant("published download has inconsistent original receiving slots").into()); }
            let bytes = size_of::<MediaDownloadPreparation>() + size_of::<MediaDownloadCompletion>();
            let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
            if grant.maximum_depth == 0 || !receipt.fits(grant) { return Ok(false); }
            cx.consume_retained(receipt)?;
            cx.consume_fuel(1);
            self.media_closures.get_mut(operation_id).expect("exact download close owner was checked").download_completion = MediaDownloadCompletion::Idle;
            self.media_download_preparation.take();
            return Ok(true);
        }
        if original.stage<5{
            let Some(ArtifactMediaExportPoll::Complete(result))=source.as_ref()else{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"partial download metadata lost its retained result").into())};if original.mime_identity!=(result.mime_type.as_ptr()as usize,result.mime_type.len()){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"partial download requires its unchanged original MIME source").into())}
            let active=self.media_closures.get(operation_id).ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download metadata lost its original media port"))?;
            if original.schema_identity!=(result.schema.as_ptr()as usize,result.schema.len())||original.port_identity!=(active.port.as_ptr()as usize,active.port.len())||original.window_identity!=active.commit_window_id.as_ref().map(|id|(id.as_ptr() as usize,id.len())){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"partial download requires its unchanged original descriptor metadata").into())}
            let input=match original.stage{0=>handle.parent_document_id.as_bytes(),1=>result.mime_type.as_bytes(),2=>result.schema.as_bytes(),3=>active.port.as_bytes(),_=>active.commit_window_id.as_deref().unwrap_or("").as_bytes()};let output=&mut original.buffers.as_mut().ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download metadata lost its copy buffers"))?[original.stage];
            if grant.maximum_items==0||grant.maximum_depth==0{return Ok(false)}
            if output.capacity()==0&&!input.is_empty(){if grant.maximum_capacity_bytes<input.len(){return Ok(false)}output.try_reserve_exact(input.len()).map_err(|_|ValueError::literal(semio_framework_value::ValueRefusalKind::AllocationFailed,"download metadata allocation refused"))?;cx.consume_retained(RetainedCloneProgress{copied_items:1,retained_capacity_bytes:output.capacity(),..Default::default()})?;cx.consume_fuel(1);return Ok(false)}
            if output.len()<input.len(){let count=(input.len()-output.len()).min(grant.maximum_copy_bytes);if count==0{return Ok(false)}let start=output.len();output.extend_from_slice(&input[start..start+count]);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:count,..Default::default()})?;cx.consume_fuel(1);return Ok(false)}
            if grant.maximum_copy_bytes<size_of::<usize>(){return Ok(false)}original.stage+=1;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<usize>(),..Default::default()})?;cx.consume_fuel(1);return Ok(false)
        }
        if original.handle.is_none()&&status.is_none(){
            let Some(ArtifactMediaExportPoll::Complete(result))=source.as_ref()else{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download metadata donation lost its original result").into())};let total_bytes=result.chunks.bytes()as u64;let bytes=size_of::<ArtifactMediaExportHandle>()+size_of::<semio_plugin_decl_media::ArtifactMediaExportPublishedStatus>();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(false)}
            let buffers=original.buffers.as_mut().ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download metadata lost its copy buffers"))?;let document=String::from_utf8(std::mem::take(&mut buffers[0])).map_err(|_|ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"copied original document lost its UTF-8 encoding"))?;let mime_type=String::from_utf8(std::mem::take(&mut buffers[1])).map_err(|_|ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"copied original MIME lost its UTF-8 encoding"))?;let schema=String::from_utf8(std::mem::take(&mut buffers[2])).map_err(|_|ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"copied original schema lost its UTF-8 encoding"))?;let port=String::from_utf8(std::mem::take(&mut buffers[3])).map_err(|_|ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"copied original port lost its UTF-8 encoding"))?;*original.handle=Some(ArtifactMediaExportHandle{app_instance_id:handle.app_instance_id,parent_document_id:document,operation_id:handle.operation_id,base_revision:handle.base_revision,generation:handle.generation});*status=Some(semio_plugin_decl_media::ArtifactMediaExportPublishedStatus{mime_type,total_bytes,port,schema,media_type:result.media_type.clone()});cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)
        }
        if original.output.is_none(){let _=ArtifactDownloadOutput::receive_media_export_original(&mut original.handle,source,&mut original.output,cx)?;return Ok(false)}
        let bytes=size_of::<ArtifactDownloadOutput>()+size_of::<bool>();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(false)}if !self.segmented_downloads.can_insert(operation_id){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download registry receiving slot changed before publication").into())}
        let active = self.media_closures.get(operation_id).ok_or_else(|| ValueError::invariant("download publication lost its original close owner"))?;
        if !crate::docs_render::media_export_commit_is_live(stores, active) {
            let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<bool>(), ..Default::default() };
            cx.consume_retained(receipt)?;
            cx.consume_fuel(1);
            original.refused = true;
            return Ok(false);
        }
        if original.window_identity!=active.commit_window_id.as_ref().map(|id|(id.as_ptr() as usize,id.len())) { return Err(ValueError::invariant("download publication lost its original window identity").into()); }
        let window_id = if active.commit_window_id.is_some() {
            let buffer = &mut original.buffers.as_mut().ok_or_else(||ValueError::invariant("download publication lost its original window buffer"))?[4];
            Some(String::from_utf8(std::mem::take(buffer)).map_err(|_|ValueError::invariant("copied original window ID lost its UTF-8 encoding"))?)
        } else { None };
        original.output.as_mut().ok_or_else(||ValueError::invariant("download publication lost its original output"))?.media_export_lineage = Some(semio_plugin_decl_media::ArtifactMediaExportLineage { witness: active.commit, window_id });
        self.segmented_downloads.insert_admitted(operation_id,original.output.take().ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"download publication lost its donated output"))?);original.published=true;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);Ok(false)
    }
}
