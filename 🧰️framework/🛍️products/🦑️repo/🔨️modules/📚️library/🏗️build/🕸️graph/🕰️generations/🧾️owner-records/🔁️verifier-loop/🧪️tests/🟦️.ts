import {afterAll,expect,test} from "bun:test";
import {copyFileSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {indexEnvironmentV1} from "../../../🧩️environment-components/🟨️.mjs";
import {createOwnerRecordStoreV1,makeOwnerRecordV1} from "../../🟨️.mjs";
import {runVerifierLoopV1} from "../🟨️.mjs";

const ORACLE=fileURLToPath(new URL("../../🧪️tests/🐍️oracle/🐍️.py",import.meta.url)),COMPONENTS=fileURLToPath(new URL("../../../🧩️environment-components/🧪️tests/🐍️oracle/🐍️.py",import.meta.url)),scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const fixture=async(seed:number,count:number):Promise<any[]>=>{
 const directory=mkdtempSync(join(tmpdir(),"verifier-loop-"));scratch.push(directory);
 const script=join(directory,"owners.py"),components=join(directory,"components.py"),file=join(directory,"worlds.json");copyFileSync(ORACLE,script);copyFileSync(COMPONENTS,components);
 const child=Bun.spawn(["python3","-I",script,file,String(seed),String(count),components],{stdout:"pipe",stderr:"pipe"});
 expect(await child.exited).toBe(0);return JSON.parse(readFileSync(file,"utf8")).worlds;
};
const closed=(reads:any)=>{const out:any={};for(const key of["owners","paths","packages","modules","workspaces"])if(reads[key].length)out[key]=reads[key];if(reads.lock)out.lock=true;return out;};
const memory=()=>{
 const files=new Map<string,Uint8Array>();
 return{async read(path:string){return files.get(path);},async write(path:string,bytes:Uint8Array,options?:{ifAbsent?:boolean}){if(options?.ifAbsent&&files.has(path))return false;files.set(path,bytes);return true;},async names(directory:string){return[...files.keys()].filter(path=>path.startsWith(directory+"/")&&!path.slice(directory.length+1).includes("/")).map(path=>path.slice(directory.length+1));},async list(directory:string){return[...files.keys()].filter(path=>path.startsWith(directory+"/")).map(path=>({name:path.slice(directory.length+1),modifiedMs:0}));},async remove(path:string){files.delete(path);}} as any;
};
const rig=(w:any)=>{
 const index1=indexEnvironmentV1(w.env1),index2=indexEnvironmentV1(w.env2),names:string[]=[...new Set<string>(w.records.map((record:any)=>record.name))].sort();
 const readsOf=(name:string)=>closed(w.records.find((record:any)=>record.name===name&&record.row).reads),rowOf=(name:string)=>{const row=w.env1.owners.find((owner:string[])=>owner[0]===name);return{name,root:row[1],nativeRoot:row[2]};};
 const calls:string[]=[],state={index:index1};
 const derive=async(name:string)=>{calls.push(name);return{row:rowOf(name),reads:readsOf(name),inference:"1".repeat(64),fragment:"f-"+name};};
 return{records:createOwnerRecordStoreV1({fs:memory(),root:"/r"}),names,calls,state,derive,index1,index2};
};

test("an environment edit between two rounds queues exactly the owners the oracle flags among the finished ones: nothing finished is derived again, the loop completes under the edited environment, and the number of derives is owners plus flagged-and-finished",async()=>{
 let flaggedRuns=0;
 for(const w of await fixture(2711,40)){
  const r=rig(w),batch=3;let pins=0;
  const result=await runVerifierLoopV1({records:r.records,names:()=>r.names,pin:()=>{if(++pins===2)r.state.index=r.index2;return{index:r.state.index};},derive:r.derive,implementation:"2".repeat(64),by:"t",batch});
  expect(result.reason).toBe("complete");expect(result.failed).toEqual([]);expect(result.usable).toBe(r.names.length);expect(result.total).toBe(r.names.length);
  const finishedBeforeEdit=new Set(r.calls.slice(0,Math.min(batch,r.names.length))),flagged=new Set<string>(w.flagged),again=[...finishedBeforeEdit].filter(name=>flagged.has(name));
  const counts=new Map<string,number>();for(const name of r.calls)counts.set(name,(counts.get(name)??0)+1);
  for(const name of r.names)expect(counts.get(name)).toBe(again.includes(name)?2:1);
  expect(r.calls.length).toBe(r.names.length+again.length);flaggedRuns+=again.length;
 }
 expect(flaggedRuns).toBeGreaterThan(0);
});

test("owners the live commands wait for are derived first; a cancelled loop keeps every finished record and the next loop derives only the rest; a killed derive loses nothing",async()=>{
 const[w]=await fixture(31,1),r=rig(w),wanted=[r.names[r.names.length-1]!,r.names[r.names.length-2]!],control=new AbortController();
 const run=(extra:object={})=>runVerifierLoopV1({records:r.records,names:()=>r.names,pin:()=>({index:r.index1}),wanted:()=>wanted,derive:r.derive,implementation:"2".repeat(64),by:"t",batch:2,...extra});
 let seen=0;const first=await run({signal:control.signal,progress:()=>{if(++seen===3)control.abort();}});
 expect(first.reason).toBe("cancelled");expect(r.calls.slice(0,2)).toEqual(wanted);expect(first.published).toBe(3);
 const finished=new Set(r.calls);r.calls.length=0;
 const second=await run();expect(second.reason).toBe("complete");expect(r.calls.every(name=>!finished.has(name))).toBe(true);expect(r.calls.length).toBe(r.names.length-3);
 const killed=rig(w);let count=0;const crash=async(name:string)=>{if(++count===3)throw Object.assign(new Error("worker killed"),{});return killed.derive(name);};
 const partial=await runVerifierLoopV1({records:killed.records,names:()=>killed.names,pin:()=>({index:killed.index1}),derive:crash,implementation:"2".repeat(64),by:"t",batch:100});
 expect(partial.failed.map(row=>row.reason)).toEqual(["worker killed"]);expect(partial.published).toBe(killed.names.length-1);expect(partial.reason).toBe("complete");expect(partial.usable).toBe(killed.names.length-1);
});

test("owners that cannot be derived are listed and never retried, no pin ends the loop, a batch below one is refused, and an audit re-derives the oldest records and names the owners whose record changed",async()=>{
 const[w]=await fixture(77,1),r=rig(w);
 const listed=await runVerifierLoopV1({records:r.records,names:()=>r.names,pin:()=>({index:r.index1}),derive:async()=>undefined,implementation:"2".repeat(64),by:"t"});
 expect(listed.failed.every(row=>row.reason==="absent")).toBe(true);expect(listed.reason).toBe("complete");expect(listed.usable).toBe(0);
 await expect(runVerifierLoopV1({records:r.records,names:()=>r.names,pin:()=>({index:r.index1}),derive:r.derive,implementation:"2".repeat(64),by:"t",batch:0})).rejects.toThrow("batch");
 expect((await runVerifierLoopV1({records:r.records,names:()=>r.names,pin:()=>undefined,derive:r.derive,implementation:"2".repeat(64),by:"t"})).reason).toBe("no-pin");
 const drift=new Set(r.names.slice(0,1));let calls=0,now=1;
 const derive=async(name:string)=>{const out=await r.derive(name);return calls>=r.names.length&&drift.has(name)?{...out,fragment:"drifted-"+name}:(calls++,out);};
 const audited=await runVerifierLoopV1({records:r.records,names:()=>r.names,pin:()=>({index:r.index1}),derive,implementation:"2".repeat(64),by:"t",now:()=>now++,audit:{count:r.names.length}});
 expect(audited.reason).toBe("complete");expect(audited.drifted).toEqual([...drift]);expect(audited.usable).toBe(r.names.length);
});
