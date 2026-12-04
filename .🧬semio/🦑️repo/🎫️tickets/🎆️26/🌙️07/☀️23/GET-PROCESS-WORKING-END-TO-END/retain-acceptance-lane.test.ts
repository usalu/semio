/** 🧪 Exercises exact retained lane custody with independent digest vectors. */
import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { retain } from "./retain-acceptance-lane";
const ticket=import.meta.dir, generated=join(ticket,"🗑️generated"), dir=mkdtempSync(join(generated,"retain-test-"));
const base=join(dir,"base"), root=join(dir,"root"), output=join(dir,"out"), tag="test", lane="process-acceptance-test";
const rows={"a":["1","a".repeat(64)],"b":["2","b".repeat(64)]};
const digest="sha256:"+createHash("sha256").update(Object.entries(rows).map(([k,v])=>`${k}\0${v[1]}\n`).join("")).digest("hex");
const {snapshotDigestV1,snapshotTakeLaneV1}=await import(resolve(ticket,"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts"));
let released=0, acquired=lane, busy=false, ready=0;
const engine={snapshotTakeLaneV1:async()=>({lane:acquired,busy,release:()=>released++}),snapshotDigestV1};
const receipt={version:1,mode:"root",consistent:true,liveRoot:root,snapshotRoot:join(base,lane),digest,files:2};
const manifest=join(base,`${lane}.manifest.json`), source=join(output,`acceptance-source-${tag}.json`), status=join(output,"candidate.status");
let polls=0;
const run=()=>retain({base,root,generated:output,tag,digest,statuses:["candidate.status","viewer.status","browser.status"],engine,ready:()=>ready++,poll:async()=>{
  assert.equal(released,0); polls++;
  if(polls===1) {writeFileSync(status,"complete status=0\n"); writeFileSync(join(output,"viewer.status"),"running\n");}
  if(polls===2) {writeFileSync(join(output,"viewer.status"),"failed status=1\n"); writeFileSync(join(output,"browser.status"),"complete status=0\n");}
 }});
try {
 mkdirSync(join(base,lane),{recursive:true}); mkdirSync(root); mkdirSync(output);
 writeFileSync(source,JSON.stringify(receipt)); writeFileSync(manifest,JSON.stringify({version:1,open:false,entries:rows}));
 await run(); assert.equal(ready,1); assert.equal(released,1); assert.equal(polls,2);
 const owner=await snapshotTakeLaneV1(base,lane,undefined,process.ppid), other=await snapshotTakeLaneV1(base,lane);
 try { assert.equal(owner.lane,lane); assert.equal(owner.busy,false); assert.equal(other.busy,true); assert.notEqual(other.lane,lane); } finally { other.release(); owner.release(); }
 acquired=lane+"-2"; busy=true; await assert.rejects(run,/lane/); assert.equal(released,2); acquired=lane;busy=false;
 writeFileSync(manifest,JSON.stringify({version:1,open:false,entries:{...rows,b:["2","c".repeat(64)]}})); await assert.rejects(run,/digest/);
 writeFileSync(manifest,JSON.stringify({version:1,open:true,entries:rows})); await assert.rejects(run,/manifest/);
 writeFileSync(manifest,JSON.stringify({version:1,open:false,entries:rows})); writeFileSync(source,JSON.stringify({...receipt,digest:"sha256:"+"0".repeat(64)})); await assert.rejects(run,/receipt/);
 rmSync(source); await assert.rejects(run); assert.equal(ready,1);
 console.log("Exact lane custody tests passed");
} finally { rmSync(dir,{recursive:true,force:true}); }
