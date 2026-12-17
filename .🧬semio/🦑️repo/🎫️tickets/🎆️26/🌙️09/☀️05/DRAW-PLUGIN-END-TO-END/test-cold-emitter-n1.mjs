import {dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {mkdir} from "node:fs/promises";
import {createHash} from "node:crypto";
const t=dirname(fileURLToPath(import.meta.url)),lane=join(t,"🗑️generated/n1/debug/build"),work=join(t,"🗑️generated/cold-emitter-n1");
await mkdir(work,{recursive:true});
const stage=Bun.spawnSync(["repo","tools","exec","--light","python","--",join(t,"stage-cold-fault-fixture.py")],{stdout:"inherit",stderr:"inherit"});if(stage.exitCode)process.exit(stage.exitCode);
const caller=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/🦀️.rs");
let src=(await Bun.file(caller).text()).split("\nthread_local!{static UI_ARENA")[0].replace("OriginalJobFixtureCaller,","");
src=src.replace(/include_str!\("([^"]+)"\)/g,(_,name)=>"include_str!("+JSON.stringify(join(dirname(caller),name))+")");
await Bun.write(join(work,"caller.rs"),src.replace("use semio_framework_job::{","use crate::native_caller::OriginalJobFixtureCaller;\nuse semio_framework_job::{"));
const framework=resolve("🧰️framework/🔨️modules");
const nativePath=join(framework,"🧵️job/⏱️context/🧪️testing/🎟️caller/🦀️.rs");
let native=await Bun.file(nativePath).text();
native=native.replace(";if let Some(issued)=semio_framework_job_context::testkit::take_issued_event_stock(self.clock_binding){self.stock=issued}","");
await Bun.write(join(work,"native_caller.rs"),native);
const identityPath=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🌿️vcs/🚪️io/💾️binary/🪪️entity-identity/🧪️testing/🦀️.rs");
const identitySource=(await Bun.file(identityPath).text()).replaceAll("crate::control::","semio_os_kernel::os_vcs::io::binary::entity_identity::control::");
await Bun.write(join(work,"identity-fixture.rs"),identitySource);
const actual=[["requested","⏱️trace/🧮️memory/🧪️testing/📥️requests/🦀️.rs"],["allocator","🌱️value/🧪️testing/💾️allocator/🦀️.rs"],["bank","🌱️value/🧪️testing/📥️admission/🎟️effect/🦀️.rs"]].map(([n,p])=>"#[path="+JSON.stringify(join(framework,p))+"] mod "+n+";");
const activationPatch=await Bun.file(join(t,"activation-cell-lease-low.DRAFT.patch")).text();
const block=activationPatch.split("--- a/").find(x=>x.includes("🌐host/📮️requests/🦀️.rs"));
const activation=block.split("\n").filter(x=>x.startsWith("+")&&!x.startsWith("+++")).map(x=>x.slice(1)).join("\n");
const dir=join(t,"🗑️generated/cold-authority");
const modules=[["archive_plan","🗺️archive-plan.rs"],["archive_plan_preparation","🪙️archive-plan-preparation.rs"],["archive_plan_request","📮️archive-plan-request.rs"],["archive_plan_emitter","🗺️archive-plan-emitter.rs"]].map(([n,p])=>"#[path="+JSON.stringify(join(dir,p))+"] pub mod "+n+";").join("\n");
const root=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/📚️archive-root-index.rs");
const activePatch=await Bun.file(join(t,"cold-archive-active.DRAFT.patch")).text();
const faultMethod=activePatch.split("\n").filter(x=>x.startsWith("+")&&!x.startsWith("+++")).map(x=>x.slice(1)).join("\n").split("    /// 📤️ Moves an exact terminal fault")[1]?.split("\n    }\n")[0]+"\n    }\n";
if(!faultMethod)throw Error("missing actual cold terminal method");
const faultBorrow=activePatch.split("\n").filter(x=>x.startsWith("+")&&!x.startsWith("+++")).map(x=>x.slice(1)).join("\n").split("    /// 🔎️ Borrows an exact terminal fault")[1]?.split("\n    }\n")[0]+"\n    }\n";
if(!faultBorrow)throw Error("missing actual cold terminal borrow");
const faultTest=(await Bun.file(join(t,"cold-fault-native.rs")).text()).replace("REPLACE_ACTUAL_FAULT_BORROW","    /// 🔎️ Borrows an exact terminal fault"+faultBorrow).replace("REPLACE_ACTUAL_FAULT_METHOD","    /// 📤️ Moves an exact terminal fault"+faultMethod);
const carrier=(await Bun.file(join(t,"cold-fault-carrier.rs")).text()).replace("use semio_framework_diagnostic::{Fault, FaultWireCursor};","use semio_framework_diagnostic::Fault; use crate::actual_fault_wire::FaultWireCursor;");
const drive=(await Bun.file(join(t,"cold-turn-drive-body.rs")).text()).replace("use semio_plugin_actor_host::cold_early;","use crate::early_refusals as cold_early;").replaceAll("semio_framework_trace::guest_linear_memory_over_refusal_ceiling()","crate::driver_mocks::guest_memory()");
const code=["#![feature(allocator_api)]","extern crate self as semio_plugin;",...actual,
 "#[path="+JSON.stringify(join(work,"native_caller.rs"))+"] mod native_caller;",
 "#[path="+JSON.stringify(join(work,"identity-fixture.rs"))+"] mod identity_fixture;",
 await Bun.file(join(t,"cold-runtime-mock.rs")).text(),
 "#[path="+JSON.stringify(join(dir,"constructor.rs"))+"] mod constructor;",
 "#[path="+JSON.stringify(join(dir,"registry.rs"))+"] mod registry;",
 "extern crate self as semio_framework_trace_memory_testing; pub use requested::{RequestedAllocator,observe_backing};",
 "extern crate self as semio_framework_value_testing_allocator; pub use allocator::observe_retirement_allocations;",
 "extern crate self as semio_framework_value_testing_effect_bank; pub use bank::{EffectBank,Wallet,demand_grant};",
 "#[path="+JSON.stringify(join(work,"caller.rs"))+"] mod fixture;",
 "#[path="+JSON.stringify(join(dir,"owner.rs"))+"] mod cold_authority; use cold_authority as extracted;",
 "pub use semio_framework_diagnostic::{Fault,FaultOrigin,Severity}; #[path="+JSON.stringify(resolve("🧰️framework/🔨️modules/⚠️diagnostic/📤️wire/👣️cursor/🦀️.rs"))+"] mod actual_fault_wire;",
 "mod requests { pub use semio_plugin_actor_host::requests::{RequestCancellationIdentity,OwnedRequestRefusal,SharedRequestReceiver}; "+activation+" }",
 "#[path="+JSON.stringify(join(t,"cold-archive-attachment.rs"))+"] mod attachment; use attachment as cold_attachment;",
 "use semio_plugin_actor_host::Host; mod plans { #[path="+JSON.stringify(root)+"] pub mod archive_root_index; "+modules+" }",
 "mod early_refusals {\n"+await Bun.file(join(t,"cold-early-refusals.rs")).text()+"\n}", "mod driver { use crate::*; use crate::driver_mocks::*; "+drive+"\n}", "mod carrier {\n"+carrier+"\n}", "mod terminal_slot {\n"+await Bun.file(join(t,"cold-terminal-slot.rs")).text()+"\n}", await Bun.file(join(t,"cold-carrier-native.rs")).text(), await Bun.file(join(t,"cold-emitter-native.rs")).text(), await Bun.file(join(t,"cold-fault-wire-native.rs")).text(), await Bun.file(join(dir,"cold-status-native.rs")).text(), faultTest, "#[path="+JSON.stringify(join(t,"cold-terminal-native.rs"))+"] mod terminal_test;", "#[path="+JSON.stringify(join(t,"cold-registry-issuer-law.rs"))+"] mod issuer_law;", "#[path="+JSON.stringify(join(t,"cold-registry-funded.rs"))+"] mod funded_seal;", await Bun.file(join(t,"cold-registry-funded-native.rs")).text(), await Bun.file(join(t,"cold-archive-contiguous-native.rs")).text(), await Bun.file(join(t,"cold-paged-archive-native.rs")).text(), "#[path="+JSON.stringify(join(t,"cold-signed-paged-pair.rs"))+"] mod cold_signed_pages;", await Bun.file(join(t,"cold-signed-paged-pair-native.rs")).text(), "#[path="+JSON.stringify(join(t,"cold-paged-frame.rs"))+"] mod cold_paged_frame;"].join("\n");
const source=join(work,"test.rs");await Bun.write(source,code);
const dirs=new Set(),artifacts=new Map();
for await(const p of new Bun.Glob("**/*.{rlib,rmeta,dylib}").scan({cwd:lane,absolute:true})){dirs.add(dirname(p));artifacts.set(p.split("/").at(-1),p)}
const deps={semio_os_channel_archive_ingress:"fd1e64453a238f74",semio_framework_diagnostic:"2c530c69044b8e5f",semio_framework_pack_json:"6c0e966138d9c96b",semio_framework_value_control_contract:"288fdcc991f77e85",semio_framework_value_persistent:"c594e6ca0be25a54",semio_framework:"3a22a37c7a595ef3",semio_framework_job:"2db27fca892b4576",semio_framework_value:"af166ff9919b9912",semio_framework_hash:"b961b75b44180b75",semio_os_kernel:"c049b2e76a5c6a68",semio_framework_job_context:"ef19728a78625057",semio_framework_job_native_turn:"9919a4d4ca739174",semio_framework_value_retained_clone:"b27330e079a32c64",semio_framework_trace:"6d00c500f95a8857",semio_framework_async:"89c1e0792e93bfa8",serde:"a902e48b691d4d54",serde_json:"f02f1cc8e28e2438"};
const args=["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc","--edition=2021","--test","-Awarnings",source];
for(const [name,hash] of Object.entries(deps)){for(const ext of ["rmeta","rlib"]){const path=artifacts.get("lib"+name+"-"+hash+"."+ext);if(!path)throw Error("Missing "+name+" "+ext);args.push("--extern",name+"="+path)}}
for(const ext of ["rmeta","rlib"])args.push("--extern","semio_plugin_actor_host="+join(t,"🗑️generated/cold-host-n1/libsemio_plugin_actor_host."+ext));
dirs.add(join(t,"🗑️generated/cold-host-n1"));for(const dir of dirs)args.push("-L","dependency="+dir);
const out=join(work,"test");args.push("-o",out);
let compile=Bun.spawnSync(args,{stdout:"inherit",stderr:"inherit"});if(compile.exitCode)process.exit(compile.exitCode);
function largeField(n,m,b){const x=Buffer.alloc(n);for(let i=0;i<n;i++)x[i]=(i*m+b)%251;return x}
function largeArchive(){const pack=Buffer.alloc(1200003),spr=Buffer.alloc(70001);for(let i=0;i<pack.length;i++)pack[i]=(i*37+11)%251;for(let i=0;i<spr.length;i++)spr[i]=(i*19+7)%251;const v=n=>{const out=[];while(n>=128){out.push((n&127)|128);n=Math.floor(n/128)}out.push(n);return Buffer.from(out)};return Buffer.concat([Buffer.from([1]),v(pack.length),pack,v(spr.length),spr,Buffer.from([0])])}
const hash=x=>createHash("sha256").update(x).digest("hex"),oracle=join(work,"oracle.json");await Bun.write(oracle,JSON.stringify({pack:hash("pack"),spr:hash("history"),aggregate:hash("packhistory"),large_archive:hash(largeArchive()),large_pack:hash(largeField(1200003,37,11)),large_spr:hash(largeField(70001,19,7)),large_pair:hash(Buffer.concat([largeField(1200003,37,11),largeField(70001,19,7)]))}));
let run=Bun.spawnSync([out,"cold_","--nocapture"],{env:{...process.env,COLD_AUTHORITY_ORACLE:oracle},stdout:"inherit",stderr:"inherit"});process.exit(run.exitCode);
