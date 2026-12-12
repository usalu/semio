use super::*;

/// 🎟️ Keeps every cleanup span inside the original caller wallet and native receipt.
fn retire_original_semio_owner<T:semio_framework_value::retirement::RetireOwned>(value:T,quantum:usize,caller:semio_framework_value::RetainedCloneGrant,total:&mut semio_framework_value::RetainedCloneProgress,control:&mut semio_framework_value::NativeEncodeControl<'_>)->semio_framework_value::RetainedCloneProgress{
    use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep};
    let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::new(value).unwrap_or_else(|(error,_)|panic!("original semio retirement owner: {error}"));
    let mut bank=semio_framework_value_testing_admission::stocked_bank();
    assert!(matches!(semio_framework_value_testing_admission::controlled_step(&mut bank,&mut owner,Default::default()).result.unwrap(),RetainedCloneStep::Progress(progress)if progress==RetainedCloneProgress::default()));
    let mut performed=RetainedCloneProgress::default();let mut turns=0;
    while !owner.terminal_is_empty(){
        turns+=1;assert!(turns<=caller.maximum_items);
        let remaining=RetainedCloneGrant{maximum_items:caller.maximum_items-total.copied_items,maximum_copy_bytes:caller.maximum_copy_bytes-total.copied_bytes,maximum_capacity_bytes:caller.maximum_capacity_bytes-total.retained_capacity_bytes,maximum_release_bytes:caller.maximum_release_bytes-total.released_bytes,maximum_depth:caller.maximum_depth};
        let copy=owner.next_copy_byte_demand().unwrap();let work=quantum.max(copy).min(remaining.maximum_copy_bytes);let capacity=owner.next_capacity_byte_demand(work).unwrap();let release=owner.next_release_byte_demand().unwrap();let depth=owner.next_depth_demand().unwrap();
        assert!(remaining.maximum_items>0&&copy<=remaining.maximum_copy_bytes&&capacity<=remaining.maximum_capacity_bytes&&release<=remaining.maximum_release_bytes&&depth<=remaining.maximum_depth);
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:work,..remaining};control.checkpoint().unwrap();control.charge(capacity).unwrap();
        let mut measured=None;let(poll,_)=semio_framework_value_testing_admission::bank_run(&mut bank,grant,1<<20,|effect|{let(poll,allocated,released)=semio_framework_trace_memory_testing::observe_backing(||owner.step(work,effect));measured=Some((allocated,released));poll});let semio_framework_value::RetainedWorkPoll::Complete(turn)=poll else{panic!("funded original cleanup stayed pending")};let(allocated,released)=measured.unwrap();let progress=turn.result.unwrap().progress();assert_eq!((allocated,released),(progress.retained_capacity_bytes,progress.released_bytes));assert!(progress.fits(grant));assert_ne!(progress,RetainedCloneProgress::default(),"funded original cleanup must make progress");*total=total.checked_add(progress).unwrap();performed=performed.checked_add(progress).unwrap();
    }
    performed
}

fn envelope_step(bank:&mut semio_framework_value_testing_admission::EffectBank,caller:semio_framework_value::RetainedCloneGrant,cursor:&mut RetainedTextEnvelope,units:usize,copy:usize,control:&mut semio_framework_value::NativeEncodeControl<'_>)->Result<Option<String>,semio_framework_value::ValueError>{
    semio_framework_value_testing_admission::bank_primitive(bank,caller,|effect|cursor.step(units,copy,control,effect))
}
fn envelope_step_observed(bank:&mut semio_framework_value_testing_admission::EffectBank,caller:semio_framework_value::RetainedCloneGrant,cursor:&mut RetainedTextEnvelope,units:usize,copy:usize,control:&mut semio_framework_value::NativeEncodeControl<'_>)->(Result<Option<String>,semio_framework_value::ValueError>,usize,usize){
    let mut seen=(0,0);
    let result=semio_framework_value_testing_admission::bank_primitive(bank,caller,|effect|{let(result,allocated,released)=semio_framework_trace_memory_testing::observe_backing(||cursor.step(units,copy,control,effect));seen=(allocated,released);result});
    (result,seen.0,seen.1)
}

