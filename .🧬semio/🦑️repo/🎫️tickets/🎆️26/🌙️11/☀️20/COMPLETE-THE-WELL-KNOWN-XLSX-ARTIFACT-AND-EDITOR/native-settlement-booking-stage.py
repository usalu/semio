from pathlib import Path
import hashlib
import json

root = Path(__file__).parent
overlay = Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b")
out = root / "🗑️generated" / "native-settlement"
entries = []

def update(source, target, edits):
    prior = source.read_bytes()
    text = prior.decode()
    for before, after in edits:
        assert text.count(before) == 1, (target, before, text.count(before))
        text = text.replace(before, after)
    result = text.encode()
    (out / target).write_bytes(result)
    entries.append({"file": target, "preimage": hashlib.sha256(prior).hexdigest(),
                    "candidate": hashlib.sha256(result).hexdigest()})

modules = overlay / "🧰️framework/🔨️modules"
owned = out / "owned-context.rs"
update(owned, "owned-context-booked.rs", [
    ("  let mut exit=ReceivingExit{quote,floor,exact,..Default::default()};", """  self.original_receiving_outcome_recorded(out,quote,floor,operation,exact,interruption,work_refusal,None)
 }
 fn original_receiving_outcome_recorded<T>(&mut self,out:&mut Option<Outcome<T>>,quote:Option<(G,u64)>,floor:G,operation:Operation<'_,T>,exact:bool,interruption:Option<&super::NativeReadinessWitness>,work_refusal:Option<&mut Option<u64>>,copies:Option<&std::cell::Cell<P>>)->Result<bool,Failure>{
  let mut exit=ReceivingExit{quote,floor,exact,..Default::default()};"""),
    ("operation,exact,interruption,work_refusal,&mut exit)", "operation,exact,interruption,work_refusal,copies,&mut exit)"),
    ("work_refusal:Option<&mut Option<u64>>,exit:&mut ReceivingExit)", "work_refusal:Option<&mut Option<u64>>,copies:Option<&std::cell::Cell<P>>,exit:&mut ReceivingExit)"),
    ("source,&mut refused_work,operation)", "source,&mut refused_work,operation,copies)"),
    ("   if retained_clone_grant_admits(offered, RetirementDemand {", "   if offered.maximum_items >= outer.maximum_items && retained_clone_grant_admits(offered, RetirementDemand {"),
    ("  let mut reported = P::default();", "  let reported = std::cell::Cell::new(P::default());"),
    ("   reported = turn.result.as_ref().map_or_else(|error| error.retained_progress(), |step| step.progress());", "   reported.set(turn.result.as_ref().map_or_else(|error| error.retained_progress(), |step| step.progress()));"),
    ("native settlement work differs from the original receipt\").with_retained_progress(reported)", "native settlement work differs from the original receipt\").with_retained_progress(reported.get())"),
    ("   self.original_receiving_outcome_exact(\n    output, Some((outer, fuel)), Self::quote_floor(outer),", "   self.original_receiving_outcome_recorded(\n    output, Some((outer, fuel)), Self::quote_floor(outer),"),
    ("    }), true, None, None,\n   )", "    }), true, None, None, Some(&reported),\n   )"),
    ("""   self.with_native_receiving_exact(output, (outer, fuel), |native, offered| {
    validate(offered)?;
    match native.with_effect_reported(body, work, |_, effect| receive(effect))? {
     Some((result, observed)) => { native_work = Some(observed); result }
     None => Ok(()),
    }
   })""", """   self.receiving.open(self.retained_grant())?;
   self.original_receiving_outcome_recorded(
    output, Some((outer, fuel)), Self::quote_floor(outer),
    Operation::Receive(&mut |native, offered| {
     validate(offered)?;
     match native.with_effect_reported(body, work, |_, effect| receive(effect))? {
      Some((result, observed)) => { native_work = Some(observed); result }
      None => Ok(()),
     }
    }), true, None, None, Some(&reported),
   )"""),
    ("""  let post = self.receiving_issued_grant().map_or(Ok(()), |issued| {
   let already = self.receiving_child_progress();
   let delta = semio_framework_job_receiving::retained_delta(reported, already);
   self.consume_receiving_retained(issued, already.checked_add(delta)?)
  });
  let opened = call?;
  post?;""", """  let opened = call?;
  if let Some(issued) = self.receiving_issued_grant() {
   self.consume_receiving_retained(issued, self.receiving_child_progress())?;
  }"""),
    ("native settlement reply handoff was not accounted\").with_retained_progress(reported)", "native settlement reply handoff was not accounted\").with_retained_progress(reported.get())"),
])
typed_receiver = root / "🗑️generated" / "typed-native-receiving" / "receiver.rs"
update(typed_receiver, "receiving-state.rs", [
    ("operation:crate::OriginalReceivingOperation<'_,T>)->Result<(),ValueError>{", "operation:crate::OriginalReceivingOperation<'_,T>,copies:Option<&std::cell::Cell<RetainedCloneProgress>>)->Result<(),ValueError>{"),
    ("source,work_refusal,operation);*out=Some(crate::OriginalNativeReceivingOutcome{call,source_refusal:None});let body=crate::retained_delta(*spent,before);", """source,work_refusal,operation);*out=Some(crate::OriginalNativeReceivingOutcome{call,source_refusal:None});
  if let Some(copies)=copies.map(std::cell::Cell::get).filter(|copies|*copies!=RetainedCloneProgress::default()){
   let next=spent.checked_add(copies).and_then(|next|child.checked_add(copies).map(|child|(next,child)));
   match next{
    Ok((next,combined))=>{
     *spent=next;
     *child=combined;
     if !crate::retained_delta(*spent,before).fits(grant){
      out.as_mut().unwrap().source_refusal=Some(ValueError::literal(ValueRefusalKind::OwnershipLimit,"native settlement exceeded its original scope grant").with_retained_progress(copies));
     }
    }
    Err(error)=>out.as_mut().unwrap().source_refusal=Some(error.with_retained_progress(copies)),
   }
  }
  let body=crate::retained_delta(*spent,before);"""),
])
(out / "booking.json").write_text(json.dumps(entries, indent=2) + "\n")
print(entries)
