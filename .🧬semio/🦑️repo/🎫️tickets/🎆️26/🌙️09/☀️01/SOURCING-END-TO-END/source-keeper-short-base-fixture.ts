import {mock} from "bun:test";
import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";

const generated=join(import.meta.dir,"🗑️generated"),temporary=await mkdtemp(join(generated,"keeper-base-")),id="a".repeat(12),digest="a".repeat(64),fallback=join(temporary,"boot","c"),preferred=join(temporary,"volume","c"),cut=join(fallback,id),ingress="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs",bytes="fixture",hash=createHash("sha256").update(bytes).digest("hex");
await mkdir(join(cut,ingress,".."),{recursive:true});await writeFile(join(cut,ingress),bytes);
const snapshot=join(process.cwd(),"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
mock.module(snapshot,()=>({checkoutSnapshotBaseV1:()=>preferred,checkoutSnapshotBaseOfV1:(_workspace:string,actual:string)=>{assert.equal(actual,id);return fallback;},checkoutSnapshotIdV1:(value:string)=>value.slice(0,12),withExistingCheckoutSnapshotV1:async(_workspace:string,actual:string,_signal:AbortSignal,body:(value:unknown)=>Promise<unknown>)=>{assert.equal(actual,cut);return body({root:cut,digest});},checkoutSnapshotProvesV1:async(_root:string,rows:unknown)=>{assert.deepEqual(rows,[[ingress,hash]]);return {proved:1,missing:[],differing:[]};}}));
try{const {withSourcingAcceptanceSourceV1}=await import("./sourcing-acceptance-source.ts");await withSourcingAcceptanceSourceV1(process.cwd(),{version:1,sourceDigest:digest},async source=>{assert.equal(source.sourceRoot,cut);assert.equal(source.ingressSha256,hash);});}finally{await rm(temporary,{recursive:true,force:true});}
