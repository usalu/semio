/** 🪦️ Contract: every miss of an action result names its reason in `x-semio-miss`: `new` for a key the server never held, `stale` for an entry that lost a blob (it is removed), `evicted` for a key the server held and dropped; a hit carries no such header. */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {rm} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CAS_POLICY_V1} from "../../../../🗄️cas/🧬️schema/🟦️.ts";
import {createCasGuardV1} from "../../../../🗄️cas/🚦️guard/🟦️.ts";
import {createCasStoreV1} from "../../../../🗄️cas/🗃️store/🟦️.ts";
import {RemoteCacheStoreV1} from "../../../💾️store/🟦️.ts";
import {publishEntryV1} from "../../../💾️store/🧪️tests/🧰️entries.ts";
import {createRemoteCacheHandlerV1} from "../../🟦️.ts";
import {REMOTE_CACHE_MISS_HEADER_V1} from "../../../🪦️dropped-keys/🟦️.ts";

const scratch:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-miss-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const retention={minimumAgeMilliseconds:0,targetHours:48,consistencyBatch:100,dropLogBytes:1048576};

test("a miss names new, stale or evicted, and a hit names nothing",async()=>{
 const root=directory("cas"),policy={...CAS_POLICY_V1,minAgeMs:0,partition:{lowUsedFraction:0.98,highUsedFraction:0.99,criticalUsedFraction:0.999}};
 const guard=createCasGuardV1({root,policy,partition:()=>({partition:"miss-reason-fixture",totalBytes:2**40,freeBytes:2**39})}),host=createCasStoreV1({root,policy,guard});
 const store=await RemoteCacheStoreV1.open({directory:directory("store"),host,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:50,blobBoundBytes:()=>2**30,retention});
 const handler=createRemoteCacheHandlerV1({store,tokens:{},defaultInstance:"main",validation:"complete"});
 const lookup=async(key:string)=>{const response=await handler(new Request("http://127.0.0.1/ac/"+key),"127.0.0.1");await response.arrayBuffer();return {status:response.status,reason:response.headers.get(REMOTE_CACHE_MISS_HEADER_V1)};};
 try{
  const kept=await publishEntryV1(store,"kept"),lost=await publishEntryV1(store,"lost");
  expect(await lookup(kept.key)).toEqual({status:200,reason:null});
  expect(await lookup("1".repeat(64))).toEqual({status:404,reason:"new"});
  await rm(host.objectPath(lost.hashes[0]!));
  expect(await lookup(lost.key)).toEqual({status:404,reason:"stale"});
  expect(await lookup(lost.key)).toEqual({status:404,reason:"evicted"});
  expect(await lookup(kept.key)).toEqual({status:200,reason:null});
 }finally{await store.close();}
});
