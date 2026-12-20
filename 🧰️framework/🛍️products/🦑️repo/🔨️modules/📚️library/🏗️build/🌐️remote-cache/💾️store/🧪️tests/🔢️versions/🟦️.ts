/** 🔢️ Contract: with `versionsPerSlot` the store counts at every maintenance cycle what the rule would drop (and drops nothing): three versions of one slot with `versionsPerSlot` 2 leave one superseded entry and the blob only it references, the counters reach `.retention/versions.jsonl`, and without the value there is no count. */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CAS_POLICY_V1} from "../../../../🗄️cas/🧬️schema/🟦️.ts";
import {createCasStoreV1} from "../../../../🗄️cas/🗃️store/🟦️.ts";
import {RemoteCacheStoreV1} from "../../🟦️.ts";
import {actionResultOfV1,bodyV1,sha256V1} from "../🧰️entries.ts";

const scratch:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-versions-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const retention={minimumAgeMilliseconds:0,targetHours:48,consistencyBatch:100,dropLogBytes:1048576};
const open=async(versionsPerSlot:number|undefined)=>RemoteCacheStoreV1.open({identity:"versions",directory:directory("store"),host:createCasStoreV1({root:directory("cas"),policy:{...CAS_POLICY_V1,minAgeMs:0}}),maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:20,blobBoundBytes:()=>2**30,retention:{...retention,...versionsPerSlot===undefined?{}:{versionsPerSlot}},startupScan:"await"});

test("three versions of one slot with two kept: one superseded entry, the blob only it references, the counters in the journal, and nothing dropped",async()=>{
 const store=await open(2),slot="a".repeat(64),blobs=[0,1,2].map(index=>new TextEncoder().encode(`version-${index}-`.repeat(40)));
 try{
  for(const [index,blob] of blobs.entries()){
   await store.put("main","cas",sha256V1(blob),bodyV1(blob),{mode:"content",verify:true,declaredLength:blob.length});
   const result=actionResultOfV1([blob]),key=sha256V1(new TextEncoder().encode("entry-"+index));
   await store.put("main","ac",key,bodyV1(result),{mode:"replace",declaredLength:result.length,slot:{slot}});
   await new Promise(done=>setTimeout(done,5));
  }
  await store.collect();
  const counted=store.versions();
  expect(counted).toMatchObject({versionsPerSlot:2,slots:1,withHistory:1,kept:2,superseded:1,supersededBlobs:1,supersededBytes:blobs[0]!.length});
  expect(store.usage().entries).toBeGreaterThanOrEqual(3);
  const journal=join(store["root"] as string,".retention","versions.jsonl");
  expect(existsSync(journal)).toBe(true);expect(JSON.parse(readFileSync(journal,"utf8").trim().split("\n").at(-1)!)).toMatchObject({versionsPerSlot:2,superseded:1});
 }finally{await store.close();}
});

test("without the policy value there is no count",async()=>{
 const store=await open(undefined);
 try{await store.collect();expect(store.versions()).toBeUndefined();}finally{await store.close();}
});
