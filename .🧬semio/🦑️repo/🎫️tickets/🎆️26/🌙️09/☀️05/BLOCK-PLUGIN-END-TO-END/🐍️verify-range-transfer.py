"""🧪️ Rebind the live host to its changed kernel using pinned original dependencies."""
import json, os, subprocess, tempfile
from pathlib import Path
root=Path.cwd();build=Path(os.environ.get("SEMIO_PORTABLE_RUST_BUILD","/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane/b/debug/build")); fp=build/"semio-plugin-actor-host/46ef257420973a34/fingerprint/lib-semio_plugin_actor_host.json"
index={}
for f in build.glob("*/*/fingerprint/lib-*.json"):
 stamp=f.with_suffix("")
 if stamp.is_file():
  try:index[int.from_bytes(bytes.fromhex(stamp.read_text()),"little")]=f
  except ValueError:pass
seen={}; order=[]
def visit(f):
 if f in seen:return seen[f][2]
 meta=json.loads(f.read_text()); deps=[]
 for _,alias,_,identity in meta["deps"]:
  if alias=="build_script_build":continue
  dep=index.get(identity)
  if dep is None:raise RuntimeError(f"missing {alias} {identity}")
  deps.append((alias,dep))
 dirty=[visit(d) for _,d in deps]; rebuild=("semio-framework-kernel" in f.parts or "semio-framework-manifest-actions" in f.parts) or any(dirty);seen[f]=(meta,deps,rebuild)
 if rebuild:order.append(f)
 return rebuild
visit(fp);print("Rebinding",len(order),"crates",flush=True)
def cached(f):
 alias=f.name.removeprefix("lib-").removesuffix(".json");lane=f.parent.parent
 return next(a for a in (lane/"out").glob(f"lib{alias}-{lane.name}.*") if a.suffix in {".rlib",".dylib",".so",".dll"})
def source(f):
 alias=f.name.removeprefix("lib-").removesuffix(".json");lane=f.parent.parent
 first=(lane/"out"/f"{alias}-{lane.name}.d").read_text().splitlines()[0].split(": ",1)[1].split(" ",1)[0]
 return root/first.split("/scratchpad/f/",1)[1]
