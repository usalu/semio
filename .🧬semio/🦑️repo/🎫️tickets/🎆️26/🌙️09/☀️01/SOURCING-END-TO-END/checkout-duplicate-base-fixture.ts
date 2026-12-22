import {mock} from "bun:test";
import {strict as assert} from "node:assert";
import {mkdir,mkdtemp,rm} from "node:fs/promises";
import {join} from "node:path";

const temporary=await mkdtemp(join(import.meta.dir,"🗑️generated","checkout-bases-")),preferred=join(temporary,"volume","c"),fallback=join(temporary,"boot","c"),id="b".repeat(12),workspace=process.cwd();
const snapshot=join(workspace,"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot"),short=join(snapshot,"🏠️short-base/🟦️.ts"),original=await import(short);
mock.module(short,()=>({...original,checkoutSnapshotShortBaseV1:()=>preferred}));
try{
 await mkdir(join(preferred,id),{recursive:true});await mkdir(join(fallback,id),{recursive:true});
 const {checkoutSnapshotBaseV1,withExistingCheckoutSnapshotV1}=await import(join(snapshot,"🟦️.ts"));
 assert.equal(checkoutSnapshotBaseV1(workspace),preferred);
 await rm(join(preferred,id),{recursive:true});
 assert.equal(checkoutSnapshotBaseV1(workspace),preferred);
 await assert.rejects(withExistingCheckoutSnapshotV1(workspace,join(fallback,id),new AbortController().signal,async()=>assert.fail("Foreign snapshot was consumed")),{code:"invalid",key:"process.build.exact-managed-checkout-generation-required"});
}finally{await rm(temporary,{recursive:true,force:true});}
