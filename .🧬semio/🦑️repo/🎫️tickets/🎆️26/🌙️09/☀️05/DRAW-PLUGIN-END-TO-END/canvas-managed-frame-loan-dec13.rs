                #[cfg(not(target_arch="wasm32"))]
                let paint = if metered_frame && managed_canvas_paint_loan_enabled() {
                    if !cursor.native_decoder.is_admitted() {
                        match cursor.native_decoder.admit_on_step(step) {
                            Ok(true) => {},
                            Ok(false) => return false,
                            Err(error) => { *cursor.native_decoder.failure_slot_mut()=Some(error); cursor.phase=UiDocumentFramePhase::Fault; return false; }
                        }
                    }
                    if cursor.native_frame_paint.is_some() { cursor.phase=UiDocumentFramePhase::Fault; return false; }
                    let paint_bytes=std::mem::size_of::<Option<semio_ui_wgpu_engine_surface::UiFrameStep>>();
                    let receipt_bytes=std::mem::size_of::<Option<semio_framework_job::RetainedCloneProgress>>();
                    let metadata=std::mem::size_of::<Option<()>>() + std::mem::size_of::<Option<semio_framework_job::OriginalTurnFailure>>() + std::mem::size_of::<bool>();
                    let available=step.retained_grant();
                    let total_copy=paint_bytes.saturating_mul(2).saturating_add(receipt_bytes).saturating_add(metadata);
                    let Some(copy)=available.maximum_copy_bytes.checked_sub(total_copy) else{return false};
                    let Some(items)=available.maximum_items.checked_sub(4) else{return false};
                    let after=semio_framework_job::RetainedCloneGrant{maximum_copy_bytes:copy,maximum_items:items,..available};
                    if partition_canvas_frame_grant(after,demand,cursor.native_favor_frame).is_none(){return false}
                    for bytes in [paint_bytes,paint_bytes,receipt_bytes] {
                        match step.charge_retained_item(bytes,0,0) {
                            Ok(true) => {},
                            Ok(false) => return false,
                            Err(error) => { *cursor.native_decoder.frame_receipt_slot_mut()=Some(error); cursor.phase=UiDocumentFramePhase::Fault; return false; }
                        }
                    }
                    let favor=cursor.native_favor_frame;
                    let frame_receipt=&mut cursor.native_frame_receipt;
                    let frame_paint=&mut cursor.native_frame_paint;
                    let Some((decoder,scope,receipt_refusal,inner_failure,partition_failure,producer_failure))=cursor.native_decoder.turn_parts_mut() else { cursor.phase=UiDocumentFramePhase::Fault; return false; };
                    let mut completed=None::<()>;
                    let outcome=run_partitioned_canvas_frame_into(step,demand,favor,&mut completed,partition_failure,|producer_step,frame_grant,output|{
                        let requested=producer_step.retained_grant();
                        let loan=producer_step.lend_same_source_decoder_turn(decoder,requested,scope,receipt_refusal,|original_step|{
HOST_CONSTRUCTION
                            let (paint,receipt)=engine.frame_into_step(window_id,viewport,owner,ctx.atlas,ctx.icons,Some(&mut scene_host),ctx.draw,frame_grant);
                            *frame_receipt=Some(receipt);
                            *frame_paint=Some(paint);
                            drop(scene_host);
                            Ok(())
                        });
                        match loan {
                            Ok((Ok(()),_,_))=>{},
                            Ok((Err(error),_,_))|Err(error)=>*inner_failure=Some(error),
                        }
                        *output=Some(());
                        Ok(())
                    });
                    match outcome {
                        Ok(CanvasPartitionedFrameTurn::Pending)=>return false,
                        Ok(_) => cursor.native_favor_frame=!favor,
                        Err(error)=>*partition_failure=Some(error),
                    }
                    let Some(receipt)=cursor.native_frame_receipt else {
                        if cursor.native_decoder.has_refusals(){cursor.phase=UiDocumentFramePhase::Fault;}
                        return false;
                    };
                    cursor.native_frame_receipt_attempted=true;
                    let settled=step.consume_retained(receipt);
                    cursor.native_frame_receipt=None;
                    cursor.native_frame_receipt_attempted=false;
                    if let Err(error)=settled { *cursor.native_decoder.frame_receipt_slot_mut()=Some(error); cursor.native_frame_paint=None; cursor.phase=UiDocumentFramePhase::Fault; return false; }
                    let Some(paint)=cursor.native_frame_paint.take() else { cursor.phase=UiDocumentFramePhase::Fault; return false; };
                    if cursor.native_decoder.has_refusals(){cursor.phase=UiDocumentFramePhase::Fault;return false;}
                    paint
                } else {
LEGACY_PAINT
                };
                #[cfg(target_arch="wasm32")]
                let paint = {
LEGACY_PAINT_WASM
                };
