from pathlib import Path
import hashlib, sys
source = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📥️original-media/📖️source-reader.rs')
test = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📥️original-media/source-reader-test.rs')
expected_source = "184ccb68435fbb00213dcc92af3b25614f192025b7f5523e1fc311bb29b1bf14"
expected_test = "f8d481d5f68eaf997ee89248ccfcfc40441f2ec2513af3d7400d7f7acfe751bb"
port = r'''
    /// 📬️ Records one fragment and its length under the same original Source effect.
    pub fn advance_recorded(&mut self,output:&mut[u8],record:&mut Option<usize>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        validate_source(self.binding,cx)?;
        if record.is_some(){return Err(ValueError::invariant("natural reader receipt is occupied").into())}
        if cx.is_cancelled()||cx.should_yield(){return Ok(false)}
        let source=self.source.as_ref().and_then(|owner|owner.original()).ok_or_else(||ValueError::invariant("natural reader source is absent"))?;
        if self.offset!=source.len()&&output.is_empty(){return Err(ValueError::invariant("natural reader output is empty").into())}
        let(mut demand,work)=self.demand(output.len())?;
        demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<usize>>()).ok_or_else(||ValueError::invariant("natural reader receipt demand overflow"))?;
        demand.depth=demand.depth.max(1);
        let work=work.checked_add(1).ok_or_else(||ValueError::invariant("natural reader receipt work overflow"))?;
        Ok(run(cx,|effect|{
            if !paid(effect,demand,work)?{return Ok((false,Default::default()))}
            let source=self.source.as_ref().and_then(|owner|owner.original()).ok_or_else(||ValueError::invariant("natural reader source is absent"))?;
            let count=if self.offset==source.len(){0}else{let leaf=source.retained_bytes().contiguous_at(self.offset).ok_or_else(||ValueError::invariant("natural reader page is absent"))?;let count=leaf.len().min(output.len()).min(NATURAL_READ_CHUNK);if count==0{return Err(ValueError::invariant("natural reader page is empty"))}output[..count].copy_from_slice(&leaf[..count]);self.offset+=count;count};
            *record=Some(count);
            Ok((true,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })?.unwrap_or(false))
    }
'''
law = r'''
#[test]
fn recorded_natural_fragment_survives_denial_and_returns_original_on_cancel(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("stock-natural-receipt.json")).unwrap();let expected:Vec<u8>=serde_json::from_value(fixture["cases"][1]["bytes"].clone()).unwrap();let bytes=PagedBytes::<8192>::try_from_slice(&expected).unwrap();let pointer=bytes.retained_bytes().contiguous_at(0).unwrap().as_ptr();let mut input=Some(ControlledRetirement::new(bytes).unwrap_or_else(|_|panic!("original page owner")));
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(733),Generation(1),grant(),semio_framework_job::default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();
 let mut reader=None;assert!(caller.turn(grant(),|cx|NaturalPagedRead::admit(&mut input,&mut reader,cx)).unwrap());let mut reader=reader.unwrap();
 let mut output=[0xa5;3];let mut record=None;let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant()};
 assert!(!caller.turn(denied,|cx|reader.advance_recorded(&mut output,&mut record,cx)).unwrap());assert_eq!(reader.position(),fixture["cases"][0]["cursor"].as_u64().unwrap() as usize);assert_eq!(record,None);assert_eq!(output,[0xa5;3]);
 assert!(caller.turn(grant(),|cx|reader.advance_recorded(&mut output,&mut record,cx)).unwrap());assert_eq!(reader.position(),fixture["cases"][1]["cursor"].as_u64().unwrap() as usize);assert_eq!(record,Some(fixture["cases"][1]["receipt"].as_u64().unwrap() as usize));assert_eq!(output.as_slice(),expected.as_slice());
 assert!(caller.turn(grant(),|cx|reader.advance_recorded(&mut output,&mut record,cx)).is_err());assert_eq!(reader.position(),3);assert_eq!(record,Some(3));
 caller.cancel().cancel_now();let mut returned=None;for _ in 0..32{if returned.is_some(){break}caller.turn(grant(),|cx|cx.with_original_retirement(|cx|reader.return_source(&mut returned,cx))).unwrap();}
 let mut owner=returned.expect("same original source");assert_eq!(owner.original().unwrap().retained_bytes().contiguous_at(0).unwrap().as_ptr(),pointer);
 for _ in 0..10000{if owner.terminal_is_empty(){break}caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{let body=cx.retained_grant().maximum_copy_bytes;let demand=owner.next_demand(body)?;close_original_effect_step(cx,demand,|effect|owner.step(body,effect))?;Ok(())})).unwrap();}assert!(owner.terminal_is_empty());drop(owner);drop(reader);caller.retire(grant());
}
'''
if hashlib.sha256(source.read_bytes()).hexdigest()!=expected_source or hashlib.sha256(test.read_bytes()).hexdigest()!=expected_test: raise SystemExit("live sources changed; review")
if "pub fn advance_recorded(" in source.read_text(): raise SystemExit("port already exists; preserve and verify")
if sys.argv[1:]: raise SystemExit("apply disabled until exact Stock actor and frozen digest are verified")
print("dry run: natural source and law hashes match; no native writes")
