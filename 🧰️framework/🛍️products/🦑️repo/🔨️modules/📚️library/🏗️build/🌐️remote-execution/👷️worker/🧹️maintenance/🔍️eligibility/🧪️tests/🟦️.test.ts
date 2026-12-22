import {test} from "node:test";
import assert from "node:assert/strict";
import {readFile,mkdtemp,mkdir,writeFile,readdir,rm} from "node:fs/promises";
import {join} from "node:path";
import {inspectRemoteExecutionBlobEligibilityV1,remoteExecutionBlobProtectionV1,remoteExecutionBlobStateV1,remoteExecutionObservedAllocationV1} from "../🟦️.ts";

test("retained prune decisions match the neutral cases",async()=>{
 const fixture=JSON.parse(await readFile(new URL("./🔣️.json",import.meta.url),"utf8"));
 const boundary=remoteExecutionBlobProtectionV1(fixture.now);
 for(const row of fixture.cases)assert.equal(remoteExecutionBlobStateV1(row.name,{isFile:()=>row.file,mtimeMs:row.mtime},boundary),row.expected);
 assert.equal(remoteExecutionObservedAllocationV1({blocks:4,nlink:1}),2048);
 assert.equal(remoteExecutionObservedAllocationV1({blocks:4,nlink:2}),null);
 assert.equal(remoteExecutionObservedAllocationV1({nlink:1}),null);
});

test("read scope, bounded partial report and cancellation",async()=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!base)throw Error("ticket-owned test directory required");const root=await mkdtemp(join(base,"eligibility-"));let active=false,calls=0;
 const reader={run:async<T>(body:()=>T|Promise<T>):Promise<T>=>{assert.equal(active,false);active=true;calls++;try{return await body()}finally{active=false}}};
 try{await mkdir(join(root,"aa"));for(let i=0;i<35;i++)await writeFile(join(root,"aa",String(i).padStart(2,"0")),"x");const before=await readdir(join(root,"aa"));const result=await inspectRemoteExecutionBlobEligibilityV1(root,reader,{});assert.equal(result.examinedEntries,32);assert.equal(result.complete,false);assert.equal(result.protectedCount,32);assert.ok(calls>0);assert.deepEqual(await readdir(join(root,"aa")),before);const stop=new AbortController();stop.abort();await assert.rejects(()=>inspectRemoteExecutionBlobEligibilityV1(root,reader,{},stop.signal));}finally{await rm(root,{recursive:true,force:true})}
});

test("empty shard traversal is bounded too",async()=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!base)throw Error("ticket-owned test directory required");const root=await mkdtemp(join(base,"eligibility-shards-"));let calls=0;
 const reader={run:async<T>(body:()=>T|Promise<T>):Promise<T>=>{calls++;return body()}};
 try{for(let i=0;i<33;i++)await mkdir(join(root,String(i).padStart(2,"0")));const result=await inspectRemoteExecutionBlobEligibilityV1(root,reader,{});assert.equal(result.complete,false);assert.equal(result.examinedEntries,0);assert.ok(calls<=65)}finally{await rm(root,{recursive:true,force:true})}
});