#[test]
fn retained_text_envelope_preserves_original_body_and_bounds_resume_cancel_and_release() {
    use semio_framework_value::{NativeEncodeControl, ValueRefusalKind};
    let fixture: serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🚦️controlled/🔣️.json")).unwrap();
    let body=fixture["textBody"].as_str().unwrap().repeat(fixture["retained"]["textRepeats"].as_u64().unwrap() as usize);
    let id=fixture["id"].as_str().unwrap(); let version=fixture["version"].as_u64().unwrap() as u16;
    let expected=wrap_text(&SemioEnvelope::from_envelope_id(id,Component::Dsl,version).unwrap(),&body);
    let grant=fixture["retained"]["retirementBytes"].as_u64().unwrap() as usize;
    let declared=&fixture["retained"]["callerGrant"];let caller=semio_framework_value::RetainedCloneGrant{maximum_items:declared["maximumItems"].as_u64().unwrap()as usize,maximum_copy_bytes:declared["maximumCopyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:declared["maximumCapacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:declared["maximumReleaseBytes"].as_u64().unwrap()as usize,maximum_depth:declared["maximumDepth"].as_u64().unwrap()as usize};
    let mut bank=semio_framework_value_testing_admission::stocked_bank();
    assert!(fixture["retained"]["maximumRetirementDepth"].as_u64().unwrap()>0);let ownership=&fixture["retained"]["ownership"];assert_eq!(ownership["copy"],"bounded-original-payload");assert_eq!(ownership["capacity"],"exact-natural-birth");assert_eq!(ownership["release"],"exact-physical-allocation");assert_eq!(ownership["depth"],"exact-original-frontier");assert_eq!(ownership["refusal"],"original-owner-kept");
    for budget in fixture["retained"]["budgets"].as_array().unwrap() {
        let source=body.clone(); let pointer=source.as_ptr();
        let mut cursor=RetainedTextEnvelope::new(id.into(),Component::Dsl,version,source,caller);
        assert_eq!(cursor.source_body().unwrap().as_ptr(),pointer);
        let mut accept=|_|true; let mut control=NativeEncodeControl::new(fixture["retained"]["nativeMaximum"].as_u64().unwrap()as usize,&mut accept);
        assert!(envelope_step(&mut bank,caller,&mut cursor,1,grant,&mut control).unwrap().is_none());
        let output=loop { let before=cursor.position(); assert!(envelope_step(&mut bank,caller,&mut cursor,0,0,&mut control).unwrap().is_none()); assert_eq!(cursor.position(),before); let before=cursor.progress();let(step,allocated,released)=envelope_step_observed(&mut bank,caller,&mut cursor,budget.as_u64().unwrap() as usize,grant,&mut control);let after=cursor.progress();assert_eq!((allocated,released),(after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes));if let Some(output)=step.unwrap(){break output;} };
        assert_eq!(output,expected); assert!(cursor.source_body().is_none());assert!(cursor.progress().fits(caller));assert_eq!(cursor.remaining_grant().maximum_copy_bytes,caller.maximum_copy_bytes-cursor.progress().copied_bytes);
        assert!(cursor.retirement.is_none());let mut total=cursor.progress();retire_original_semio_owner(cursor,grant,caller,&mut total,&mut control);
        let output_capacity=output.capacity();let progress=retire_original_semio_owner(output,grant,caller,&mut total,&mut control);assert!(progress.released_bytes>=output_capacity,"the exact physical output allocation is fully returned independently of the small copy grant");
    }
    for stop in [0,1,8,64,256,512,800] {
        let mut cursor=RetainedTextEnvelope::new(id.into(),Component::Dsl,version,body.clone(),caller);
        let live=std::cell::Cell::new(true); let mut accept=|_|live.get(); let mut control=NativeEncodeControl::new(fixture["retained"]["nativeMaximum"].as_u64().unwrap()as usize,&mut accept);
        for turn in 0..stop { assert!(envelope_step(&mut bank,caller,&mut cursor,1,grant,&mut control).unwrap().is_none(),"the envelope outlives {stop} one-unit turns (finished at turn {turn})"); }
        let before=cursor.position(); live.set(false); assert_eq!(envelope_step(&mut bank,caller,&mut cursor,1,grant,&mut control).unwrap_err().kind,ValueRefusalKind::Canceled); assert_eq!(cursor.position(),before);
        let sources=cursor.source_body().map_or(0,|body|body.len());let mut total=cursor.progress();live.set(true);let progress=retire_original_semio_owner(cursor,grant,caller,&mut total,&mut control);assert!(progress.released_bytes>=sources);
    }
    let final_step=std::cell::Cell::new(0usize);let mut accept=|event:semio_framework_value::native_encoding::NativeEncodeProgress|{final_step.set(event.completed);true};let mut baseline=RetainedTextEnvelope::new(id.into(),Component::Dsl,version,body.clone(),caller);let mut native=NativeEncodeControl::new(fixture["retained"]["nativeMaximum"].as_u64().unwrap()as usize,&mut accept);let output=loop{if let Some(output)=envelope_step(&mut bank,caller,&mut baseline,1,grant,&mut native).unwrap(){break output}};let cutoff=final_step.get();assert!(cutoff>0);let mut total=baseline.progress();retire_original_semio_owner(baseline,grant,caller,&mut total,&mut native);retire_original_semio_owner(output,grant,caller,&mut total,&mut native);drop(native);
    let live=std::cell::Cell::new(true);let once=std::cell::Cell::new(true);let mut accept=|event:semio_framework_value::native_encoding::NativeEncodeProgress|{if once.get()&&event.completed==cutoff{once.set(false);live.set(false);}live.get()};let mut cursor=RetainedTextEnvelope::new(id.into(),Component::Dsl,version,body.clone(),caller);let mut native=NativeEncodeControl::new(fixture["retained"]["nativeMaximum"].as_u64().unwrap()as usize,&mut accept);loop{match envelope_step(&mut bank,caller,&mut cursor,1,grant,&mut native){Ok(None)=>{},Err(error)=>{assert_eq!(error.kind,ValueRefusalKind::Canceled);break},Ok(Some(_))=>panic!("original final cancellation published owned output")}}assert_eq!(fixture["retained"]["finalPublication"]["completedOnRefusal"],false);assert!(!cursor.complete);assert!(cursor.retirement.as_ref().unwrap().terminal_is_empty());let pointer=cursor.output.as_ref().unwrap().as_ptr();assert_eq!(cursor.output.as_deref().unwrap(),expected);live.set(true);let output=envelope_step(&mut bank,caller,&mut cursor,1,grant,&mut native).unwrap().unwrap();assert_eq!(output.as_ptr(),pointer);assert_eq!(output,expected);let mut total=cursor.progress();retire_original_semio_owner(cursor,grant,caller,&mut total,&mut native);retire_original_semio_owner(output,grant,caller,&mut total,&mut native);assert!(total.fits(caller));
    let narrowed=semio_framework_value::RetainedCloneGrant{maximum_items:fixture["retained"]["undergrantItems"].as_u64().unwrap()as usize,..caller};
    let mut underfunded=RetainedTextEnvelope::new(id.into(),Component::Dsl,version,body.clone(),narrowed);let original=underfunded.source_body().unwrap().as_ptr();let mut accept=|_|true;let mut native=NativeEncodeControl::new(fixture["retained"]["nativeMaximum"].as_u64().unwrap()as usize,&mut accept);
    loop{match envelope_step(&mut bank,caller,&mut underfunded,1,grant,&mut native){Ok(None)=>{},Err(error)=>{assert_eq!(error.kind,ValueRefusalKind::WorkLimit);break},Ok(Some(_))=>panic!("independent 256-item undergrant cannot cover the original payload")}}
    assert_eq!(underfunded.source_body().unwrap().as_ptr(),original);let progress=underfunded.progress();assert_eq!(progress.copied_items,narrowed.maximum_items);let owned=native.owned_bytes();assert_eq!(envelope_step(&mut bank,caller,&mut underfunded,1,grant,&mut native).unwrap_err().kind,ValueRefusalKind::WorkLimit);assert_eq!(underfunded.progress(),progress);assert_eq!(native.owned_bytes(),owned);let mut total=progress;retire_original_semio_owner(underfunded,grant,caller,&mut total,&mut native);assert!(total.fits(caller));
    let mut cursor=RetainedTextEnvelope::new(id.into(),Component::Dsl,version,body,caller);let pointer=cursor.source_body().unwrap().as_ptr();let mut accept=|_|true; let mut control=NativeEncodeControl::new(fixture["retained"]["nativeMaximum"].as_u64().unwrap()as usize,&mut accept);assert_eq!(control.scoped_maximum(1,|control|envelope_step(&mut bank,caller,&mut cursor,1,grant,control)).unwrap_err().kind,ValueRefusalKind::OwnershipLimit);assert_eq!(cursor.source_body().unwrap().as_ptr(),pointer);let mut total=cursor.progress();retire_original_semio_owner(cursor,grant,caller,&mut total,&mut control);
    let script="const x=JSON.parse(await Bun.stdin.text());const bytes=new TextEncoder().encode('semio '+x.id+'.dsl v'+x.version+'\\n'+x.textBody.repeat(x.retained.textRepeats));await Bun.write(Bun.stdout,bytes)";
    use std::{io::Write,process::{Command,Stdio}}; let mut child=Command::new("bun").args(["-e",script]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap(); child.stdin.take().unwrap().write_all(fixture.to_string().as_bytes()).unwrap(); let result=child.wait_with_output().unwrap(); assert!(result.status.success()); assert_eq!(result.stdout,expected.as_bytes());
}

#[test]
fn semio_envelope_identity_matches_independent_neutral_vectors() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪪️envelope-identity/🔣️.json")).expect("neutral envelope vectors");
    let expected = &vectors["expected"];
    for case in vectors["cases"].as_array().unwrap() {
        let item = &case["envelope"];
        let envelope = SemioEnvelope {
            plugin: item["plugin"].as_str().unwrap().into(),
            artifact: item["artifact"].as_str().unwrap().into(),
            component: Component::parse(item["component"].as_str().unwrap()).unwrap(),
            version: item["version"].as_u64().unwrap() as u16,
        };
        assert_eq!(envelope.matches_identity(expected["id"].as_str().unwrap(), Component::parse(expected["component"].as_str().unwrap()).unwrap(), expected["version"].as_u64().unwrap() as u16), case["matches"].as_bool().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn text_preamble_round_trip() {
    let env = SemioEnvelope { plugin: "gis".into(), artifact: "gismap".into(), component: Component::Dsl, version: 1 };
    let wrapped = wrap_text(&env, "positions [id:TEXT] { }");
    let (parsed, body) = split_text_preamble(&wrapped).unwrap();
    assert_eq!(parsed, env);
    assert!(body.starts_with("positions"));
}

#[test]
fn text_body_round_trips_exactly_including_bom_and_leading_whitespace() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📜️text-framing/🔣️.json")).unwrap();
    let env = SemioEnvelope { plugin: "gis".into(), artifact: "gismap".into(), component: Component::Dsl, version: 1 };
    assert_eq!(format!("{}\n", env.preamble_line()), fixture["preamble"].as_str().unwrap());
    for row in fixture["framing"].as_array().unwrap() {
        let body = row["body"].as_str().unwrap();
        let wire: Vec<u8> = (0..row["wireHex"].as_str().unwrap().len() / 2).map(|index| u8::from_str_radix(&row["wireHex"].as_str().unwrap()[index * 2..index * 2 + 2], 16).unwrap()).collect();
        let wrapped = wrap_text(&env, body);
        assert_eq!(wrapped.as_bytes(), wire.as_slice(), "{body:?}: bytes equal the independent Python codecs encoding");
        let (parsed, rest) = split_text_preamble(&wrapped).unwrap();
        assert_eq!(parsed, env);
        assert_eq!(rest, body, "{body:?}");
        let crlf = wrapped.replacen('\n', "\r\n", 1);
        assert_eq!(split_text_preamble(&crlf).unwrap().1, body, "{body:?} behind a CRLF preamble");
        let with_file_bom = format!("\u{feff}{wrapped}");
        assert_eq!(split_text_preamble(&with_file_bom).unwrap().1, body, "{body:?} behind a file BOM");
    }
}

#[test]
fn dispatcher_routes_a_natural_file_to_the_handler_of_its_exact_version() {
    fn brep_v1(_: &[u8]) -> Result<(), String> { Ok(()) }
    fn brep_v2(_: &[u8]) -> Result<(), String> { Err("brep v2".into()) }
    static BREP_V1: SemioFormat = SemioFormat { token: "dispatch.brep.v1", verify: brep_v1 };
    static BREP_V2: SemioFormat = SemioFormat { token: "dispatch.brep.v2", verify: brep_v2 };
    let one = SemioEnvelope { plugin: "dispatch".into(), artifact: "brep".into(), component: Component::Dsl, version: 1 };
    let two = SemioEnvelope { version: 2, ..one.clone() };
    register_format(one.clone(), &BREP_V1).unwrap();
    register_format(two.clone(), &BREP_V2).unwrap();
    for (envelope, expected) in [(&one, Ok(())), (&two, Err("brep v2".to_string()))] {
        let text = wrap_text(envelope, "\u{feff}  body");
        let (found, handler) = dispatch(text.as_bytes()).unwrap();
        assert_eq!(&found, envelope);
        assert_eq!((handler.verify)(text.as_bytes()), expected);
        let binary = wrap_binary(&SemioEnvelope { component: Component::Pack, ..envelope.clone() }, b"x");
        assert!(matches!(dispatch(&binary), Err(SemioError::UnknownEnvelope(_))), "an unregistered component never reaches a handler");
    }
    assert!(matches!(dispatch(wrap_text(&SemioEnvelope { version: 9, ..one.clone() }, "x").as_bytes()), Err(SemioError::UnknownEnvelope(_))));
    assert!(matches!(dispatch(b"plain text"), Err(SemioError::InvalidPreamble(_))));
    assert!(registered_envelope_keys().unwrap().contains(&"dispatch.brep.dsl v2".to_string()));
    assert_eq!(NATURAL_FILE_EXTENSION, ".semio");
}

#[test]
fn one_parser_reads_every_envelope_identity_the_same_way() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📜️text-framing/🔣️.json")).unwrap();
    for row in fixture["envelopeIds"].as_array().unwrap() {
        let component = Component::parse(row["component"].as_str().unwrap()).unwrap();
        let version = row["version"].as_u64().unwrap() as u16;
        let from_id = SemioEnvelope::from_envelope_id(row["id"].as_str().unwrap(), component, version).unwrap();
        let from_line = parse_preamble_line(row["line"].as_str().unwrap()).unwrap();
        assert_eq!(from_id, from_line, "{row}");
        assert_eq!((from_id.plugin.as_str(), from_id.artifact.as_str()), (row["plugin"].as_str().unwrap(), row["artifact"].as_str().unwrap()), "{row}");
        assert_eq!(from_id.preamble_line(), row["line"].as_str().unwrap());
        assert!(from_id.matches_identity(row["id"].as_str().unwrap(), component, version));
    }
    assert!(SemioEnvelope::from_envelope_id("nodot", Component::Dsl, 1).is_err());
}

#[test]
fn wrap_text_never_interprets_a_body_that_looks_like_a_preamble() {
    let env = SemioEnvelope { plugin: "gis".into(), artifact: "gismap".into(), component: Component::Dsl, version: 1 };
    for body in ["semio foreign.doc.dsl v9\nrest", "semio broken preamble\nrest", "semio gis.gismap.dsl v1\nnested"] {
        let wrapped = wrap_text(&env, body);
        assert_eq!(split_text_preamble(&wrapped).unwrap().1, body, "{body:?}");
    }
}

#[test]
fn registry_resolves_envelopes_by_identity_and_version() {
    fn verify_one(_: &[u8]) -> Result<(), String> { Ok(()) }
    fn verify_two(_: &[u8]) -> Result<(), String> { Err("version two handler".into()) }
    static V1: SemioFormat = SemioFormat { token: "regtest.v1", verify: verify_one };
    static V1_OTHER_OWNER: SemioFormat = SemioFormat { token: "regtest.other-owner", verify: verify_one };
    static V2: SemioFormat = SemioFormat { token: "regtest.v2", verify: verify_two };
    let one = SemioEnvelope { plugin: "regtest".into(), artifact: "doc".into(), component: Component::Dsl, version: 1 };
    let two = SemioEnvelope { version: 2, ..one.clone() };
    let three = SemioEnvelope { version: 3, ..one.clone() };
    register_format(one.clone(), &V1).unwrap();
    register_format(two.clone(), &V2).unwrap();
    assert!(register_format(two.clone(), &V2).is_ok(), "registering the same token again is a no-op");
    assert!(matches!(register_format(two.clone(), &V1_OTHER_OWNER), Err(SemioError::DuplicateEnvelope(_))), "a different owner of one identity is refused");
    assert!(verify(wrap_text(&one, "x").as_bytes()).is_ok());
    assert_eq!(verify(wrap_text(&two, "x").as_bytes()), Err(SemioError::InvalidPreamble("version two handler".into())));
    assert!(matches!(verify(wrap_text(&three, "x").as_bytes()), Err(SemioError::UnknownEnvelope(_))));
}

#[test]
fn binary_header_round_trip() {
    let env = SemioEnvelope { plugin: "gis".into(), artifact: "gismap".into(), component: Component::Pack, version: 1 };
    let inner = b"payload-bytes";
    let wrapped = wrap_binary(&env, inner);
    let (parsed, payload) = unwrap_binary(&wrapped).unwrap();
    assert_eq!(parsed, env);
    assert_eq!(payload, inner);
}

#[test]
fn sniff_text_and_binary() {
    let dsl_env = SemioEnvelope::from_envelope_id("gis.gismap", Component::Dsl, 1).unwrap();
    let text = wrap_text(&dsl_env, "schema=gis.map id=x");
    assert_eq!(sniff(text.as_bytes()).unwrap().component, Component::Dsl);
    let bin = wrap_binary(&SemioEnvelope::from_envelope_id("gis.gismap", Component::Pack, 1).unwrap(), b"x");
    assert_eq!(sniff(&bin).unwrap().component, Component::Pack);
}

#[path = "../⚠️emission/🦀️.rs"]
mod emission;

#[test]
fn original_controlled_binary_refusal_keeps_borrowed_wire_and_zero_system_allocation() {
    use semio_framework_value::{ValueError, ValueRefusalKind};
    use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🚦️controlled/🔣️.json")).unwrap();
    let id=fixture["id"].as_str().unwrap();let version=fixture["version"].as_u64().unwrap()as u16;
    let wire=wrap_binary(&SemioEnvelope::from_envelope_id(id,Component::Pack,version).unwrap(),fixture["textBody"].as_str().unwrap().as_bytes());
    for row in fixture["binaryRefusals"].as_array().unwrap(){
        let mut bytes=wire.clone();let mut declared=id;match row["case"].as_str().unwrap(){"prefix"=>bytes[0]=0,"truncated"=>bytes[8..12].copy_from_slice(&u32::MAX.to_le_bytes()),"identity"=>declared="foreign.owner",_=>panic!("unknown original case")};
        let pointer=bytes.as_ptr();let mut accept=|_|true;let mut control=NativeDecodeControl::new(0,&mut accept);
        let(result,allocated,released)=semio_framework_trace_memory_testing::observe_backing(||unwrap_binary_controlled(&bytes,declared,Component::Pack,version,&mut control));
        let error:ValueError=result.unwrap_err();assert_eq!(error.kind,ValueRefusalKind::InvalidValue);assert_eq!(error.to_string(),row["message"].as_str().unwrap());assert_eq!((allocated,released),(0,0));assert_eq!(error.retained_progress(),Default::default());assert_eq!(bytes.as_ptr(),pointer);assert_eq!(control.owned_bytes(),0);
    }
    let mut canceled=|_|false;let mut control=NativeDecodeControl::new(0,&mut canceled);let(result,allocated,released)=semio_framework_trace_memory_testing::observe_backing(||unwrap_binary_controlled(&wire,id,Component::Pack,version,&mut control));assert_eq!(result.unwrap_err().kind,ValueRefusalKind::Canceled);assert_eq!((allocated,released),(0,0));
}
