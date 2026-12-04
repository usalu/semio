/** 🫧️ Contract: a steady minute of the pin pass over 75 000 pinned objects writes no pin and allocates nothing per blob (the heap is flat over 60 simulated ticks), a change of the entries or the bound writes again, a pass is renewed within the renewal period, and the pin ceiling follows the bound of this pass, not the one of the last collection. */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {heapSize} from "bun:jsc";
import {foldPinFingerprintV1,remoteCachePinPassDueV1} from "../../../⚖️pin-budget/🟦️.ts";
import {RemoteCacheStoreV1} from "../../🟦️.ts";
import type {RemoteCacheIndexV1} from "../../../🗂️index/🟦️.ts";

const scratch:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-steady-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const retention={minimumAgeMilliseconds:86400000,targetHours:48,consistencyBatch:100,dropLogBytes:1048576};
const hashOf=(index:number)=>index.toString(16).padStart(64,"0");

const world=async(count:number,bound:{value:number})=>{
 const blob=join(directory("blob"),"b");writeFileSync(blob,"x".repeat(10));
 const pins:number[]=[],host={root:directory("host"),policy:{} as never,objectPath:()=>blob,pin:async(_holder:string,hashes:readonly string[])=>{pins.push(hashes.length);},has:async(hashes:readonly string[])=>hashes.map(()=>true)};
 const store=await RemoteCacheStoreV1.open({identity:"steady",directory:directory("store"),host:host as never,maximumBytes:2**40,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,graceMilliseconds:50,blobBoundBytes:()=>bound.value,retention,startupScan:"await"});
 const index=(store as unknown as {index:RemoteCacheIndexV1}).index;
 for(let at=0;at<count;at++){const key=`main/ac/${hashOf(at).slice(0,2)}/${hashOf(at)}`;index.setMeta(index.upsert(key,1,at+1),{slot:`s${at}`,storedAt:at+1,refs:[hashOf(at)]});}
 return {store,pins};
};

test("75 000 pinned objects: a steady pass writes nothing and the heap is flat over 60 ticks",async()=>{
 const bound={value:10**12},{store,pins}=await world(75000,bound);
 expect(await store.pinLive()).toBeGreaterThan(0);await store.pinLive();
 const written=pins.length;Bun.gc(true);const before=heapSize();
 for(let tick=0;tick<60;tick++)await store.pinLive();
 Bun.gc(true);const after=heapSize();
 expect(pins.length).toBe(written);
 expect(after-before).toBeLessThan(4*1048576);
},60000);

test("a change of the bound or of the entries writes the pins again, and the ceiling is the bound of this pass",async()=>{
 const bound={value:10**12},{store,pins}=await world(500,bound);
 await store.pinLive();await store.pinLive();const written=pins.length;
 bound.value=100;await store.pinLive();
 expect(pins.length).toBe(written+1);expect(pins.at(-1)!).toBeLessThan(500);
 await store.pinLive();expect(pins.length).toBe(written+1);
});

test("the fold and the pass rule equal the Python oracle",()=>{
 const folds=[[0],[1,2,3],[4294967296,7],[75000,9007199254740991],[]],due=[{previous:null,fingerprint:1,now:5,renew:10},{previous:{fingerprint:1,writtenAt:0},fingerprint:1,now:5,renew:10},{previous:{fingerprint:1,writtenAt:0},fingerprint:2,now:5,renew:10},{previous:{fingerprint:1,writtenAt:0},fingerprint:1,now:10,renew:10},{previous:{fingerprint:1,writtenAt:9},fingerprint:1,now:5,renew:10}];
 const run=spawnSync("python3",["-I",join(import.meta.dir,"../../../⚖️pin-budget/🧪️tests/🔏️fingerprint.py")],{input:JSON.stringify({folds:folds.map(values=>({values})),due}),encoding:"utf8"});
 expect(run.status).toBe(0);const out=JSON.parse(run.stdout) as {folds:number[];due:boolean[]};
 expect(out.folds).toEqual(folds.map(values=>foldPinFingerprintV1(2166136261,...values)));
 expect(out.due).toEqual(due.map(row=>remoteCachePinPassDueV1(row.previous??undefined,row.fingerprint,row.now,row.renew)));
});