generated=Path(__file__).parent/"🗑️generated";generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="range-host-",dir=generated) as t:
 out=Path(t);deps=out/"deps";deps.mkdir()
 for a in build.glob("*/*/out/*"):
  if a.suffix in {".rlib",".rmeta",".dylib",".so",".dll",".a"}:
   link=deps/a.name
   if not link.exists():link.symlink_to(a)
 rebuilt={}
 for f in order:
  meta,dependencies,_=seen[f];name=f.name.removeprefix("lib-").removesuffix(".json");lane=f.parent.parent;target=out/f"lib{name}-{lane.name}.rlib"
  args=["rustc","--edition=2021","--crate-name",name,"--crate-type=rlib",str(source(f)),"-L",f"dependency={deps}","-L",f"dependency={out}","-C",f"metadata=range_{lane.name}"]
  for feature in json.loads(meta["features"]):args += ["--cfg",f'feature="{feature}"']
  for alias,dep in dependencies:
   artifact=rebuilt.get(dep) or cached(dep);args += ["--extern",f"{alias}={artifact}"]
   if dep not in rebuilt and artifact.with_suffix(".rmeta").is_file():args += ["--extern",f"{alias}={artifact.with_suffix('.rmeta')}"]
  print("compile",name,flush=True);subprocess.run([*args,"-o",str(target)],check=True);rebuilt[f]=target
 print("Live retained request host compiled against the changed kernel")

 harness=out/"range-test.rs"
 hostfp=fp
 def dep(alias):
  f=next(d for a,d in seen[hostfp][1] if a==alias)
  return rebuilt.get(f) or cached(f)
 allocator=build/"semio-framework-value-testing-allocator/dc30adcd81f8eed5/fingerprint/lib-semio_framework_value_testing_allocator.json"
 actual=root/"✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/📤️brep-source/range-transfer.rs"
 code=r'''extern crate self as semio_plugin;
use semio_framework_value_testing_allocator as _;
pub mod host { pub use semio_plugin_actor_host::*; }
#[path="ACTUAL"] mod range;
#[path="PLAN"] mod plan;
use range::{RangeTransfer,CurrentByteRangeRequest};
use host::{Host,requests::RequestRegistry};
use semio_framework::kernel::Effect;
use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation,RetainedCloneGrant};
const G:RetainedCloneGrant=RetainedCloneGrant{maximum_items:100000,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};
fn input()->Option<CurrentByteRangeRequest>{Some(CurrentByteRangeRequest{operation:42,generation:7,revision:[3;32],url:format!("semio-blob:{}:801336b","a".repeat(64)),offset:12,length:20})}
#[test]
fn custody_completes_and_cancels_queued_and_inflight() {
 for mode in 0..5 {
  let registry=RequestRegistry::new(); let host=Host::new(registry.for_instance(7)); let mut transfer=RangeTransfer::default(); let mut request=input();
  if mode==3 { request.as_mut().unwrap().length=65536; }
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(91),Generation(1),G,semio_framework_job::logical_now_us,u64::MAX,100000);
  assert!(caller.turn(G,|cx|transfer.send(&host,&mut request,cx)).unwrap());
  assert_eq!(registry.current_range_pending_instance(semio_framework::kernel::RequestId(1)),Some(7));
  let drained=if mode!=1 {Some(registry.drain())} else {None};
  let req=drained.as_ref().map(|effects|match effects.as_slice(){[Effect::CurrentByteRange{req,operation,generation,revision,offset,length,..}]=>{assert_eq!((*operation,*generation,*revision,*offset,*length),(42,7,[3;32],12,if mode==3 {65536} else {20}));*req},_=>panic!("one range")});
  if mode==4 {
   let id=req.unwrap(); let mut result=Some(Err(semio_framework::Fault::from("range-denied")));
   assert!(registry.resolve_document_original(id,&mut result)); registry.release_document_original(id);
   assert!((0..32).any(|_|caller.turn(G,|cx|transfer.settle(cx)).unwrap()));
   let fault=caller.turn(G,|cx|transfer.take_fault(cx)).unwrap().expect("fault transferred"); assert!(format!("{:?}",fault).contains("range-denied"));
  }
  if mode==0 || mode==3 {
   let n=if mode==3 {65536} else {20}; let id=req.unwrap(); let mut result=Some(Ok(vec![7;n]));
   assert!(registry.resolve_document_original(id,&mut result)); registry.release_document_original(id);
   assert!((0..32).any(|_|caller.turn(G,|cx|transfer.settle(cx)).unwrap())); assert_eq!(transfer.reply().unwrap().unwrap(),vec![7;n]);
  }
  println!("close mode {} demand {:?}",mode,transfer.close_demand(1<<20)); assert!((0..64).any(|i|caller.retirement_turn(G,|cx|{ if i<5 { let d=transfer.close_demand(1<<20)?; println!("step {} demand {:?} pending {:?} admits {} fuel {}",i,d,registry.original_pending_instance(semio_framework::kernel::RequestId(1)),cx.retained_work_can_enter(d),cx.fuel_remaining()); } transfer.close(&host,cx)}).unwrap()), "mode {}",mode);
  assert_eq!(registry.current_range_pending_instance(semio_framework::kernel::RequestId(1)),None);
  let effects=if let Some(effects)=drained {effects} else {registry.drain()};
  let [Effect::CurrentByteRange{req,..}]=effects.as_slice() else {panic!("one range")};
  if mode!=0 && mode!=3 && mode!=4 { let mut late=Some(Ok(vec![9;20])); assert!(!registry.resolve_document_original(*req,&mut late)); assert!(late.is_some()); }
  caller.retire(G);
 }
}
#[test]
fn retained_plan_settles_and_retires_each_output() {
 let url=format!("semio-blob:{}:801336b","a".repeat(64));
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(94),Generation(1),G,semio_framework_job::logical_now_us,u64::MAX,100000);
 caller.birth_returns(G); let mut decoder=caller.receipted_decoder(G); caller.audit_heap();
 let mut plan=plan::RetainedPlan::default(); let mut output=None;
 for _ in 0..256 { if let Some(value)=caller.turn_with_decoder(G,&mut decoder,|cx|{let demand=plan.work_demand(&url,&(12..52),&[3;32],"Panel")?;assert!(cx.retained_work_can_enter(demand));plan.step(&url,12..52,[3;32],"Panel",cx)}).unwrap(){output=Some(value);break} }
 let output=output.expect("plan settled"); let [Effect::DownloadMediaExport{filename,mime_type,data,encoding}]=output.as_slice() else {panic!("one plan")};
 assert_eq!(filename,"Panel.sbrep"); assert_eq!(mime_type,"application/octet-stream"); assert_eq!(encoding.as_deref(),Some("retained-byte-range-v1"));
 assert_eq!(data,&format!(r#"{{"version":1,"revision":"{}","url":"{}","offset":"12","length":"40"}}"#,"03".repeat(32),url));
 assert!((0..256).any(|_| caller.retirement_turn_with_decoder(G,&mut decoder,|cx|plan.close(cx)).unwrap()));
 assert!(plan.empty());
 let mut closing=semio_framework_value::retirement::controlled::ControlledRetirement::retain(output);
 for _ in 0..256 { if closing.terminal_is_empty(){break} caller.retirement_turn(G,|cx|{let body=cx.retained_grant().maximum_copy_bytes;let demand=closing.selected_demand(body)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|closing.step(body,effect))?;Ok(())}).unwrap(); }
 assert!(closing.terminal_is_empty()); caller.close_decoder(&mut decoder,G); caller.retire(G);
}

#[test]
fn retained_plan_cancels_mid_construction_with_paid_close() {
 let url=format!("semio-blob:{}:801336b","a".repeat(64));
 for turns in [1,3,5] {
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(95),Generation(1),G,semio_framework_job::logical_now_us,u64::MAX,100000);
  caller.birth_returns(G); let mut decoder=caller.receipted_decoder(G); caller.audit_heap();
  let mut plan=plan::RetainedPlan::default();
  for _ in 0..turns { assert!(caller.turn_with_decoder(G,&mut decoder,|cx|{let demand=plan.work_demand(&url,&(12..52),&[3;32],"Panel")?;assert!(cx.retained_work_can_enter(demand));plan.step(&url,12..52,[3;32],"Panel",cx)}).unwrap().is_none()); }
  assert!((0..256).any(|_| caller.retirement_turn_with_decoder(G,&mut decoder,|cx|plan.close(cx)).unwrap()));
  assert!(plan.empty()); caller.close_decoder(&mut decoder,G); caller.retire(G);
 }
}

#[test]
fn refusal_preserves_request_and_stops_after_bounded_paid_retries() {
 let registry=RequestRegistry::new(); let host=Host::new(registry.for_instance(7)); let _close=registry.begin_cancel_instance(7);
 let mut transfer=RangeTransfer::default(); let mut request=input(); let before=request.as_ref().unwrap().url.clone();
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(92),Generation(1),G,semio_framework_job::logical_now_us,u64::MAX,100000);
 for _ in 0..63 { assert!(!caller.turn(G,|cx|transfer.send(&host,&mut request,cx)).unwrap()); assert_eq!(request.as_ref().unwrap().url,before); }
 assert!(caller.turn(G,|cx|transfer.send(&host,&mut request,cx)).is_err());
 assert_eq!(request.as_ref().unwrap().url,before); assert!(transfer.is_idle()); assert!(registry.drain().is_empty()); caller.retire(G);
}
'''.replace("ACTUAL",str(actual)).replace("PLAN",str(actual.parent / "retained-plan.rs"))
 harness.write_text(code)
 binary=out/"range-test"
 cmd=["rustc","--edition=2021","--test",str(harness),"-L",f"dependency={deps}","-L",f"dependency={out}","--extern",f"semio_plugin_actor_host={rebuilt[fp]}","--extern",f"semio_framework={dep('semio_framework')}","--extern",f"semio_framework_job={dep('semio_framework_job')}","--extern",f"semio_framework_value={dep('semio_framework_value')}","--extern",f"semio_framework_value_testing_allocator={cached(allocator)}","-o",str(binary)]
 json_fp=build/"serde_json/762d0aeb02e5f2c1/fingerprint/lib-serde_json.json"
 json_artifact=cached(json_fp)
 cmd += ["--extern",f"serde_json={json_artifact}"]
 if json_artifact.with_suffix(".rmeta").is_file(): cmd += ["--extern",f"serde_json={json_artifact.with_suffix(chr(46)+chr(114)+chr(109)+chr(101)+chr(116)+chr(97))}"]
 for alias, artifact in [("semio_framework_job",dep("semio_framework_job")),("semio_framework_value",dep("semio_framework_value")),("semio_framework_value_testing_allocator",cached(allocator))]:
  if artifact.with_suffix(".rmeta").is_file(): cmd += ["--extern",f"{alias}={artifact.with_suffix(chr(46)+chr(114)+chr(109)+chr(101)+chr(116)+chr(97))}"]
 subprocess.run(cmd,check=True)
 subprocess.run([str(binary),"--nocapture"],check=True)

 hub=root/"✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep"
 hubtext=(hub/"🦀️.rs").read_text()
 locator=hubtext[hubtext.index("/// 📎️ The glTF extension"):hubtext.index("/// 📥️ Borrows and validates")]
 editor=root/"✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/📤️brep-source"
 editor_text=(editor/"🦀️.rs").read_text()
 probe=editor_text[editor_text.index("enum SourceProbe {"):editor_text.index("fn inline_probe(")]
 bexport=editor_text[editor_text.index("#[derive(Default)]\npub struct BrepExport"):editor_text.index("#[cfg(test)]\nfn retained_publication(")]
 code="""#![allow(dead_code)]
extern crate self as semio_plugin;
extern crate self as semio_s_plugin_block_hubs;
pub mod host { pub use semio_plugin_actor_host::*; }
pub mod reactor { pub fn host_for_instance(instance:u32)->crate::host::Host { crate::host::Host::new(crate::host::requests::RequestRegistry::new().for_instance(instance)) } }
#[derive(Debug,PartialEq,Eq)] pub enum Refusal { Encoding }
const MAX_SOURCE_PACK_BYTES: usize = 4 * 1024 * 1024;
mod carrier { pub const MAX_SOURCE_ID_BYTES: usize = 1024; }
const SOURCE_CARRIER_HEADER_BYTES: usize = 13;
use semio_s_artifact_stdio_semio_brep_schema::carrier::SourceCarrierHeader;
fn parse_source_header(bytes:&[u8],length:usize)->Result<SourceCarrierHeader,Refusal>{semio_s_artifact_stdio_semio_brep_schema::carrier::parse_source_header(bytes,length).map_err(|_|Refusal::Encoding)}
""" + "#[path = " + json.dumps(str(editor/"🧭️target/🦀️.rs"),ensure_ascii=False) + "] mod target; use target::{Resolution,Scan,Source,Target};\n" + locator + "\npub mod brep { pub use crate::SourceCarrierLocator; }\n" + probe + "\n#[path = " + json.dumps(str(editor/"📖️retained.rs"),ensure_ascii=False) + "] mod retained; use retained::{FoundSource,RetainedRead};\n#[path = " + json.dumps(str(editor/"retained-plan.rs"),ensure_ascii=False) + "] mod retained_plan;\n" + """
use semio_framework::{Fault,kernel::Effect};
struct Representation { id:String, mesh_url:Option<String> }
struct Block3dSnapshot { representations:Vec<Representation> }
enum Publication { Inline(Vec<Effect>), Refused(String) }
fn inline_probe(_: &mut Option<SourceProbe>,_:Option<&str>)->Source { Source::Absent }
fn with_source<T>(_:Option<&str>,_:impl FnOnce(&[u8],&str)->T)->Result<Option<T>,()> { Ok(None) }
fn file_stem(name:&str)->String { name.to_owned() }
fn publication(_:String,_:&str,_:&[u8],_:Option<String>)->Result<Publication,Fault> { Ok(Publication::Refused(String::new())) }
fn refusal(_:Resolution,_:Target<'_>,_:&str)->Publication { Publication::Refused(String::new()) }
""" + bexport

 mesh=build/"semio-framework-mesh-engine/02d8ab9031c78d4a/fingerprint/lib-semio_framework_mesh_engine.json"
 schema=next((build/"semio-s-artifact-stdio-semio-brep-schema").glob("*/fingerprint/lib*.json"))
 replication=build/"semio-framework-replication-mutation/42490ed8fbf97c32/fingerprint/lib-semio_framework_replication_mutation.json"
 cmd=["rustc","--edition=2021","--crate-type=lib","--crate-name","actual_retained_reader","-","-L",f"dependency={deps}","-L",f"dependency={out}","--extern",f"semio_plugin_actor_host={rebuilt[fp]}","--extern",f"semio_framework={dep('semio_framework')}"]
 for alias,artifact in [("semio_framework_job",dep("semio_framework_job")),("semio_framework_value",dep("semio_framework_value")),("semio_framework_mesh_engine",cached(mesh)),("semio_s_artifact_stdio_semio_brep_schema",cached(schema)),("semio_framework_replication_mutation",cached(replication))]:
  cmd += ["--extern",f"{alias}={artifact}"]
  if artifact.with_suffix(".rmeta").is_file():cmd += ["--extern",f"{alias}={artifact.with_suffix('.rmeta')}"]
 subprocess.run([*cmd,"-o",str(out/"libreader.rlib")],input=code,text=True,check=True)
 print("Actual retained reader, source probe and BrepExport compiled against live host; snapshot, inline export and reactor accessor are compile-only shims")
