//! 📝 Advances a borrowed scene JSON cursor under the original source receipt.
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_pack_json::{JsonBorrowedWriteCursor,JsonWriteSource};
use semio_framework_value::{NativeEncodeControl,ValueError,ValueRefusalKind};

/// 🪙 Keeps the completed string owned before settling the original turn.
pub fn advance_scene_json<S:JsonWriteSource>(source:&S,cursor:&mut JsonBorrowedWriteCursor,output:&mut Option<String>,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
 cx.original_source_parent()?.validate_borrowed_context(cx)?;
 if output.is_some(){return Err(ValueError::invariant("drawing scene JSON already completed").into())}
 let mut grant=cx.retained_grant();
 let metadata=std::mem::size_of::<Option<String>>();
 if cx.should_yield()||grant.maximum_copy_bytes<metadata{return Ok(())}
 grant.maximum_copy_bytes-=metadata;
 let total=cx.original_total_retained_grant();
 let Some((result,performed))=cx.with_original_source_effect(grant,|cx,effect|{
  let actions=256usize.min(effect.remaining_work_units()?.try_into().unwrap_or(usize::MAX));
  let mut live=|_|!cx.is_cancelled();
  let mut native=NativeEncodeControl::new_retained(&mut live);
  let result=cursor.step_with_demand(source,actions,&mut native,effect.grant());
  let mut progress=cursor.normal_step_progress();
  if progress.retained_capacity_bytes!=0{*effect.actual()=Some(progress.retained_capacity_bytes)}
  if !effect.performed(cursor.last_turn_work().max(1))?{return Err(ValueError::invariant("drawing scene JSON exceeded its admitted work"))}
  let result=match result{
   Ok((Some(json),_))=>{*output=Some(json);progress.copied_bytes+=metadata;Ok(())},
   Ok((None,Some(demand))) if demand.copy_bytes>total.maximum_copy_bytes.saturating_sub(metadata)||demand.capacity_bytes>total.maximum_capacity_bytes||demand.depth>total.maximum_depth=>Err(ValueError::literal(ValueRefusalKind::WorkLimit,"drawing scene JSON cannot fund its next phase")),
   Ok(_)=>Ok(()),Err(error)=>Err(error),
  };
  Ok::<_,ValueError>((result,progress))
 })?else{return Ok(())};
 let(body,progress)=result?;
 cx.consume_retained(progress)?;
 cx.consume_fuel(performed as u64);
 Ok(body?)
}
