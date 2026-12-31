import {strict as assert} from "node:assert";
import {readFileSync,writeFileSync} from "node:fs";
import {resolve} from "node:path";
import {createHash} from "node:crypto";
const root=process.cwd(),stage=resolve(import.meta.dir,"🗑️generated/g"),grammar="🧰️framework/🔨️modules/🎒️pack/🔤️json/🧮️parser-and-grammar-cursor/🦀️.rs",source="🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🫳️borrowed/🦀️.rs",tests="🧰️framework/🔨️modules/🎒️pack/🔤️json/🧮️parser-and-grammar-cursor/🎟️work/🧪️tests/🦀️.rs",files=[grammar,source,tests],meta=JSON.parse(readFileSync(resolve(stage,"stage.json"),"utf8")),sha=(s:string)=>createHash("sha256").update(s).digest("hex"),once=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,"preimage drift");return s.replace(a,b)},old=new Map(files.map(p=>[p,readFileSync(resolve(root,p),"utf8")])),next=new Map(old);
for(const p of files){assert.equal(meta.bases[p],sha(old.get(p)!));assert.equal(readFileSync(resolve(stage,"tree",p),"utf8"),old.get(p));}
let sourceText=next.get(source)!;
sourceText=once(sourceText,"pub trait JsonReadSource {\n    fn byte_len(&self)->usize;","pub trait JsonReadSource {\n    /// 📏️ True only when the source provides constant-time contiguous byte access.\n    fn bulk_read_is_flat(&self)->bool { false }\n    fn byte_len(&self)->usize;");
sourceText=once(sourceText,"impl<S: JsonReadSource + ?Sized> JsonReadSource for &S {\n    fn byte_len", "impl<S: JsonReadSource + ?Sized> JsonReadSource for &S {\n    fn bulk_read_is_flat(&self)->bool { (**self).bulk_read_is_flat() }\n    fn byte_len");
sourceText=once(sourceText,"impl JsonReadSource for str {\n    fn byte_len", "impl JsonReadSource for str {\n    fn bulk_read_is_flat(&self)->bool { true }\n    fn byte_len");
sourceText=once(sourceText,"impl JsonReadSource for [u8] {\n    fn byte_len", "impl JsonReadSource for [u8] {\n    fn bulk_read_is_flat(&self)->bool { true }\n    fn byte_len");
sourceText=once(sourceText,"        *byte = position.checked_add(offset + 1).and_then(|index| source.byte_at(index)).ok_or(JsonError::InvalidUtf8)?;","        *byte = position.checked_add(offset + 1).filter(|index| *index < source.byte_len()).and_then(|index| source.byte_at(index)).ok_or(JsonError::InvalidUtf8)?;");next.set(source,sourceText);
const branch=String.raw`            if !input.bulk_read_is_flat() && self.validated_position<input.byte_len() {
                let mut work=1u64;
                if !known_utf8 {
                    let end=input.byte_len().min(self.validated_position.saturating_add(char::MAX.len_utf8()));
                    for index in self.validated_position..end {
                        let lookup=input.byte_work_demand(index)?;
                        if lookup==0{return Err(ValueError::invariant("JSON source quoted zero lookup work").into());}
                        work=work.checked_add(lookup).ok_or_else(||ValueError::invariant("JSON source validation work overflow"))?;
                    }
                }
                if effect.remaining_work_units()?<work || !effect.funds(demand,work)? { break; }
                if !effect.performed(work)? { break; }
                self.normal_step_work=self.normal_step_work.checked_add(work).ok_or_else(||ValueError::invariant("JSON grammar work counter overflow"))?;
                self.normal_step_progress=self.normal_step_progress.checked_add(RetainedCloneProgress{copied_items:1,..Default::default()})?;
                if known_utf8 { self.validated_position=input.byte_len(); }
                else { let character=borrowed_read_source::character(input,self.validated_position)?; self.validated_position+=character.len_utf8(); }
                control.step()?;
                left-=1;
                continue;
            }
`;
let g=next.get(grammar)!;g=once(g,"            control.admit_turn_capacity(remaining.maximum_capacity_bytes)?;\n            let (run,run_bytes,run_items)=self.bulk_run(input,left,remaining);","            control.admit_turn_capacity(remaining.maximum_capacity_bytes)?;\n"+branch+"            let (run,run_bytes,run_items)=self.bulk_run(input,left,remaining);");next.set(grammar,g);
const laws=String.raw`
#[test]
fn paged_validation_quotes_source_reads_before_access_and_resumes() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️read-work.json")).unwrap();
 let lookup=fixture["lookupWork"].as_u64().unwrap();
 let source=QuotedSource{bytes:b"abc",reads:std::cell::Cell::new(0),quotes:std::cell::Cell::new(0),lookup};
 let grant=RetainedCloneGrant{maximum_items:8,maximum_depth:1,..Default::default()};
 let bank=||semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
 let mut parser=JsonGrammarCursor::<DslValue>::new(JsonMemberPolicy::Reject);let mut accept=|_|true;let mut control=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new_retained(&mut accept);let mut effects=bank();
 let mut result=None;effects.run(grant,1,|effect|{result=Some(parser.step_source(&source,1,&mut control,effect,false));semio_framework_value::RetainedWorkPoll::<(),ValueError>::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok(()),work:effect.performed_work()})});assert_ne!(effects.take_admitted(),Some(false));assert!(result.unwrap().unwrap().is_none());assert_eq!(source.reads.get(),0);assert_eq!(parser.validated_position(),0);
 let mut result=None;effects.run(grant,1<<20,|effect|{result=Some(parser.step_source(&source,3,&mut control,effect,false));semio_framework_value::RetainedWorkPoll::<(),ValueError>::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok(()),work:effect.performed_work()})});assert_ne!(effects.take_admitted(),Some(false));assert!(result.unwrap().unwrap().is_none());assert_eq!(source.reads.get(),3);assert_eq!(parser.validated_position(),3);assert_eq!(parser.last_turn_work(),6*lookup+3);
 let scalar=QuotedSource{bytes:"☀".as_bytes(),reads:std::cell::Cell::new(0),quotes:std::cell::Cell::new(0),lookup};let mut parser=JsonGrammarCursor::<DslValue>::new(JsonMemberPolicy::Reject);let mut result=None;effects.run(grant,1<<20,|effect|{result=Some(parser.step_source(&scalar,1,&mut control,effect,false));semio_framework_value::RetainedWorkPoll::<(),ValueError>::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok(()),work:effect.performed_work()})});assert_ne!(effects.take_admitted(),Some(false));assert!(result.unwrap().unwrap().is_none());assert_eq!(scalar.reads.get(),3);assert_eq!(parser.validated_position(),3);assert_eq!(parser.last_turn_work(),3*lookup+1);assert_eq!(std::str::from_utf8(scalar.bytes).unwrap(),"☀");
 let cancel=std::cell::Cell::new(true);let mut callback=|_|!cancel.get();let mut cancelled=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new_retained(&mut callback);let mut parser=JsonGrammarCursor::<DslValue>::new(JsonMemberPolicy::Reject);let before=source.reads.get();let mut result=None;effects.run(grant,1<<20,|effect|{result=Some(parser.step_source(&source,1,&mut cancelled,effect,false));semio_framework_value::RetainedWorkPoll::<(),ValueError>::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok(()),work:effect.performed_work()})});assert_ne!(effects.take_admitted(),Some(false));assert!(result.unwrap().is_err());assert_eq!(source.reads.get(),before);assert_eq!(parser.validated_position(),0);
 let mut flat=JsonGrammarCursor::<DslValue>::new(JsonMemberPolicy::Reject);let mut result=None;effects.run(grant,1<<20,|effect|{result=Some(flat.step_source(b"x".as_slice(),1,&mut control,effect,false));semio_framework_value::RetainedWorkPoll::<(),ValueError>::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok(()),work:effect.performed_work()})});assert_ne!(effects.take_admitted(),Some(false));assert!(result.unwrap().unwrap().is_none());assert_eq!(flat.validated_position(),1);assert_eq!(flat.last_turn_work(),1);
}
`;
const cleanLaws=laws.replace(/\\u\{([0-9a-f]+)\}/giu,(_,h)=>String.fromCodePoint(parseInt(h,16))).replace(/\\u([0-9a-f]{4})/giu,(_,h)=>String.fromCodePoint(parseInt(h,16)));const externalTest="🧰️framework/🔨️modules/🎒️pack/🔤️json/🧱️core/📦️packages/🦀️rust/tests/paid_validation.rs"; const externalBody="use semio_framework_pack_json_core::{JsonGrammarCursor,JsonMemberPolicy,JsonReadSource};\nuse semio_framework_value::{DslValue,ValueError,retained_clone::RetainedCloneGrant};\nstruct QuotedSource<'a> { bytes: &'a [u8], reads: std::cell::Cell<usize>, quotes: std::cell::Cell<usize>, lookup: u64 }\nimpl JsonReadSource for QuotedSource<'_> {\n fn byte_len(&self)->usize { self.bytes.len() }\n fn byte_at(&self, index: usize)->Option<u8> { self.reads.set(self.reads.get() + 1); self.bytes.get(index).copied() }\n fn byte_work_demand(&self, _index: usize)->Result<u64, ValueError> { self.quotes.set(self.quotes.get() + 1); Ok(self.lookup) }\n}\n\n"+cleanLaws.replace("🧫️read-work.json", "../../../../🧮️parser-and-grammar-cursor/🎟️work/🧪️tests/🧫️read-work.json"); require("node:fs").mkdirSync(require("node:path").dirname(resolve(stage,"tree",externalTest)),{recursive:true}); writeFileSync(resolve(stage,"tree",externalTest),externalBody);
for(const p of files)writeFileSync(resolve(stage,"tree",p),next.get(p)!);
for(const p of files)assert.equal(sha(readFileSync(resolve(root,p),"utf8")),meta.bases[p],"live source drift");
console.log(JSON.stringify({stage,files:files.map(path=>({path,pre:meta.bases[path],post:sha(readFileSync(resolve(stage,"tree",path),"utf8"))})),ready:false}));
