from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'
parent=out/'wgpu-mounted-canvas-managed-loan-candidate-dec13.zip'
job=out/'wgpu-canvas-job-receipt-dec13r3.zip'
assert sha256(parent.read_bytes()).hexdigest()=='8f2ca02bc89f823d3cd784f903bbc0794c11ebdb7fd27c79cd3a5c731a45c7d6'
assert sha256(job.read_bytes()).hexdigest()=='a64b2d8b6c147b708b2d7fb3593d8539bae530f5172235c33cd04057a60c2815'
with ZipFile(parent) as z:
    manifest=json.loads(z.read('stage.json'))
    endings=('📄️retained-document-consumer/🦀️.rs','🧾️frame-build/🦀️.rs','🧮️frame-transaction/🦀️.rs')
    names=[next(n for n in z.namelist() if n.endswith(e)) for e in endings]
    old={n.removeprefix('tree/'):z.read(n).decode() for n in names}
consumer_path,frame_path,transaction_path=[n.removeprefix('tree/') for n in names]
consumer,frame,transaction=(old[p] for p in (consumer_path,frame_path,transaction_path))
def change(source,a,b,count=1):
    assert source.count(a)==count,(a,source.count(a))
    return source.replace(a,b,count)
consumer=change(consumer,'    native_frame_receipt_attempted: bool,','    native_frame_receipt_action: Option<semio_framework_job::OriginalRetainedReceipt>,')
consumer=change(consumer,'self.native_frame_receipt.is_some() || self.native_frame_receipt_attempted || self.native_frame_paint.is_some()', 'self.native_frame_receipt.is_some() || self.native_frame_receipt_action.is_some() || self.native_frame_paint.is_some()')
consumer=change(consumer,'''        if self.native_frame_receipt.is_some() || self.native_frame_receipt_attempted { return Ok(InteractiveJobCloseStep::Blocked); }''','''        match self.advance_canvas_frame_receipt(cx,true) {
            (CanvasFrameReceiptDrive::Idle,_) => {},
            (CanvasFrameReceiptDrive::Pending|CanvasFrameReceiptDrive::Ready,progress) => return Ok(InteractiveJobCloseStep::Pending{progress}),
            (CanvasFrameReceiptDrive::Blocked,_) => return Ok(InteractiveJobCloseStep::Blocked),
        }''')
consumer=change(consumer,'let (decoder, scope, receipt, inner, _, _) = self.native_decoder.turn_parts_mut()', 'let (decoder, scope, receipt, inner, _, _, _) = self.native_decoder.turn_parts_mut()')
consumer=change(consumer,'if cursor.native_frame_receipt.is_some() || cursor.native_frame_receipt_attempted || cursor.native_decoder.has_refusals()', 'if cursor.native_frame_receipt.is_some() || cursor.native_decoder.has_refusals()')
needle='''                    let bytes = std::mem::size_of::<Option<semio_framework_job::RetainedCloneProgress>>() + std::mem::size_of::<bool>();'''
insert='''                    if cursor.native_frame_receipt_action.is_none() {
                        match step.reserve_original_retained_receipt(&mut cursor.native_frame_receipt_action,grant) {
                            Ok(true)=>{},
                            Ok(false)=>return false,
                            Err(error)=>{*cursor.native_decoder.frame_receipt_slot_mut()=Some(error);cursor.phase=UiDocumentFramePhase::Fault;return false;}
                        }
                    }
                    let grant=step.retained_grant();
'''
consumer=change(consumer,needle,insert+needle)
needle='''                    match step.charge_retained_item(bytes, 0, 0) {
                        Ok(true) => {},
                        Ok(false) => return false,
                        Err(error) => { *cursor.native_decoder.frame_receipt_slot_mut() = Some(error); cursor.phase = UiDocumentFramePhase::Fault; return false; }
                    }
                }
                let grant = step.retained_grant();'''
replace='''                    match step.charge_retained_item(bytes, 0, 0) {
                        Ok(true) => {},
                        Ok(false) => return false,
                        Err(error) => { *cursor.native_decoder.frame_receipt_slot_mut() = Some(error); cursor.phase = UiDocumentFramePhase::Fault; return false; }
                    }
                    if !managed_canvas_paint_loan_enabled() {
                        let paint_bytes=std::mem::size_of::<Option<semio_ui_wgpu_engine_surface::UiFrameStep>>();
                        let receipt_bytes=std::mem::size_of::<Option<semio_framework_job::RetainedCloneProgress>>();
                        let current=step.retained_grant();
                        let cost=paint_bytes.saturating_mul(2).saturating_add(receipt_bytes);
                        if current.maximum_items.checked_sub(3).is_none_or(|left|left<demand.maximum_items) || current.maximum_copy_bytes.checked_sub(cost).is_none_or(|left|left<demand.maximum_copy_bytes) {return false;}
                        for bytes in [paint_bytes,paint_bytes,receipt_bytes] {
                            match step.charge_retained_item(bytes,0,0){
                                Ok(true)=>{},Ok(false)=>return false,
                                Err(error)=>{*cursor.native_decoder.frame_receipt_slot_mut()=Some(error);cursor.phase=UiDocumentFramePhase::Fault;return false;}
                            }
                        }
                    }
                }
                let grant = step.retained_grant();'''
