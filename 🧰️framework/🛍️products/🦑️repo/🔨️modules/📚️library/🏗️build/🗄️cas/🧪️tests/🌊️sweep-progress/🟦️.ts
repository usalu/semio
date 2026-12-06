/** 🌊️ Contract: an unbounded sweep (the pressure relief: every object nobody references, no step bound) frees while it scans, so a sweep that its caller cancels or its deadline stops keeps what it freed and the next one starts from there; a sweep that must finish its whole plan first frees nothing for as long as the scan outlasts the deadline, and the store stays full. */
import {linkSync,mkdirSync,mkdtempSync,rmSync,utimesSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {tmpdir} from "node:os";
import {fileURLToPath} from "node:url";
import {join} from "node:path";
import {afterAll,expect,test} from "bun:test";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {collectCasV1} from "../../🧹️collector/🟦️.ts";
import {createCasGuardV1,resetCasGuardsV1} from "../../🚦️guard/🟦️.ts";
import {leaseCasTransientV1,pinCasV1} from "../../📌️pins/🟦️.ts";
import {createCasStoreV1} from "../../🗃️store/🟦️.ts";
import {CAS_POLICY_V1,type CasPolicyV1} from "../../🧬️schema/🟦️.ts";

const directories:string[]=[];
afterAll(()=>{for(const path of directories)rmSync(path,{recursive:true,force:true});});
const NOW=2_100_000_000,BYTES=64*1024,policy:CasPolicyV1={...CAS_POLICY_V1,capBytes:1024*1024*1024,minAgeMs:60_000,progressMs:0,checkEvery:4,areas:[]};
type Verdict=Readonly<{removable:Record<string,number>;protected:Record<string,string>}>;
const oracle=(root:string):Verdict=>{
 const run=spawnSync(testPythonV1()??"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify({root,nowMs:NOW,minAgeMs:policy.minAgeMs,fanOut:policy.fanOutHexLength,requesterLeaseMs:600_000}),encoding:"utf8"});
 if(run.status!==0)throw Error(run.stderr);
 return JSON.parse(run.stdout) as Verdict;
};
async function fixture(count:number){
 resetCasGuardsV1();
 const root=mkdtempSync(join(tmpdir(),"cas-sweep-progress-"));directories.push(root);
 const clock={value:2_000_000_000},open=createCasGuardV1({root,policy,now:()=>clock.value,partition:()=>undefined,usage:async()=>0}),store=createCasStoreV1({root,now:()=>clock.value,policy:{...policy,touchGranularityMs:0},guard:open}),hashes:string[]=[];
 for(let index=0;index<count;index++){
  clock.value=2_000_000_000+index*1000;
  const body=Buffer.alloc(BYTES,index%251);body.writeUInt32BE(index,0);
  const digest=await store.put(body),old=new Date(1_000_000+index*1000);
  utimesSync(store.objectPath(digest.hash),old,old);hashes.push(digest.hash);
 }
 clock.value=NOW;
 return{root,store,hashes};
}

test("a sweep stopped in the middle of its scan keeps what it freed, frees only what an independent census calls unreferenced, and the next sweep finishes the rest without touching a pinned, leased, linked or young object",async()=>{
 const {root,store,hashes}=await fixture(96);
 await pinCasV1(root,policy,"keeper",hashes.slice(0,8),3_600_000,Date.now());
 await leaseCasTransientV1(root,policy,"writer",hashes.slice(8,14),NOW,600_000);
 mkdirSync(join(root,"outside"));for(const hash of hashes.slice(14,18))linkSync(store.objectPath(hash),join(root,"outside",hash));
 for(const hash of hashes.slice(18,22)){const young=new Date(NOW-1000);utimesSync(store.objectPath(hash),young,young);}
 const verdict=oracle(root),expected=Object.keys(verdict.removable).length;
 expect(Object.keys(verdict.protected).length).toBe(22);expect(expected).toBe(96-22);
 const stop=new AbortController();
 const cut=await collectCasV1({root,policy,now:()=>NOW,unreferencedOnly:true,unreferencedStepBytes:Number.POSITIVE_INFINITY,areas:[],signal:stop.signal,progress:event=>{if(event.entries>=48)stop.abort();}});
 expect(cut.partial).toBe(true);
 expect(cut.evicted).toBeGreaterThan(0);expect(cut.evicted).toBeLessThan(expected);
 const after=oracle(root);
 for(const hash of Object.keys(verdict.protected))expect(after.protected[hash]).toBe(verdict.protected[hash]);
 for(const hash of Object.keys(after.removable))expect(verdict.removable[hash]).toBeDefined();
 expect(expected-Object.keys(after.removable).length).toBe(cut.evicted);
 expect(cut.freedBytes).toBe(cut.evicted*BYTES);
 const rest=await collectCasV1({root,policy,now:()=>NOW,unreferencedOnly:true,unreferencedStepBytes:Number.POSITIVE_INFINITY,areas:[]});
 expect(rest).toMatchObject({status:"collected",partial:false});
 expect(cut.evicted+rest.evicted).toBe(expected);
 expect(cut.freedBytes+rest.freedBytes).toBe(Object.values(verdict.removable).reduce((sum,size)=>sum+size,0));
 const final=oracle(root);expect(Object.keys(final.removable)).toEqual([]);expect(final.protected).toEqual(verdict.protected);
});

test("a sweep with a step bound still plans first (oldest first, to the step) and a dry run frees nothing",async()=>{
 const {root,hashes}=await fixture(40);
 const verdict=oracle(root),dry=await collectCasV1({root,policy,now:()=>NOW,unreferencedOnly:true,unreferencedStepBytes:Number.POSITIVE_INFINITY,areas:[],dryRun:true});
 expect(dry.dryRun).toBe(true);expect(dry.evicted).toBe(Object.keys(verdict.removable).length);expect(Object.keys(oracle(root).removable).length).toBe(40);
 const stop=new AbortController();
 const cut=await collectCasV1({root,policy,now:()=>NOW,unreferencedOnly:true,unreferencedStepBytes:BYTES*10,areas:[],signal:stop.signal,progress:event=>{if(event.entries>=20)stop.abort();}});
 expect(cut.partial).toBe(true);expect(cut.evicted).toBe(0);expect(Object.keys(oracle(root).removable).length).toBe(hashes.length);
 const bounded=await collectCasV1({root,policy,now:()=>NOW,unreferencedOnly:true,unreferencedStepBytes:BYTES*10,areas:[]});
 expect(bounded.evicted).toBe(10);
});
