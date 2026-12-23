#!/usr/bin/env python3
# 🤝️ Phase 6 offers the receiver the work the turn actually has, waits when the next action does not fit and fails only above a whole turn. Usage: python3 <this file> <tree root>
import sys,pathlib
p=pathlib.Path(sys.argv[1])/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/metadata.rs"
v=p.read_text()
a=v.index("   6=>{let receiver=")
b=v.index("    match stepped.ok_or_else(||bad(\"original metadata receiving step vanished\"))?{RetainedWorkPoll::Pending{work}=>",a)
v=v[:a]+'''   6=>{let receiver=self.receiver.as_mut().ok_or_else(||bad("manifest metadata receiver is absent"))?;
    let pinned=self.units;let next=match pinned{Some(units)=>units,None=>receiver.selected_advance_work_demand(body).unwrap_or(1)};
    let requested=pinned.unwrap_or_else(||cx.fuel_remaining());let d=receiver.demands(body,requested.max(next))?;let items=receiver.minimum_advance_items(body,requested.max(next))?;whole_turn(cx,d,items,next)?;
    let available=cx.retained_grant();if cx.should_yield()||next>requested||items>available.maximum_items||!retained_clone_grant_admits(available,d){return Ok(false)}
    let share=RetainedCloneGrant{maximum_items:(available.maximum_items/2).max(items),maximum_copy_bytes:(available.maximum_copy_bytes/2).max(d.copy_bytes),maximum_capacity_bytes:(available.maximum_capacity_bytes/2).max(d.capacity_bytes),maximum_release_bytes:(available.maximum_release_bytes/2).max(d.release_bytes),maximum_depth:available.maximum_depth};
    let mut scope:Option<OriginalNativeReceivingOutcome>=None;let mut stepped=None;let mut units=requested;let mut work_refusal=None;
    if !cx.with_native_receiving_adaptive_work(&mut scope,(share,requested),&mut work_refusal,|control,grant,offered|{if pinned.is_some_and(|pinned|offered<pinned){return Ok(())}units=pinned.unwrap_or(offered);stepped=Some(match control.source_witness(){Ok(witness)=>receiver.advance(control,witness,body,units,grant),Err(error)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})});Ok(())})?{return Ok(false)}
    if let Some((required,true))=work_refusal{return Err(ValueError::new(ValueRefusalKind::WorkLimit,format!("original metadata receiving needs {required} work units, more than its Source can ever offer")).into())}
    let scope=scope.ok_or_else(||bad("original metadata receiving scope vanished"))?;if scope.source_refusal.is_some()||scope.call.is_err(){if work_refusal.is_some(){return Ok(false)}return Err(OriginalTurnPrimary::NativeSource(scope).into())}
    if stepped.is_none(){return Ok(false)}
    self.units=receiver.advance_pending().then_some(units);
'''+v[b:]
p.write_text(v)