consumer=change(consumer,needle,replace)
needle='''                let grant = step.retained_grant();
                let candidate_document_generation = engine.candidate_tree_revision(window_id);'''
replace='''                let grant = step.retained_grant();
                #[cfg(not(target_arch="wasm32"))]
                let grant = if metered_frame { canvas_frame_quote_cap(grant,cursor.native_frame_receipt_action.as_ref().expect("funded frame receipt").quote()) } else { grant };
                if demand.maximum_items > grant.maximum_items || demand.maximum_copy_bytes > grant.maximum_copy_bytes || demand.maximum_capacity_bytes > grant.maximum_capacity_bytes || demand.maximum_release_bytes > grant.maximum_release_bytes || demand.maximum_depth > grant.maximum_depth { return false; }
                let candidate_document_generation = engine.candidate_tree_revision(window_id);'''
consumer=change(consumer,needle,replace)
consumer=change(consumer,'                    let frame_receipt=&mut cursor.native_frame_receipt;','''                    let receipt_quote=cursor.native_frame_receipt_action.as_ref().expect("funded frame receipt").quote();
                    let frame_action=&mut cursor.native_frame_receipt_action;
                    let frame_receipt=&mut cursor.native_frame_receipt;''')
consumer=change(consumer,'let Some((decoder,scope,receipt_refusal,inner_failure,partition_failure,producer_failure))=cursor.native_decoder.turn_parts_mut()', 'let Some((decoder,scope,receipt_refusal,inner_failure,partition_failure,producer_failure,record_refusal))=cursor.native_decoder.turn_parts_mut()')
consumer=change(consumer,'let (paint,receipt)=engine.frame_into_step(window_id,viewport,owner,ctx.atlas,ctx.icons,Some(&mut scene_host),ctx.draw,frame_grant);','''let frame_grant=canvas_frame_quote_cap(frame_grant,receipt_quote);
                            let (paint,receipt)=engine.frame_into_step(window_id,viewport,owner,ctx.atlas,ctx.icons,Some(&mut scene_host),ctx.draw,frame_grant);''')
consumer=change(consumer,'''                            *frame_paint=Some(paint);
                            drop(scene_host);''','''                            *frame_paint=Some(paint);
                            if let Err(error)=frame_action.as_mut().expect("funded frame receipt").record(receipt){*record_refusal=Some(error);}
                            drop(scene_host);''')
start=consumer.index('                    let Some(receipt)=cursor.native_frame_receipt else {',consumer.index('let paint = if metered_frame'))
end=consumer.index('                } else {\n                let mut scene_host',start)
consumer=consumer[:start]+'''                    if cursor.native_decoder.has_refusals(){cursor.phase=UiDocumentFramePhase::Fault;}
                    return false;
'''+consumer[end:]
legacy='''                #[cfg(not(target_arch="wasm32"))]
                if metered_frame { cursor.native_frame_receipt = Some(receipt); }
                drop(scene_host);
                #[cfg(not(target_arch="wasm32"))]
                if metered_frame { cursor.native_frame_receipt_attempted = true; }
                let settled = step.consume_retained(receipt);
                #[cfg(not(target_arch="wasm32"))]
                if metered_frame {
                    cursor.native_frame_receipt = None;
                    cursor.native_frame_receipt_attempted = false;
                    if let Err(error) = settled { *cursor.native_decoder.frame_receipt_slot_mut() = Some(error); cursor.phase = UiDocumentFramePhase::Fault; return false; }
                } else if settled.is_err() { cursor.phase = UiDocumentFramePhase::Fault; return false; }
                #[cfg(target_arch="wasm32")]
                if settled.is_err() { cursor.phase = UiDocumentFramePhase::Fault; return false; }'''
revised='''                #[cfg(not(target_arch="wasm32"))]
                if metered_frame { cursor.native_frame_receipt=Some(receipt); cursor.native_frame_paint=Some(paint); }
                drop(scene_host);
                #[cfg(not(target_arch="wasm32"))]
                if metered_frame {
                    if let Err(error)=cursor.native_frame_receipt_action.as_mut().expect("funded frame receipt").record(receipt){*cursor.native_decoder.frame_receipt_slot_mut()=Some(error);cursor.phase=UiDocumentFramePhase::Fault;}
                    return false;
                }
                if step.consume_retained(receipt).is_err(){cursor.phase=UiDocumentFramePhase::Fault;return false;}'''
