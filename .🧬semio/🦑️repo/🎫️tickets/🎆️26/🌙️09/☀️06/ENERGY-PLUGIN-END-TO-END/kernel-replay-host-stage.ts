import {readFileSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/";
const files={lock:"Cargo.lock",host:base+"🔧️host-plumbing/🦀️.rs",hostManifest:base+"🔧️host-plumbing/📦️packages/🦀️rust/Cargo.toml",protocol:base+"📡️kernel-protocol/🦀️.rs",protocolManifest:base+"📡️kernel-protocol/📦️packages/🦀️rust/Cargo.toml",replay:base+"📡️kernel-protocol/📥️lifted/📬️kernel-replay-client/🦀️.rs"};
const pins={lock:"11071ebad575d34a6dae3e6b12d915f7326205eb8f4589aba5591e0d436bfdca",host:"db5af0da6d2403e683d3ded5843e8d762cdd56740bb2ea4fb1d824851faf6e0a",hostManifest:"cf7c209c9b5bfea7f7d8edd2f8f29528b03b370b12222caca09e0dc1e5103d93",protocol:"af47edef1bfe1f7cd88ec3afcf6cd8f2cac97a24e7d4382d8b6a2538924f5bb8",protocolManifest:"1779780cfc5f48c3dd465e9a5b86f20b525226fec11581d37699bcd1dba2114a",replay:"2d157d72688deeb2dbe63bc27461ee58cea20ce75031f5b93352e08b36c59df8"};
type Key=keyof typeof files;
const hash=(s:string)=>createHash("sha256").update(s).digest("hex");
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor drift: "+a);return s.replace(a,b)};
export function build(){
 const m=new Map<string,{before:string,after:string}>(); for(const key of Object.keys(files) as Key[]){const path=files[key],before=readFileSync(path,"utf8"); if(hash(before)!==pins[key])throw Error("preimage drift: "+path);m.set(path,{before,after:before})}
 const edit=(key:Key,f:(s:string)=>string)=>{const entry=m.get(files[key])!;entry.after=f(entry.after)};
 edit("host",s=>s+"\n#[cfg(not(target_arch = \"wasm32\"))]\n#[path = \"../📡️kernel-protocol/📥️lifted/📬️kernel-replay-client/🦀️.rs\"]\npub mod replay_vocabulary;\n");
 edit("protocol",s=>replace(s,"#[path = \"📥️lifted/📬️kernel-replay-client/🦀️.rs\"]\nmod replay_vocabulary;\npub use replay_vocabulary::*;","pub use semio_renderer_wgpu_host_plumbing::replay_vocabulary::*;"));
 edit("replay",s=>replace(s,"use super::*;",`use semio_framework::kernel::{Effect, JobPlacement, TurnResult};
use semio_framework_actor::{ActorId, JobOperation, JobReplayRecordHeader, JobReplayRequest, JobReplayRoute, JobTurn, Lane, JOB_PROGRESS_ACTIVE_CAPACITY};
use semio_renderer_wgpu_contracts::ProgramFault;
use semio_os_kernel as protocol;
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::task::Waker;
use ui_contract::{SurfaceId, UiDocumentLease, UiFixedList, UI_DOCUMENT_LEASE_SLOTS};`));
 edit("hostManifest",s=>replace(s,"[target.\x27cfg(not(target_arch = \"wasm32\"))\x27.dependencies]\n","[target.\x27cfg(not(target_arch = \"wasm32\"))\x27.dependencies]\nsemio-framework = { path = \"../../../../../../../../../../📦️packages/🦀️rust\" }\nsemio-framework-async-slots = { workspace = true }\nsemio-os-kernel = { path = \"../../../../../../../../📦️packages/🦀️rust\" }\nui_contract = { path = \"../../../../../../../../../../🔨️modules/🖱️ui/🧬️contract/📦️packages/🦀️rust\", package = \"semio-ui-contract\" }\n"));
 edit("protocolManifest",s=>replace(s,"testkit = [\"semio-renderer-wgpu-contracts/testkit\", \"semio-plugin-host/native-range-testkit\"]","testkit = [\"semio-renderer-wgpu-contracts/testkit\", \"semio-plugin-host/native-range-testkit\", \"semio-renderer-wgpu-host-plumbing/testkit\"]"));
 edit("lock",s=>{const start=s.indexOf("name = \"semio-renderer-wgpu-host-plumbing\""),end=s.indexOf("\n[[package]]",start);if(start<0||end<0)throw Error("lock row");let row=s.slice(start,end);row=replace(row," \"semio-framework-actor\",\n"," \"semio-framework\",\n \"semio-framework-actor\",\n");row=replace(row," \"semio-framework-async\",\n"," \"semio-framework-async\",\n \"semio-framework-async-slots\",\n");row=replace(row," \"semio-os-infinite-world-scene\",\n"," \"semio-os-infinite-world-scene\",\n \"semio-os-kernel\",\n");row=replace(row," \"semio-ui-render\",\n"," \"semio-ui-contract\",\n \"semio-ui-render\",\n");return s.slice(0,start)+row+s.slice(end)});
 return m;
}
if(import.meta.main){const m=build(); console.log(JSON.stringify([...m].map(([path,x])=>({path,before:hash(x.before),after:hash(x.after)})),null,2));if(process.argv.includes("--apply")){for(const [path,x] of m)if(hash(readFileSync(path,"utf8"))!==hash(x.before))throw Error("changed before apply: "+path);for(const [path,x] of m)writeFileSync(path,x.after)}}
