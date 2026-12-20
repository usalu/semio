/** 🔑️ Contract: the writes of one action key are published one after the other, and the ones that wait behind the running one are bounded by `keyQueue` of the admission policy: a key that many workers write at once while the host store is slow is not a chain of minutes but at most `keyQueue` writes, the others are refused at once with 503 and a retry hint, so the worker builds without the cache.
 * @see ../../🚦️admission/🧬️schema/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {RemoteCacheStoreV1} from "../../../💾️store/🟦️.ts";
import {REMOTE_CACHE_ADMISSION_POLICY_V1} from "../../🚦️admission/🟦️.ts";
import {createRemoteCacheHandlerV1} from "../../🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

test("thirty workers writing one action key while a commit takes one second: at most keyQueue are served, the rest are refused at once with 503 and retry-after, and the burst ends far before thirty serial commits",async()=>{
 const base=mkdtempSync(join(tmpdir(),"rcache-key-"));scratch.push(base);
 const real=await RemoteCacheStoreV1.open({directory:join(base,"store"),maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:50});
 const store=new Proxy(real,{get:(target,name)=>name==="put"?async(...args:Parameters<RemoteCacheStoreV1["put"]>)=>{await new Promise(done=>setTimeout(done,1000));return target.put(...args);}:Reflect.get(target,name,target)}) as RemoteCacheStoreV1;
 const handler=createRemoteCacheHandlerV1({store,tokens:{write:"t"},defaultInstance:"main",validation:"off"});
 try{
  const key=createHash("sha256").update("hot-action").digest("hex"),writers=30,began=performance.now();
  const answers=await Promise.all(Array.from({length:writers},(_,index)=>handler(new Request(`http://127.0.0.1/main/ac/${key}`,{method:"PUT",headers:{authorization:"Bearer t"},body:new TextEncoder().encode("result-"+index)}),"127.0.0.1")));
  const elapsed=performance.now()-began,refused=answers.filter(answer=>answer.status===503);
  expect(refused.length).toBe(writers-REMOTE_CACHE_ADMISSION_POLICY_V1.keyQueue);
  expect(refused.every(answer=>answer.headers.get("retry-after")==="5")).toBe(true);
  expect(answers.filter(answer=>answer.status!==503).every(answer=>answer.status===200||answer.status===409)).toBe(true);
  expect(elapsed).toBeLessThan(writers*1000/2);
 }finally{await real.close();}
},60000);
