#!/usr/bin/env python3
"""🚦️ The deadline decides only whether a return birth may start in this turn. law = deadline sweep fixtures and laws, fix = product. Usage: python3 <this file> <tree root> law|fix"""
import json,pathlib,sys
root=pathlib.Path(sys.argv[1]);mode=sys.argv[2]
J='🧰️framework/🔨️modules/🧵️job';N=J+'/🛬️receiving/🎟️native-turn/🦀️.rs';B=J+'/🛬️receiving/🎟️native-turn/🌱️birth/🦀️.rs';L=J+'/🏭️construction/🧪️tests/🦀️.rs';X=J+'/🏭️construction/🧪️tests/🧫️fixtures/🔣️.json'
def sub(path,old,new,done):
    f=root/path;s=f.read_text()
    if done(s):return
    if s.count(old)!=1:sys.exit(f"{path}: {s.count(old)} matches of {old[:90]!r}")
    f.write_text(s.replace(old,new))
if mode=='law':
    sub(X,'"deadlineResume": {','"deadlineNarrow": { "narrowTurns": 6, "grants": [ { "items": 0, "copyBytes": 0, "capacityBytes": 0 }, { "items": 1, "copyBytes": 64, "capacityBytes": 0 }, { "items": 64, "copyBytes": 65536, "capacityBytes": 0 } ] },\n  "deadlineResume": {',lambda s:'deadlineNarrow' in s)
    f=root/L;s=f.read_text()
    if 'fn settled_construction_keeps_its_born_candidate_after_the_deadline' in s:
        a=s.index('fn settled_construction_keeps_its_born_candidate_after_the_deadline');a=s.rfind('/// ',0,a);b=s.index('/// 🧵️ A deadline-interrupted construction frame',a);s=s[:a]+s[b:]
    if 'deadline_cuts_under_narrow_grants' not in s:
        a=s.index('/// 🧵️ A deadline-interrupted construction frame')
        s=s[:a]+'''/// 🪫️ LAW: every deadline cut followed by turns too small to construct only waits, and the full turn after them settles the one candidate.
#[test]
fn deadline_cuts_under_narrow_grants_only_wait(){
 let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../🏭️construction/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let law=&fixture["deadlineResume"];let narrow=&fixture["deadlineNarrow"];let demand=OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:1,release_bytes:0,depth:1};
 let number=|value:&serde_json::Value|value.as_u64().unwrap() as usize;
 for(level,row)in narrow["grants"].as_array().unwrap().iter().enumerate(){
  let small=RetainedCloneGrant{maximum_items:number(&row["items"]),maximum_copy_bytes:number(&row["copyBytes"]),maximum_capacity_bytes:number(&row["capacityBytes"]),..stock()};
  for reads in law["firstRead"].as_u64().unwrap()..=law["lastRead"].as_u64().unwrap(){
   CLOCK_READS_LEFT.with(|left|left.set(usize::MAX));let(mut caller,mut decoder,mut admission)=prepared(40000+level as u64*1000+reads);let mut output=None::<Box<u8>>;let calls=std::cell::Cell::new(0);let mut settled=false;
   for turn in 0..64{
    if settled{break}
    CLOCK_READS_LEFT.with(|left|left.set(if turn==0{reads as usize}else{usize::MAX}));
    let grant=if turn>0&&turn<=number(&narrow["narrowTurns"]){small}else{stock()};
    let next=caller.refreshed_turn_with_decoder(grant,&mut decoder,|cx|admit_original_construction_settled(cx,&mut admission,&mut output,demand,1,|scope,actual|{calls.set(calls.get()+1);actual_byte_birth(scope,actual)}));
    settled=match next{Ok(value)=>value,Err(error)=>{std::mem::forget((caller,decoder,admission,output));panic!("grant level {level} cut {reads} turn {turn} failed: {error:?}")}};
   }
   CLOCK_READS_LEFT.with(|left|left.set(usize::MAX));
   assert!(settled,"grant level {level} cut {reads} did not settle");assert_eq!(output.as_deref().copied(),Some(number(&law["value"]) as u8));assert_eq!(calls.get(),number(&law["constructorCalls"]));
   retire(&mut caller,&mut output);close_admission(&mut caller,&mut admission);finish(&mut caller,&mut decoder);caller.retire(stock());
  }
 }
}
'''+s[a:]
    f.write_text(s)
else:
    sub(N,'let parent=cx.original_source_parent()?;let allows=parent.recorded_clock_allows(cx)?;if !allows{return Ok(false)}Ok(additional<=cx.fuel_remaining())','Ok(additional<=cx.fuel_remaining())',lambda s:'let allows=parent.recorded_clock_allows' not in s)
    sub(N,'let parent=cx.original_source_parent()?;if !parent.recorded_clock_allows(cx)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original Source clock declined new construction"))}let grant=cx.retained_grant();','let grant=cx.retained_grant();',lambda s:'declined new construction' not in s)
    sub(N,'match cx.original_source_parent().and_then(|parent|parent.recorded_clock_allows(cx)){Ok(true)=>{},Ok(false)=>return RetainedWorkOutcome{result:Ok(None),work:0},Err(error)=>return fail(error)}','',lambda s:'Ok(false)=>return RetainedWorkOutcome{result:Ok(None),work:0},Err(error)=>return fail(error)}let demand' not in s)
    sub(B,'&&cx.fuel_remaining()>=RETIRE_WORK&&cx.original_source_parent()?.recorded_clock_allows(cx)?))','&&cx.fuel_remaining()>=RETIRE_WORK))',lambda s:'RETIRE_WORK&&cx.original_source_parent' not in s)
    sub(B,'return Ok(OriginalJobReturnBirthTurn::ClockPending)}let result=self.advance_inner(cx);','return Ok(OriginalJobReturnBirthTurn::ClockPending)}\n  if cx.original_turn_fuel_remaining()!=0&&!cx.original_source_parent()?.recorded_clock_allows(cx)?{Self::clock_end(cx)?;return Ok(OriginalJobReturnBirthTurn::ClockPending)}\n  let result=self.advance_inner(cx);',lambda s:'Self::clock_end(cx)?;return Ok(OriginalJobReturnBirthTurn::ClockPending)' in s)
