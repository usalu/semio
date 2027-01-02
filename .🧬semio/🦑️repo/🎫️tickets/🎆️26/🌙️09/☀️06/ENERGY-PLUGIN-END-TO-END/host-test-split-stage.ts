import {readFileSync,existsSync} from "node:fs";import {createHash} from "node:crypto";
const pin=JSON.parse(readFileSync(new URL("./host-test-split-pin.json",import.meta.url),"utf8")) as Record<string,string>;
const prefix="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/";
const unit=prefix+"⚛️reactor/🧵️executor/🧪️tests/🔬️unit/🦀️.rs", integration=prefix+"⚛️reactor/🧵️executor/🧪️tests/🔬️public/🦀️.rs", manifest=prefix+"🌐host/📦️packages/🦀️rust/Cargo.toml";
export function build(){
 let map=new Map<string,{before:string,after:string}>();for(const [p,h] of Object.entries(pin)){let before=readFileSync(p,"utf8");if(createHash("sha256").update(before).digest("hex")!==h)throw Error("preimage drift "+p);map.set(p,{before,after:before})}
 if(existsSync(integration))throw Error("new target already exists");
 const src=map.get(unit)!;const marker="#[semio_framework_async_macros::async_test]\nasync fn detach_and_reuse_ten_times_capacity_never_accumulates_stale_ready_authority()";
 const at=src.before.indexOf(marker);if(at<0||src.before.indexOf(marker,at+1)>=0)throw Error("split boundary drift");
 const original=src.before.slice(0,at);const common="use super::*;\nuse std::cell::Cell;\nuse std::task::Poll as StdPoll;\n";
 if(!original.startsWith(common))throw Error("unit imports drift");
 let extracted=original.slice(common.length);
 const keepStart=extracted.indexOf("#[semio_framework_async_macros::async_test]\nasync fn spawn_with_id_hands_the_reserved_id_to_the_future_builder_before_it_ever_runs()");
 const keepEnd=extracted.indexOf("/// ⏹️ Finishes and frees the slot",keepStart);
 if(keepStart<0||keepEnd<0)throw Error("private helper test boundary drift");
 const keep=extracted.slice(keepStart,keepEnd);extracted=extracted.slice(0,keepStart)+extracted.slice(keepEnd);
 extracted=extracted.replaceAll("executor.run_until_idle(8)","executor.run_until_deadline(8, std::time::Instant::now() + std::time::Duration::from_millis(8))");
 const old="    for _ in 0..LOCAL_EXECUTOR_TASK_SLOTS {\n        let next = executor.spawn(async move {}).expect(\"reused fixed executor slot\");";
 const replacement="    loop {\n        let Ok(next) = executor.spawn(async move {}) else { break };";
 if(extracted.split(old).length!==2)throw Error("reuse anchor drift");extracted=extracted.replace(old,replacement);
 const headers="//! 🧪️ Public cold executor spawn, wake and cancellation laws.\nuse semio_plugin_actor_host::executor::{ColdFutureExecutor};\nuse std::{cell::{Cell, RefCell}, future::Future, pin::Pin, rc::Rc, task::{Context, Poll as StdPoll, Waker}};\n\n";
 map.set(integration,{before:"",after:headers+extracted});src.after=common+"\n"+keep+src.before.slice(at);
 const mf=map.get(manifest)!;const anchor="[[test]]\nname = \"request-registry\"";
 if(mf.before.split(anchor).length!==2)throw Error("manifest anchor drift");
 mf.after=mf.before.replace(anchor,'[[test]]\nname = \"cold-future-public\"\npath = \"../../../⚛️reactor/🧵️executor/🧪️tests/🔬️public/🦀️.rs\"\n\n'+anchor);
 return map;
}
if(import.meta.main)console.log(JSON.stringify({files:build().size}));