consumer=change(consumer,legacy,revised,2)
tuple_old='&mut Option<semio_framework_job::OriginalTurnFailure>,&mut Option<semio_framework_job::OriginalTurnFailure>,&mut Option<semio_framework_job::OriginalTurnFailure>)>{\n        if self.scope_refusal'
tuple_new='&mut Option<semio_framework_job::OriginalTurnFailure>,&mut Option<semio_framework_job::OriginalTurnFailure>,&mut Option<semio_framework_job::OriginalTurnFailure>,&mut Option<semio_framework_value::ValueError>)>{\n        if self.scope_refusal'
consumer=change(consumer,tuple_old,tuple_new)
consumer=change(consumer,'&mut *self.original_failure,&mut *self.partition_failure,&mut *self.producer_failure))','&mut *self.original_failure,&mut *self.partition_failure,&mut *self.producer_failure,&mut *self.frame_receipt_refusal))')
consumer=change(consumer,'    if step.should_yield(){return false;}','''    if step.should_yield(){return false;}
    #[cfg(not(target_arch="wasm32"))]
    match cursor.advance_canvas_frame_receipt(step,false).0 { CanvasFrameReceiptDrive::Idle=>{}, _=>return false }''')
start=consumer.index('                let document_generation = engine.tree_revision(window_id).unwrap_or(generation);',consumer.index('let progress_before = engine.paint_frame_progress'))
end=consumer.index('                match paint {',start)
consumer=consumer[:start]+'''                #[cfg(not(target_arch="wasm32"))]
                let resumed_paint=cursor.native_frame_paint.take();
                #[cfg(target_arch="wasm32")]
                let resumed_paint:Option<semio_ui_wgpu_engine_surface::UiFrameStep>=None;
                let resumed=resumed_paint.is_some();
                let paint=if let Some(paint)=resumed_paint {paint} else {
'''+consumer[start:end]+'''                    paint
                };
'''+consumer[end:]
consumer=change(consumer,'if engine.paint_frame_progress(window_id) != progress_before {','if resumed || engine.paint_frame_progress(window_id) != progress_before {')
consumer+='\n'+(ticket/'canvas-frame-replay-receipt-dec13.rs').read_text()
needle='''        if cx.should_yield(){return Ok(InteractiveJobCloseStep::Pending{progress:Default::default()})}
        let grant=cx.retained_grant();
        if !self.chrome.child.document_owners_empty()'''
replacement='''        #[cfg(not(target_arch="wasm32"))]
        if cx.retirement_should_yield(){return Ok(InteractiveJobCloseStep::Pending{progress:Default::default()})}
        #[cfg(not(target_arch="wasm32"))]
        match self.chrome.child.document.advance_canvas_frame_receipt(cx,true) {
            (semio_renderer_wgpu_ui_engine::retained_document_consumer::CanvasFrameReceiptDrive::Idle,_)=>{},
            (semio_renderer_wgpu_ui_engine::retained_document_consumer::CanvasFrameReceiptDrive::Pending|semio_renderer_wgpu_ui_engine::retained_document_consumer::CanvasFrameReceiptDrive::Ready,progress)=>return Ok(InteractiveJobCloseStep::Pending{progress}),
            (semio_renderer_wgpu_ui_engine::retained_document_consumer::CanvasFrameReceiptDrive::Blocked,_)=>return Ok(InteractiveJobCloseStep::Blocked),
        }
        if cx.should_yield(){return Ok(InteractiveJobCloseStep::Pending{progress:Default::default()})}
        let grant=cx.retained_grant();
        if !self.chrome.child.document_owners_empty()'''
frame=change(frame,needle,replacement)
needle='''        if let Some(outcome) = self.retained_outcome() {'''
replacement='''        #[cfg(not(target_arch="wasm32"))]
        if !context.is_cancelled() && !context.deadline_exceeded() {
            if let Some(build)=self.build_cursor.as_mut(){
                match build.chrome.child.document.advance_canvas_frame_receipt(context,false).0 {
                    semio_renderer_wgpu_ui_engine::retained_document_consumer::CanvasFrameReceiptDrive::Idle=>{},
                    _=>return AppFrameTransactionStep::Pending,
                }
            }
        }
        if let Some(outcome) = self.retained_outcome() {'''
transaction=change(transaction,needle,replacement)
new={consumer_path:consumer,frame_path:frame,transaction_path:transaction}
stage={'version':1,'id':'wgpu-canvas-frame-replay-receipt-dec13','lane':'agent','parent':{'name':parent.name,'sha256':sha256(parent.read_bytes()).hexdigest()},'bases':{p:manifest['bases'][p] for p in new},'dependencies':{p:sha256(old[p].encode()).hexdigest() for p in new},'requires':['wgpu-canvas-job-receipt-dec13r3.zip SHA a64b2d8b6c147b708b2d7fb3593d8539bae530f5172235c33cd04057a60c2815','managed paint gate remains false until candidate source witness and shared-stock proof']}
dest=out/(stage['id']+'.zip')
with ZipFile(dest,'w') as z:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),**{'tree/'+p:s.encode() for p,s in new.items()}}.items()):z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print('stage',sha256(dest.read_bytes()).hexdigest())
