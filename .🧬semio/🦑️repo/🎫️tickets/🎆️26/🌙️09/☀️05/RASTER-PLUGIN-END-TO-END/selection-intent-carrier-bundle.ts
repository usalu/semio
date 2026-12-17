import assert from "node:assert/strict";
import {createTwoFilesPatch} from "diff";
import {buildIntent} from "./selection-intent-owner-bundle.ts";

const root="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️cancellation/🦀️.rs";
const modulePath=root.replace("🦀️.rs","🎯️selection-intent/🦀️.rs");
const sha=(s:string)=>new Bun.CryptoHasher("sha256").update(s).digest("hex");
const original=await Bun.file(root).text();assert.equal(sha(original),"34bd5dfccc0d93b0a6b41f21614522a7ec1b6233dbd830098a7c9022a706743e");assert(!(await Bun.file(modulePath).exists()));
const anchor='#[path="🎟️issuer/🦀️.rs"]';assert.equal(original.split(anchor).length,2);
const candidate=original.replace(anchor,'#[path="🎯️selection-intent/🦀️.rs"]\nmod selection_intent;\n#[doc(hidden)]\npub use selection_intent::{SelectionIntentAuthority,SelectionIntentWitness,SelectionIntentCapture};\n'+anchor);
const authority=await Bun.file(new URL("./selection-intent-authority.rs",import.meta.url)).text(),carrier=await Bun.file(new URL("./selection-intent-carrier.rs",import.meta.url)).text(),module=authority+"\n"+carrier;
const old=await buildIntent(true);const components=[...old.green.keys()].find(path=>path.includes("🏪️stores/📥️staging/🧱️components/"));assert(components);
const existing=old.green.get(components)!;assert.equal(existing.split(authority).length,2);
old.green.set(components,existing.replace(authority,"pub use semio_plugin_operation::{SelectionIntentAuthority,SelectionIntentWitness};"));
const changes=new Map([[root,{original,candidate}],[modulePath,{original:"",candidate:module}]]);
for(const [path,value] of old.green)if(!path.includes("🧪️tests"))changes.set(path,{original:old.base.get(path)!,candidate:value});
let patch="";for(const [path,value] of changes){assert(value.original!==undefined);patch+=createTwoFilesPatch(value.original?path:"/dev/null",path,value.original,value.candidate,"baseline","candidate");console.log(JSON.stringify({path,base:value.original?sha(value.original):null,candidate:sha(value.candidate)}));}
await Bun.write(new URL("./🗑️generated/selection-intent-carrier.patch",import.meta.url),patch);
console.log("owner-side carrier only; no admission, pending, mounted, receipt or commit wiring");
