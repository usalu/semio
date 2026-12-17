import {dirname,join,resolve} from "node:path";import {fileURLToPath} from "node:url";import {strict as assert} from "node:assert";import {SaxesParser} from "saxes";
const ticket=dirname(fileURLToPath(import.meta.url)),lane=resolve(".cache/b/r/m/u/l/qf3ff80/prototype/build"),out=join(ticket,"🗑️generated"),value=join(lane,"semio-framework-value/d996307c3852263a/out/libsemio_framework_value-d996307c3852263a");
let raw=Buffer.from(Array.from({length:5000},(_,i)=>(i*31+17)%256)),uri="data:image/png;base64,"+raw.toString("base64"),xml='<svg title="🐈"><image href="'+uri+'"/></svg>',observed;
let parser=new SaxesParser({xmlns:true});parser.on("opentag",tag=>{if(tag.local==="image")observed=tag.attributes.href.value});parser.write(xml).close();assert.equal(observed,uri);assert.deepEqual(Buffer.from(observed.split(",")[1],"base64"),raw);
await Bun.write(join(ticket,"xml-paged-literal-uri-fixture.json"),JSON.stringify({schema:"semio.xml.literal-png-uri.v1",source:xml,range:[Buffer.byteLength(xml.slice(0,xml.indexOf(uri))),Buffer.byteLength(xml.slice(0,xml.indexOf(uri)))+uri.length],decoded:[...raw],entityPolicy:"reject"},null,2)+"\n");
let codec=await Bun.file("🧰️framework/🔨️modules/🚪️io/🔤️base64/🦀️.rs").text(),quad=codec.slice(codec.indexOf("fn sextet("),codec.indexOf("\nfn decode_bytes("));
const test=`extern crate self as semio_framework_io_base64;
#[derive(Clone,Debug,PartialEq,Eq)] pub enum Base64Error{InvalidByte{index:usize,byte:u8},InvalidPadding,NonCanonicalTrailingBits}
${quad}
#[path=${JSON.stringify(join(ticket,"xml-paged-attribute-byte-cursor.rs"))}]mod cursor;
#[path=${JSON.stringify(join(ticket,"paged-png-data-uri-reader.rs"))}]mod reader;
#[path=${JSON.stringify(join(ticket,"xml-paged-png-consumer.rs"))}]mod consumer;
#[path=${JSON.stringify(join(ticket,"xml-paged-png-source-binding.rs"))}]mod bound;
#[path=${JSON.stringify(join(ticket,"svg-image-key-builder.rs"))}]mod keys;
use semio_framework_value::{RetainedCloneGrant,PagedList};use semio_framework_job::OriginalRetirementPump;
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:32768,maximum_release_bytes:1<<20,maximum_depth:64}}
#[test]fn paid_multi_page_xml_attribute_to_png_uri(){
 let source=${JSON.stringify(xml)};let uri=${JSON.stringify(uri)};let expected:&[u8]=&[${[...raw]}];let start=source.find(uri).unwrap();let end=start+uri.len();
 let pages=PagedList::<String,{usize::MAX}>::try_from_iter(source.chars().collect::<Vec<_>>().chunks(37).map(|p|p.iter().collect())).unwrap();let mut scan=cursor::LiteralAttributeCursor::new(&pages,source.len(),start,end).unwrap();assert!(cursor::LiteralAttributeCursor::new(&pages,source.len(),end,start).is_err());assert!(cursor::LiteralAttributeCursor::new(&pages,source.len(),0,source.len()+1).is_err());
 let mut decoder=reader::PagedPngDataUriReader::new(uri.len(),expected.len()).unwrap();
 let mut zero=grant();zero.maximum_items=0;let mut turn=OriginalRetirementPump::new().turn(4096,u64::MAX,||Some(0),zero).unwrap();let (t,_)=turn.with_effect(|e|scan.step(e)).unwrap().unwrap();let (_,receipt)=t.result.unwrap();assert_eq!(receipt.copied_items,0);
 let mut actual=Vec::new();loop{match decoder.demand().unwrap(){reader::Demand::Read(_)=>loop{let mut pump=OriginalRetirementPump::new().turn(4096,u64::MAX,||Some(0),grant()).unwrap();let(t,_)=pump.with_effect(|e|scan.step(e)).unwrap().unwrap();let(turn,_p)=t.result.unwrap();match turn{cursor::AttributeTurn::Advanced=>{},cursor::AttributeTurn::Byte(b)=>{decoder.accept_byte(b).unwrap();break},cursor::AttributeTurn::Complete=>panic!("early end")}},reader::Demand::Write(b)=>{actual.push(b);decoder.accept_write().unwrap()},reader::Demand::Complete=>break}}assert_eq!(actual,expected);
 let mut pump=OriginalRetirementPump::new().turn(4096,u64::MAX,||Some(0),grant()).unwrap();let(t,_)=pump.with_effect(|e|scan.step(e)).unwrap().unwrap();assert_eq!(t.result.unwrap().0,cursor::AttributeTurn::Complete);
}
#[test]fn entities_are_explicitly_refused(){let source="x&amp;y";let pages=PagedList::<String,{usize::MAX}>::try_from_iter(["x&".to_string(),"amp;y".to_string()]).unwrap();let mut scan=cursor::LiteralAttributeCursor::new(&pages,source.len(),0,source.len()).unwrap();let mut pump=OriginalRetirementPump::new().turn(4096,u64::MAX,||Some(0),grant()).unwrap();let(t,_)=pump.with_effect(|e|scan.step(e)).unwrap().unwrap();t.result.unwrap();let mut pump=OriginalRetirementPump::new().turn(4096,u64::MAX,||Some(0),grant()).unwrap();let(t,_)=pump.with_effect(|e|scan.step(e)).unwrap().unwrap();assert!(t.result.is_err());}
#[test]fn paid_page_sink_rollover_and_partial_cancellation(){
 use semio_framework_value::paged::PagedBytes;
 let source=${JSON.stringify(xml)};let uri=${JSON.stringify(uri)};let expected:&[u8]=&[${[...raw]}];let start=source.find(uri).unwrap();
 let pages=PagedList::<String,{usize::MAX}>::try_from_iter(source.chars().collect::<Vec<_>>().chunks(37).map(|p|p.iter().collect())).unwrap();
 for cut in [Some(2000usize),None]{
  let mut output=PagedBytes::<{usize::MAX}>::default();let mut consumer=consumer::XmlPagedPngConsumer::new(&pages,source.len(),start,start+uri.len(),expected.len(),&mut output).unwrap();let mut turns=0;
  loop{if cut.is_some_and(|n|turns==n){break}turns+=1;let mut pump=OriginalRetirementPump::new().turn(4096,u64::MAX,||Some(0),grant()).unwrap();let(t,_)=pump.with_effect(|e|consumer.step(e)).unwrap().unwrap();let(done,p)=t.result.unwrap();assert!(p.fits(grant()));if done{break}assert!(turns<30000)}
  drop(consumer);if cut.is_none(){assert_eq!(output.iter().collect::<Vec<_>>(),expected);assert!(output.retained_bytes().capacity()>=5000)}else{assert!(!output.is_empty());assert!(output.len()<expected.len())}
  let mut close=semio_framework_value::retirement::controlled::ControlledRetirement::retain(output);let mut steps=0;while !close.terminal_is_empty(){steps+=1;assert!(steps<10000);let demand=close.next_demand(32768).unwrap();assert!(demand.release_bytes<=1<<20);let mut pump=OriginalRetirementPump::new().turn(4096,u64::MAX,||Some(0),grant()).unwrap();let(poll,_)=pump.with_effect(|e|close.step(32768,e)).unwrap().unwrap();if let semio_framework_value::RetainedWorkPoll::Complete(turn)=poll{turn.result.unwrap();}}
 }
}

#[test]fn source_binding_rejects_foreign_turn(){
 use semio_framework_value::paged::PagedBytes;
 let source="data:image/png;base64,Zm9v";let pages=PagedList::<String,{usize::MAX}>::try_from_iter(["data:image/".into(),"png;base64,Zm9v".into()]).unwrap();let mut output=PagedBytes::<{usize::MAX}>::default();
 let mut owner=OriginalRetirementPump::new().turn(4096,u64::MAX,||Some(0),grant()).unwrap();let(t,_)=owner.with_effect(|e|bound::BoundXmlPagedPng::admit(&pages,source.len(),0,source.len(),100,&mut output,e)).unwrap().unwrap();let(mut bound,_)=t.result.unwrap().unwrap();
 let mut foreign=OriginalRetirementPump::new().turn(4096,u64::MAX,||Some(0),grant()).unwrap();let(t,_)=foreign.with_effect(|e|bound.step(e)).unwrap().unwrap();assert!(t.result.is_err());assert_eq!(bound.progress(),(0,0));
 for _ in 0..200{let(t,_)=owner.with_effect(|e|bound.step(e)).unwrap().unwrap();if t.result.unwrap().0{break}}
 assert!(bound.completed());drop(bound);assert_eq!(output.iter().collect::<Vec<_>>(),b"foo");
}

#[test]fn stable_source_builds_two_equal_asset_keys(){
 use semio_framework_value::{paged::{PagedUtf8,PagedUtf8AppendCursor},RetainedCloneStep,RetainedWorkPoll,retirement::controlled::ControlledRetirement};
 let identity="image-asset-svg.3.2";let mut turn=OriginalRetirementPump::new().turn(4096,u64::MAX,||Some(0),grant()).unwrap();let source=turn.source_turn();let mut outputs=[PagedUtf8::<{usize::MAX}>::default(),PagedUtf8::<{usize::MAX}>::default()];let mut cursors=[PagedUtf8AppendCursor::default(),PagedUtf8AppendCursor::default()];
 for index in 0..2{let mut other=OriginalRetirementPump::new().turn(4096,u64::MAX,||Some(0),grant()).unwrap();let(t,_)=other.with_effect(|e|keys::advance(source,identity,&mut cursors[index],&mut outputs[index],e)).unwrap().unwrap();assert!(t.result.is_err());for _ in 0..1000{let(t,_)=turn.with_effect(|e|keys::advance(source,identity,&mut cursors[index],&mut outputs[index],e)).unwrap().unwrap();if let RetainedCloneStep::Complete(_)=t.result.unwrap(){break}}assert!(outputs[index].eq_str(identity));cursors[index].begin_close();while !cursors[index].terminal_is_empty(){let(p,_)=turn.with_effect(|e|cursors[index].close_step(32768,e)).unwrap().unwrap();if let RetainedWorkPoll::Complete(p)=p{p.result.unwrap();}}}
 for text in outputs{let mut close=ControlledRetirement::retain(text);while !close.terminal_is_empty(){let(p,_)=turn.with_effect(|e|close.step(32768,e)).unwrap().unwrap();if let RetainedWorkPoll::Complete(p)=p{p.result.unwrap();}}}
}

`;
const f=join(out,"xml-paged-attribute-native.rs"),binary=join(out,"xml-paged-attribute-native");await Bun.write(f,test);
const dirs=[];for await(const p of new Bun.Glob("**/*.{rmeta,dylib}").scan({cwd:lane,absolute:true}))dirs.push(dirname(p));
let c=Bun.spawn([join(process.env.HOME,".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"),"--edition=2021","--test","-Awarnings",f,"-o",binary,"--extern","semio_framework_value="+value+".rmeta","--extern","semio_framework_value="+value+".rlib","--extern","semio_framework_value_control_contract="+join(lane,"semio-framework-value-control-contract/e882a62aa6332979/out/libsemio_framework_value_control_contract-0d2771a85f857b25.rmeta"),"--extern","semio_framework_value_control_contract="+join(lane,"semio-framework-value-control-contract/e882a62aa6332979/out/libsemio_framework_value_control_contract-0d2771a85f857b25.rlib"),"--extern","semio_framework_job="+join(lane,"semio-framework-job/8d50f459ec75f68e/out/libsemio_framework_job-cda6b52d203622b6.rmeta"),"--extern","semio_framework_job="+join(lane,"semio-framework-job/8d50f459ec75f68e/out/libsemio_framework_job-cda6b52d203622b6.rlib"),...[...new Set(dirs)].flatMap(d=>["-L","dependency="+d])],{stdout:"inherit",stderr:"inherit"});if(await c.exited)process.exit(1);c=Bun.spawn([binary,"--nocapture"],{stdout:"inherit",stderr:"inherit"});process.exit(await c.exited);
