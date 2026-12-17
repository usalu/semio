import {dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {mkdir} from "node:fs/promises";
import {blake3} from "@noble/hashes/blake3.js";
import unique from "lodash/uniq.js";

const ticket=dirname(fileURLToPath(import.meta.url));
const lane=resolve(".cache/b/r/m/u/l/pf4b90/debug/build");
const generated=join(ticket,"🗑️generated/performance-dec10");
const work=join(generated,"rf");
const linked=join(generated,"linked");
await mkdir(work,{recursive:true});
const lawPath=process.env.DRAW_FLOW_FIXTURE ? resolve(process.env.DRAW_FLOW_FIXTURE) : join(ticket,"draw-reserved-flow-contract.json");
const law=await Bun.file(lawPath).json();
const rosterLawPath=join(ticket,"archive-root-visit-contract.json");
const rosterLaw=await Bun.file(rosterLawPath).json();
const oracle=unique(rosterLaw.events.filter(value=>value!=="pending"));
if(JSON.stringify(oracle)!==JSON.stringify(rosterLaw.expected)) throw new Error("Independent ordered roster refused fixture");
const rosterExportProof=join(work,"export-roster.bin");
const rosterExportBytes=Buffer.alloc(6+38*oracle.length);
rosterExportBytes.write("SBR1");
rosterExportBytes.writeUInt16BE(oracle.length,4);
oracle.forEach((root,index)=>{
  const at=6+38*index;
  rosterExportBytes.fill(Number.parseInt(root,16),at,at+32);
  rosterExportBytes.writeUInt32BE(324,at+32);
  rosterExportBytes.writeUInt16BE(1,at+36);
});
await Bun.write(rosterExportProof,rosterExportBytes);
const raster=Buffer.alloc(law.width*law.height*4);
for(let sample=0;sample<raster.length/4;sample++) raster.set([sample&255,(sample>>8)&255,17,255],sample*4);
const payload=65480;
const count=Math.ceil(raster.length/payload);
const pages=[];
let next=Buffer.alloc(32);
for(let index=count-1;index>=0;index--) {
  const part=raster.subarray(index*payload,(index+1)*payload);
  const bytes=Buffer.alloc(56+part.length);
  bytes.write("SPB1");
  bytes.writeUInt32BE(index,4);
  bytes.writeUInt32BE(count,8);
  bytes.writeBigUInt64BE(BigInt(raster.length),12);
  bytes.writeUInt32BE(part.length,20);
  next.copy(bytes,24);
  part.copy(bytes,56);
  next=Buffer.from(blake3(bytes));
  pages.push(next.toString("hex"));
}
const evidence=join(work,"proof.json");
await Bun.write(evidence,JSON.stringify({pages,root:pages.at(-1)}));
const patch=await Bun.file(join(ticket,"draw-reserved-blob-editor.DRAFT.patch")).text();
const files=new Map();
for(const entry of patch.split(/^--- /m)) {
  const lines=entry.split("\n");
  if(!lines[1]?.includes("/🧬️blob/")||!lines[2]?.startsWith("@@ -0,0 ")) continue;
  const name=lines[1].slice(lines[1].lastIndexOf("/")+1);
  files.set(name,lines.slice(3).filter(line=>line.startsWith("+")).map(line=>line.slice(1)).join("\n"));
}
const packageSource=files.get("🦀️.rs")?.split("pub mod draw_original_png")[0];
if(files.size!==12||!packageSource) throw new Error("Missing exact staged blob package");
if(process.env.DRAW_FLOW_CURRENT_CURSOR==="1") files.set("cursor.rs",await Bun.file(join(ticket,"draw-spb1-owned-cursor.rs")).text());
if(process.env.DRAW_FLOW_CURRENT_COPY==="1") files.set("buffer.rs",await Bun.file(join(ticket,"draw-spb1-host-copy.rs")).text());
const phaseProbe="\nimpl DrawBlobFlow { pub fn fixture_phase(&self) -> usize { self.phase as usize } }\n";
for(const [name,bytes] of files) {
  await Bun.write(join(work,name),name==="🦀️.rs"?packageSource:name==="blob_flow.rs"?bytes+phaseProbe:bytes);
}
const caller=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/🦀️.rs");
const callerSource=(await Bun.file(caller).text()).split("\nthread_local!{static UI_ARENA")[0].replace("OriginalJobFixtureCaller,","");
const fixtureSource=callerSource.replace(/include_str!\("([^"]+)"\)/g,(_,name)=>"include_str!("+JSON.stringify(join(dirname(caller),name))+")");
await Bun.write(join(work,"caller.rs"),fixtureSource.replace("use semio_framework_job::{","use crate::native_caller::OriginalJobFixtureCaller;\nuse semio_framework_job::{"));
const framework=resolve("🧰️framework/🔨️modules");
const actual=[
  ["requested","⏱️trace/🧮️memory/🧪️testing/📥️requests/🦀️.rs"],
  ["allocator","🌱️value/🧪️testing/💾️allocator/🦀️.rs"],
  ["bank","🌱️value/🧪️testing/📥️admission/🎟️effect/🦀️.rs"],

].map(([name,path])=>"#[path = "+JSON.stringify(join(framework,path))+"] mod "+name+";");
const nativePath=join(framework,"🧵️job/⏱️context/🧪️testing/🎟️caller/🦀️.rs");
const nativeText=await Bun.file(nativePath).text();
const adoptEventStock=";if let Some(issued)=semio_framework_job_context::testkit::take_issued_event_stock(self.clock_binding){self.stock=issued}";
if(!nativeText.includes(adoptEventStock)) throw new Error("Missing test-only initiating event adapter");
await Bun.write(join(work,"native_caller.rs"),nativeText.replace(adoptEventStock,""));
const source=[
  "extern crate self as semio_plugin;",
  ...actual,
  "#[path = "+JSON.stringify(join(work,"native_caller.rs"))+"] mod native_caller;",
  "extern crate self as semio_framework_trace_memory_testing; pub use requested::{RequestedAllocator,observe_backing};",
  "extern crate self as semio_framework_value_testing_allocator; pub use allocator::observe_retirement_allocations;",
  "extern crate self as semio_framework_value_testing_effect_bank; pub use bank::{EffectBank,Wallet,demand_grant};",
  "pub use semio_framework_job as __job;",
  "pub use semio_framework_value as __value;",
  "pub mod reserved_blob_pages { pub use semio_plugin_original_job_ownership::reserved_blob_pages::{exchange,guard,reply}; pub use semio_plugin_actor_host::requests::SharedRequestReceiver; pub type ReservedBlobPageExchange=exchange::PageExchange<SharedRequestReceiver>; }",
  "#[path = "+JSON.stringify(join(work,"caller.rs"))+"] mod fixture;",
  ...(process.env.DRAW_FLOW_ROSTER_ONLY==="1" ? [] : [
    "#[path = "+JSON.stringify(join(work,"🦀️.rs"))+"] mod blob;",
    await Bun.file(join(ticket,"draw-reserved-flow-native.rs")).text(),
  ]),
  ...[["archive_root_index","archive-root-index.rs"],["archive_root_visit","archive-root-visit.rs"],["archive_export_roster","archive-export-roster-native.rs"],["archive_export_owner","archive-export-owner.rs"],["root_visitor_test","archive-root-visit-native.rs"]].map(
    ([name,path])=>"#[path = "+JSON.stringify(join(ticket,path))+"] mod "+name+";",
  ),
].join("\n");
const dirs=new Set([linked]);
const artifacts=new Map();
for await(const path of new Bun.Glob("**/*.{rlib,rmeta,dylib}").scan({cwd:lane,absolute:true})){
  dirs.add(dirname(path));
  artifacts.set(path.split("/").at(-1),path);
}
const dependencies={
  semio_framework:"e35f7ebee020c378",
  semio_framework_job:"0e179a6c0c01debf",
  semio_framework_value:"8521061f396ea96a",
  semio_framework_pixels:"3be7a702161bfb26",
  semio_framework_hash:"47ee9631cd85838c",
  semio_framework_value_control_contract:"e11d2030e427916c",
  semio_framework_value_persistent:"da3a69027cfb85c4",
  semio_framework_job_context:"c7cfdb48f3be565d",
  semio_framework_job_native_turn:"c525d04d28417601",
  semio_framework_value_retained_clone:"faa26965cfbedd14",
  semio_framework_trace:"8cb72022ab0d0bae",
  semio_framework_async:"55d45d6432ec03f2",
  serde:"a902e48b691d4d54",
  serde_json:"f02f1cc8e28e2438",
};
const args=Object.entries(dependencies).flatMap(([name, hash])=>{
  const file=artifacts.get("lib"+name+"-"+hash+".rlib");
  if(!file) throw new Error("Missing "+name);
  const metadata=artifacts.get("lib"+name+"-"+hash+".rmeta");
  return [...(metadata?["--extern",name+"="+metadata]:[]),"--extern",name+"="+file];
});
for(const crate of ["semio_plugin_original_job_ownership","semio_plugin_actor_host","semio_s_artifact_draw_drawing_model"]){
  const file=join(linked,"lib"+crate+".rlib");
  if(!await Bun.file(file).exists()) throw new Error("Missing current "+crate);
  args.push("--extern",crate+"="+file);
}
const version=Bun.spawnSync(["rustup","which","--toolchain","nightly-2026-07-20","rustc"]);
if(version.exitCode!==0) throw new Error(new TextDecoder().decode(version.stderr));
const rustc=new TextDecoder().decode(version.stdout).trim();
const output=join(work,"test");
const compile=Bun.spawn([rustc,"--edition=2021","--test","-Awarnings","-","-o",output,...args,...[...dirs].flatMap(dir=>["-L","dependency="+dir])],{
  env:{...process.env,DRAW_FLOW_LAW:lawPath,DRAW_FLOW_EVIDENCE:evidence,DRAW_ARCHIVE_ROOT_LAW:rosterLawPath,DRAW_ARCHIVE_EXPORT_PROOF:rosterExportProof},stdin:"pipe",stdout:"inherit",stderr:"inherit",
});
compile.stdin.write(source);
compile.stdin.end();
if(await compile.exited!==0) process.exit(1);
process.exit(await Bun.spawn([output,"--nocapture",...(process.argv.length>2?process.argv.slice(2):["real_"])],{stdout:"inherit",stderr:"inherit"}).exited);
