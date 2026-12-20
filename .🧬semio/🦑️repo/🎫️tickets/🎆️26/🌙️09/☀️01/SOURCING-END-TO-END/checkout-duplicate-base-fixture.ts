import {mock} from "bun:test";
import {strict as assert} from "node:assert";
import {mkdir,mkdtemp,rm} from "node:fs/promises";
import {join} from "node:path";

const temporary=await mkdtemp(join(import.meta.dir,"🗑️generated","checkout-bases-")),preferred=join(temporary,"volume","c"),fallback=join(temporary,"boot","c"),id="b".repeat(12),workspace=process.cwd();
const snapshot=join(workspace,"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot"),short=join(snapshot,"🏠️short-base/🟦️.ts"),original=await import(short);
mock.module(short,()=>({...original,checkoutSnapshotCandidateBasesV1:()=>[preferred,fallback]}));
try{
 await mkdir(join(preferred,id),{recursive:true});await mkdir(join(fallback,id),{recursive:true});
 const {checkoutSnapshotBaseOfV1}=await import(join(snapshot,"🟦️.ts"));
 assert.throws(()=>checkoutSnapshotBaseOfV1(workspace,id),{code:"invalid",key:"process.build.ambiguous-retained-checkout-generation"});
 await rm(join(preferred,id),{recursive:true});assert.equal(checkoutSnapshotBaseOfV1(workspace,id),fallback);
 await rm(join(fallback,id),{recursive:true});assert.equal(checkoutSnapshotBaseOfV1(workspace,id),preferred);
}finally{await rm(temporary,{recursive:true,force:true});}
