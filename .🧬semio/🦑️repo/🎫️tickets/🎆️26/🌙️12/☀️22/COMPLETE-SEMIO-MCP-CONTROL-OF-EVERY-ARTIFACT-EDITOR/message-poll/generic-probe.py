"""📐️ Measurement only (never merged): counts what the generic retained JSON receiving spends per input byte of a message Poll.
generic-probe.py --root <tree that already carries message-poll>."""
import pathlib,sys
root=pathlib.Path(sys.argv[sys.argv.index('--root')+1])
def replace(path,old,new):
    text=path.read_text(); assert text.count(old)==1,f'{path}: {text.count(old)} x {old[:70]!r}'; path.write_text(text.replace(old,new))
receiving=root/'🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🫴️unique/🦀️.rs'
replace(receiving,' pub fn constructor_demand()->RetirementDemand{',' pub fn probe_phase(&self)->usize{self.phase as usize}\n pub fn probe_demands()->(u64,u64){(PROBE_CALLS.load(std::sync::atomic::Ordering::Relaxed),PROBE_NANOS.load(std::sync::atomic::Ordering::Relaxed))}\n pub fn constructor_demand()->RetirementDemand{')
replace(receiving,'let mut d=self.demands(input,body,maximum_work_units)?;','let probe=std::time::Instant::now();let mut d=self.demands(input,body,maximum_work_units)?;PROBE_CALLS.fetch_add(1,std::sync::atomic::Ordering::Relaxed);PROBE_NANOS.fetch_add(probe.elapsed().as_nanos() as u64,std::sync::atomic::Ordering::Relaxed);')
replace(receiving,'#[derive(Clone,Copy,PartialEq,Eq)]\nenum Phase{','static PROBE_CALLS:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);\nstatic PROBE_NANOS:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);\n#[derive(Clone,Copy,PartialEq,Eq)]\nenum Phase{')
tests=root/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input/🧪️tests/🦀️.rs'
tests.write_text(tests.read_text()+'''
/// 📐️ A paid turn for a measuring law: it reads the receipt and leaves the heap unchecked, so an uncounted byte cannot hide the table.
fn measured<T>(caller:&mut OriginalJobFixtureCaller,grant:RetainedCloneGrant,run:impl FnOnce(&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->T{caller.turn(grant,run).unwrap()}

#[test]
fn generic_receiving_costs_the_same_per_byte_at_any_size(){
    with_input_decode_stack(||{
        let mut table=String::new();
        let rows:Vec<[f64;4]>=[321usize,1_000,4_000].into_iter().map(|length|generic_message_cost(length,&mut table)).collect();
        let slope=|axis:usize|((rows[1][axis]-rows[0][axis])/679.0,(rows[2][axis]-rows[1][axis])/3_000.0);
        for(axis,name)in["steps","work units","admissions","bytes moved"].into_iter().enumerate(){
            let(low,high)=slope(axis);
            table.push_str(&format!("generic-receiving marginal {name} per byte: 321..1000 = {low:.2}, 1000..4000 = {high:.2}{}\\n",if high<=1.5*low+1.0{""}else{" GROWS FASTER THAN THE WIRE"}));
        }
        panic!("this measuring law fails on purpose so its table survives the run:\\n{table}");
    });
}

fn generic_message_cost(length:usize,table:&mut String)->[f64;4]{
    const LIMITS:&str="[47836160,2949668352,1946157056,1476395008,64,979000000,1000000,86415461134,256,1048576,256]";
    let poll=|uri:&str,text:&str|format!(" {{\\"Poll\\":{{\\"events\\":[{{\\"message\\":{{\\"source\\":{{\\"backbone\\":{{\\"uri\\":\\"{uri}\\"}}}},\\"payload\\":\\"{text}\\"}}}}],\\"command_page\\":null,\\"cold_pair_page\\":null,\\"limits\\":{LIMITS}}}}}");
    let room=length-poll("a","").len();
    let wire=poll(&"a".repeat(1+room%4),&"QUJD".repeat(room/4));
    let wire=wire.as_bytes();
    assert_eq!(wire.len(),length);
    let receiver_bytes=size_of::<OriginalActorInputReceiving>();
    let stock=RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:32_000_000,maximum_capacity_bytes:32_000_000,maximum_release_bytes:32_000_000,maximum_depth:128};
    let admission=RetainedCloneGrant{maximum_copy_bytes:receiver_bytes+16_384,..stock};
    let slice=RetainedCloneGrant{maximum_items:256,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(963),Generation(2),stock,clock,500_000_000,100_000);
    caller.retain_dispatch().unwrap();
    caller.admit_return_table();
    let mut receiver=measured(&mut caller,admission,|cx|{
        assert!(charge(cx,false,receiver_bytes)?);
        Ok(OriginalActorInputReceiving::new_bound(
            OriginalNativeDecodePolicy{maximum_owned_bytes:stock.maximum_capacity_bytes},
            JsonReadLimits{maximum_bytes:stock.maximum_copy_bytes as u64,maximum_allocation_bytes:stock.maximum_capacity_bytes,maximum_depth:64,maximum_items:stock.maximum_items as u64},
            wire,cx,
        ))
    });
    let(mut steps,mut work,mut items,mut moved,mut capacity)=(0usize,0u128,0usize,0usize,0usize);
    let mut phases=[(0usize,0u128);9];
    let(calls,nanos)=semio_framework_pack_json_output_receiving::OriginalJsonOutputReceiving::<ActorInput>::probe_demands();
    let began=std::time::Instant::now();
    let mut state=InputAdmission::Pending;
    while state==InputAdmission::Pending&&steps<2_000_000{
        let phase=receiver.decoder.receiver().map_or(0,|receiving|receiving.probe_phase());
        let turn=std::time::Instant::now();
        state=measured(&mut caller,slice,|cx|{let before=cx.original_work_units_spent();let state=receiver.advance(Some(wire),cx)?;work+=cx.original_work_units_spent()-before;Ok(state)});
        phases[phase].0+=1;
        phases[phase].1+=turn.elapsed().as_nanos();
        let receipt=caller.receipt();
        items+=receipt.copied_items;moved+=receipt.copied_bytes;capacity+=receipt.retained_capacity_bytes;
        steps+=1;
    }
    let micros=began.elapsed().as_micros();
    let(after_calls,after_nanos)=semio_framework_pack_json_output_receiving::OriginalJsonOutputReceiving::<ActorInput>::probe_demands();
    assert_eq!(state,InputAdmission::Ready,"{length}: {steps} steps");
    table.push_str(&format!("generic-receiving {length} B: steps {steps}, work {work}, admissions {items}, moved {moved} B, capacity {capacity} B, {micros} us, root quotes {} in {} us\\n",after_calls-calls,(after_nanos-nanos)/1_000));
    for(phase,name)in["Parse","Bind","Source","Receiver","Receive","Take","CloseReceiver","CloseParser","Ready"].into_iter().enumerate(){
        table.push_str(&format!("generic-receiving {length} B   {name}: {} steps, {} us\\n",phases[phase].0,phases[phase].1/1_000));
    }
    caller.cancel().cancel_now();
    for _ in 0..2_000_000{
        if receiver.terminal_is_empty(){break;}
        let held=(!receiver.input_returned()).then_some(wire);
        measured(&mut caller,stock,|cx|cx.with_original_retirement(|cx|{
            if receiver.begin_close(held,cx)?{receiver.advance(held,cx)?;}
            Ok(())
        }));
    }
    assert!(receiver.terminal_is_empty());
    caller.retire(stock);
    [steps as f64,work as f64,items as f64,moved as f64]
}
''')
outcome=root/'🧰️framework/🔨️modules/🌱️value/🛬️decode/📬️outcome/🛬️receiving/🦀️.rs'
replace(outcome,'impl From<ValueError> for OriginalReceivingPrimary {\n    fn from(error:ValueError)->Self { ','impl From<ValueError> for OriginalReceivingPrimary {\n    #[track_caller]\n    fn from(error:ValueError)->Self { probe_refusal(&error,std::panic::Location::caller()); ')
replace(outcome,'impl std::ops::DerefMut for OriginalReceivingPrimary { fn deref_mut(&mut self)->&mut OriginalReceivingCauses { ','impl std::ops::DerefMut for OriginalReceivingPrimary { #[track_caller] fn deref_mut(&mut self)->&mut OriginalReceivingCauses { if self.causes.is_none(){probe_refusal(&"cause written in place",std::panic::Location::caller())} ')
replace(outcome,'    pub fn from_fields(','    #[track_caller]\n    pub fn from_fields(')
replace(outcome,'Self{causes:(!empty).then(||','if !empty{probe_refusal(&(&primary,&quote_refusal,&allocation_refusal,&work_refusal,&receipt_refusal),std::panic::Location::caller())} Self{causes:(!empty).then(||')
replace(outcome,'const NO_CAUSES:&OriginalReceivingCauses=&OriginalReceivingCauses::EMPTY;','const NO_CAUSES:&OriginalReceivingCauses=&OriginalReceivingCauses::EMPTY;\nstatic PROBE_PRINTED:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);\nfn probe_refusal(cause:&dyn std::fmt::Debug,at:&std::panic::Location<\'_>){if PROBE_PRINTED.fetch_add(1,std::sync::atomic::Ordering::Relaxed)<12{eprintln!("PROBE boxed refusal at {at}: {cause:.600?}")}}')
manifest=root/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input/📦️packages/🦀️rust/Cargo.toml'
print('pack-json-output-receiving in manifest:','semio-framework-pack-json-output-receiving' in manifest.read_text())
