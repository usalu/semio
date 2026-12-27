/** 📌️ Contract: a store over its cap measures the bytes pinned since its census once and shares the figure, so a wave of writes costs one walk of the pins, and no write waits for a walk beyond its bound or its own deadline. */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {pinCasV1,casPinnedBytesSinceV1} from "../../../📌️pins/🟦️.ts";
import {CAS_POLICY_V1} from "../../../🧬️schema/🟦️.ts";
import {createCasGuardV1,resetCasGuardsV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const scratch:string[]=[],python=testPythonV1();
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

type CaseV1=(typeof vectors.cases)[number]&{measurementNeverEnds?:boolean;expected:{outcome:"admitted"|"refused"}};
const digestOf=(name:string):string=>createHash("sha256").update(name).digest("hex");

async function store(row:CaseV1){
 resetCasGuardsV1();
 const root=mkdtempSync(join(tmpdir(),"guard-pins-"));scratch.push(root);mkdirSync(join(root,"v1"),{recursive:true});
 const policy={...CAS_POLICY_V1,capBytes:vectors.capBytes,minimumCapBytes:1,minAgeMs:0},now=Date.now();
 for(const [name,bytes] of Object.entries(row.objects as Record<string,number>)){const digest=digestOf(name),path=join(root,"v1","o",digest.slice(0,policy.fanOutHexLength),digest.slice(policy.fanOutHexLength));mkdirSync(dirname(path),{recursive:true});writeFileSync(path,new Uint8Array(bytes));}
 for(const pin of row.pins)await pinCasV1(root,policy,pin.holder,pin.digests.map(digestOf),3600000,now);
 writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:vectors.usedBytes,atMs:now}));
 const classes=Object.fromEntries(["pinned","held","leased","linked","expired","young","unreferenced"].map(kind=>[kind,{objects:0,bytes:kind==="unreferenced"?row.offeredBytes:0}]));
 writeFileSync(join(root,"v1","census.json"),JSON.stringify({version:1,atMs:now,objects:0,bytes:vectors.usedBytes,classes,holders:row.knownHolders.map(holder=>({kind:"pin",holder,label:holder,entries:0,objects:0,bytes:0}))}));
 const measured={count:0};let swept!:()=>void;const sweeping=new Promise<void>(done=>{swept=done;});
 const guard=createCasGuardV1({root,policy,refuseOverCap:true,partition:()=>({partition:"/v",totalBytes:2**40,freeBytes:2**39,role:"cache-host"}),
  sweeper:(async()=>{await sweeping;return {status:"collected",partial:false,dryRun:false,scanned:0,evicted:0,freedBytes:0,busy:0,skipped:0,totals:{},byReason:{}};}) as never,
  offload:(async()=>({status:"collected",partial:false,dryRun:false,scanned:0,evicted:0,freedBytes:0,busy:0,skipped:0,totals:{},byReason:{}})) as never,
  pinnedSince:(...request)=>{measured.count++;return row.measurementNeverEnds===true?new Promise<number>(()=>{}):casPinnedBytesSinceV1(...request);}});
 return {guard,measured,swept};
}

const outcome=(answer:Promise<unknown>):Promise<"admitted"|"refused">=>answer.then(()=>"admitted" as const,error=>{if((error as Error).name!=="CasCapRefusalV1")throw error;return "refused" as const;});

for(const row of vectors.cases as CaseV1[])test(row.name,async()=>{
 const {guard,measured,swept}=await store(row);
 const first=await Promise.all(Array.from({length:vectors.writes},()=>outcome(guard.admit(vectors.incomingBytes))));
 swept();await Bun.sleep(50);
 const began=performance.now(),later=await Promise.all(Array.from({length:vectors.writes},()=>outcome(guard.admit(vectors.incomingBytes))));
 expect([...new Set(first)]).toEqual([row.expected.outcome]);
 expect([...new Set(later)]).toEqual(["refused"]);
 expect(measured.count).toBe(row.expected.measurements);
 if(row.measurementNeverEnds===true)expect(performance.now()-began).toBeLessThan(1000);
 await guard.settle();
},15000);

test("a write ends with its own deadline while the measurement runs",async()=>{
 const {guard}=await store(vectors.cases.find(row=>(row as CaseV1).measurementNeverEnds===true) as CaseV1);
 const deadline=new AbortController(),limit=setTimeout(()=>deadline.abort(new Error("write deadline")),vectors.deadlineMilliseconds),began=performance.now();
 await expect(guard.admit(vectors.incomingBytes,deadline.signal)).rejects.toThrow("write deadline");
 expect(performance.now()-began).toBeLessThan(vectors.deadlineMilliseconds+500);
 clearTimeout(limit);
});

test.skipIf(!python)("an independent Python model judges every case the same way",()=>{
 const answer=Bun.spawnSync([python!,"-I",join(import.meta.dir,"🐍️.py")],{stdin:new TextEncoder().encode(JSON.stringify(vectors)),stdout:"pipe",stderr:"pipe"});
 expect(new TextDecoder().decode(answer.stderr)).toBe("");
 expect(JSON.parse(new TextDecoder().decode(answer.stdout)).outcomes).toEqual(vectors.cases.map(row=>row.expected.outcome));
});
