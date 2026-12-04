/** 📈️ Probe for the report: drives a steady stream of puts, reads and collections (250 entries per round, 50 read back, one collection and one pin pass) against the remote cache store and prints the retained heap after every round, so the floor of the old store and of the bounded one can be compared. Usage: `bun cache-heap-stream.ts [store module path] [rounds] [indexBytes]`. */
import {heapSize} from "bun:jsc";
import {createHash} from "node:crypto";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
const build="../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const {CAS_POLICY_V1}=await import(`${build}/🗄️cas/🧬️schema/🟦️.ts`),{createCasStoreV1}=await import(`${build}/🗄️cas/🗃️store/🟦️.ts`);
const {actionResultOfV1,bodyV1}=await import(`${build}/🌐️remote-cache/💾️store/🧪️tests/🧰️entries.ts`);
const module=process.argv[2]||`${build}/🌐️remote-cache/💾️store/🟦️.ts`,rounds=Number(process.argv[3]??16),indexBytes=process.argv[4]===undefined?1:Number(process.argv[4]);
const {RemoteCacheStoreV1}=await import(module),folders=[mkdtempSync(join(tmpdir(),"heap-stream-store-")),mkdtempSync(join(tmpdir(),"heap-stream-cas-"))];
const sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const store=await RemoteCacheStoreV1.open({identity:"probe",directory:folders[0],host:createCasStoreV1({root:folders[1],policy:{...CAS_POLICY_V1,minAgeMs:0,partition:{lowUsedFraction:0.98,highUsedFraction:0.99,criticalUsedFraction:0.999}}}),maximumBytes:2**36,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:1,blobBoundBytes:()=>2**36,retention:{minimumAgeMilliseconds:86400000,targetHours:48,consistencyBatch:0,dropLogBytes:1048576},...indexBytes>0?{indexBytes}:{},startupScan:"await"});
let serial=0;
for(let round=0;round<rounds;round++){
 const keys:string[]=[];
 for(let at=0;at<250;at++){
  const name=`stream-${serial++}`,blobs=[0,1,2].map(index=>new TextEncoder().encode(`${name}-${index}-`.repeat(30))),result=actionResultOfV1(blobs),key=sha(new TextEncoder().encode("ac-"+name));
  for(const blob of blobs)await store.put("main","cas",sha(blob),bodyV1(blob),{mode:"content",verify:true,declaredLength:blob.length});
  await store.put("main","ac",key,bodyV1(result),{mode:"replace",declaredLength:result.length});keys.push(key);
 }
 for(const key of keys.slice(-50))await store.read("main","ac",key);
 await Bun.sleep(5);await store.collect();await store.pinLive();
 Bun.gc(true);Bun.gc(true);
 console.log(JSON.stringify({round,entries:store.usage().entries,heapMB:+(heapSize()/1048576).toFixed(2)}));
}
await store.close();for(const folder of folders)rmSync(folder,{recursive:true,force:true});
