import {expect,test} from "bun:test";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {cp,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createFileLeasePortV1,createGenerationStoreV1,createNodeFilePortV1} from "../../../../🟨️.mjs";
import {loadGenerationGraphV1} from "../../../../🔌️load/🟨️.mjs";
import {createMockHost,createCompute,createHolds,ringFiles,seed} from "../../../../🧪️tests/🏃️world/🟦️.ts";
import {createOwnerRecordStoreV1,ownerRecordHoldsV1} from "../../../🟨️.mjs";
import {createPartRecordStoreV1,partsOfEnvironmentV1} from "../../../🌐️part-records/🟨️.mjs";
import {createEnvPinStoreV1} from "../../../📌️env-pins/🟨️.mjs";
import {pinOfManifestV1} from "../../../🪞️reader/🟨️.mjs";
import {runWholeReadV1} from "../🟨️.mjs";

const scratch=()=>mkdtempSync(join(realpathSync(tmpdir()),"whole-read-"));
const NAMES=["p0","p1","p2","p3","p4","p5"];
const rig=(dir:string)=>{
 const made=createMockHost(dir),host:any={...made.host,withOverlay:(body:any)=>body({root:join(dir,".gen")},{published:[]})};
 const reads:string[][]=[],read=async(names:readonly string[],signal?:AbortSignal)=>{reads.push([...names]);return(await loadGenerationGraphV1({...host,signal},{rowsOnly:true,closure:names,policy:"fresh"})).result;};
 const records=createOwnerRecordStoreV1({fs:createNodeFilePortV1(),root:join(dir,".gen","owner-records")});
 const pins=createEnvPinStoreV1({fs:createNodeFilePortV1(),root:join(dir,".gen","owner-pins")});
 const parts=createPartRecordStoreV1({fs:createNodeFilePortV1(),root:join(dir,".gen","owner-parts")});
 return{host,made,read,reads,records,pins,parts,seal:()=>loadGenerationGraphV1(host,{policy:"fresh"})};
};
const fragments=async(dir:string,pointerOwners:Record<string,{fragment:string}>)=>{
 const engine=createGenerationStoreV1({root:join(dir,".gen"),fs:createNodeFilePortV1(),lease:createFileLeasePortV1(join(dir,".leases")),holds:createHolds(dir),resources:{facts:"repository-graph-facts:synthetic"}}),out:Record<string,unknown>={};
 for(const[name,row]of Object.entries(pointerOwners)){const fragment:any=await engine.readFragment({fragment:row.fragment} as any);out[name]={root:fragment.root,kind:fragment.kind,edges:fragment.edges,targets:fragment.targets};}
 return out;
};
const IMPLEMENTATION="a".repeat(64);

test("a whole read over an empty record store derives every owner once, publishes each as it finishes and equals a plain build of the same tree",async()=>{
 const dir=scratch(),twin=scratch();
 try{
  await seed(dir,ringFiles(6));
  const world=rig(dir);await world.seal();
  const fresh=createOwnerRecordStoreV1({fs:createNodeFilePortV1(),root:join(dir,".gen","verifier-records")}),lines:string[]=[];
  const out=await runWholeReadV1({pins:world.pins,parts:world.parts,read:world.read,records:fresh,names:()=>NAMES,implementation:IMPLEMENTATION,by:"test",say:(key,fields)=>lines.push(key+":"+fields.name),batch:2});
  expect(out.reason).toBe("complete");expect(out.failed).toEqual([]);expect(out.confirmed).toBe(true);expect(out.usable).toBe(6);expect(out.total).toBe(6);
  expect(lines.filter(line=>line.startsWith("verified")).length).toBe(0);expect(world.reads.filter(names=>names.length===NAMES.length).length).toBe(1);
  const sealed=(await world.read([])).current,pin=pinOfManifestV1(sealed.manifest)!,{heads}=await fresh.heads(NAMES);
  const newest=(await world.pins.pin())!;expect(newest.environment).toBe(pin.environment);
  for(const name of NAMES){expect(ownerRecordHoldsV1(heads.get(name)![0]!,pin.index,IMPLEMENTATION)).toBe(true);expect(heads.get(name)![0]!.inputs).toMatch(/^[0-9a-f]{64}$/u);expect(ownerRecordHoldsV1(heads.get(name)![0]!,newest.index,IMPLEMENTATION,newest.facts)).toBe(true);}
  await cp(dir,twin,{recursive:true,filter:path=>!path.includes(".gen")&&!path.includes(".leases")});
  const plain=rig(twin);await plain.seal();
  const oracle=await fragments(twin,(await plain.read([])).current.manifest.owners);
  const mine=await fragments(dir,Object.fromEntries(NAMES.map(name=>[name,{fragment:heads.get(name)![0]!.fragment}])));
  expect(mine).toEqual(oracle);
 }finally{rmSync(dir,{recursive:true,force:true});rmSync(twin,{recursive:true,force:true});}
});

test("an edit of one owner is found by the final confirm read, derived and published alone; the other records keep their ids and nothing is read twice",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(6));
  const world=rig(dir);await world.seal();
  const first=await runWholeReadV1({pins:world.pins,parts:world.parts,read:world.read,records:world.records,names:()=>NAMES,implementation:IMPLEMENTATION,by:"test"});
  const before=(await world.records.heads(NAMES)).heads;
  await new Promise(resolve=>setTimeout(resolve,20));await writeFile(join(dir,"pkg/p4/src/index.ts"),'import "@syn/p0";\nexport const edited=1;\n');
  world.reads.length=0;
  const out=await runWholeReadV1({pins:world.pins,parts:world.parts,read:world.read,records:world.records,names:()=>NAMES,implementation:IMPLEMENTATION,by:"test"});
  expect(first.reason).toBe("complete");expect(out.reason).toBe("complete");expect(out.confirmed).toBe(true);expect(world.reads.filter(names=>names.length===NAMES.length).length).toBe(1);
  const sealedManifest=(await world.read([])).current.manifest,parts=await partsOfEnvironmentV1({store:world.parts,env:sealedManifest.env,manifest:{env:"x"}});expect(parts.complete).toBe(true);expect(parts.facts).not.toBe(sealedManifest.factIndex);expect(parts.global).toMatch(/^[0-9a-f]{64}$/u);
  const after=(await world.records.heads(NAMES)).heads;
  for(const name of NAMES.filter(name=>name!=="p4"))expect(after.get(name)![0]!.id).toBe(before.get(name)![0]!.id);
  expect(after.get("p4")![0]!.id).not.toBe(before.get("p4")![0]!.id);for(const name of NAMES.filter(name=>name!=="p4"))expect(after.get(name)![0]!.inputs).toBe(before.get(name)![0]!.inputs);expect(after.get("p4")![0]!.seq).toBe(before.get("p4")![0]!.seq+1);
  expect(world.made.log.length).toBeGreaterThan(0);
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("a cancelled read keeps every owner it finished and the next run derives only the rest; a registry fault re-runs only the owner that failed",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(6));
  const world=rig(dir);await world.seal();
  const fresh=createOwnerRecordStoreV1({fs:createNodeFilePortV1(),root:join(dir,".gen","cancel-records")}),stop=new AbortController();
  const cut=async(names:readonly string[])=>{const result=await world.read(names);if(names.length>0&&names.length<NAMES.length)stop.abort();return result;};
  const cancelled=await runWholeReadV1({pins:world.pins,parts:world.parts,read:cut,records:fresh,names:()=>NAMES,implementation:IMPLEMENTATION,by:"test",batch:2,signal:stop.signal,observeFirst:false});
  expect(cancelled.reason).toBe("cancelled");
  const keptNames=new Set((await fresh.heads(NAMES)).heads.keys()),kept=keptNames.size;expect(kept).toBeGreaterThanOrEqual(2);expect(kept).toBeLessThan(6);
  const target=NAMES.find(name=>!keptNames.has(name))!;world.reads.length=0;let faulted=false;
  const flaky=async(names:readonly string[],signal?:AbortSignal)=>{if(!faulted&&names.length===1&&names[0]===target){faulted=true;throw new Error("Native dependency has no build project owner: pkg/"+target+" (required by p0)");}return world.read(names,signal);};
  const adopted:string[]=[],out=await runWholeReadV1({pins:world.pins,parts:world.parts,read:flaky,records:fresh,names:()=>NAMES,implementation:IMPLEMENTATION,by:"test",batch:1,observeFirst:false,adopt:reason=>{adopted.push(reason);return true;}});
  expect(out.reason).toBe("complete");expect(out.attempts).toBeGreaterThanOrEqual(2);expect(adopted.length).toBe(1);expect(out.failed).toEqual([]);
  const singles=world.reads.filter(names=>names.length===1).flat();expect(singles.filter(name=>name===target).length).toBe(1);
  for(const name of keptNames)expect(singles.includes(name)).toBe(false);
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("production: a whole fresh read behind the sealed generation is answered from the records; an edit is derived once, the repeated reads derive nothing (the observation read starts from the newest overlay manifest) and the next edit costs one owner again",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(6));
  const world=rig(dir);await world.seal();
  const edit=async(name:string,body:string)=>{await new Promise(resolve=>setTimeout(resolve,20));await writeFile(join(dir,"pkg/"+name+"/src/index.ts"),body);};
  const read=async()=>{const before=world.made.log.length,answer:any=await loadGenerationGraphV1(world.host,{policy:"fresh"});expect(answer.stats.served).toBe("records");expect(Object.keys(answer.graph.projects).sort()).toEqual(NAMES);return{answer,derived:world.made.log.length-before};};
  await edit("p4",'import "@syn/p0";\nexport const edited=1;\n');
  const first=await read();expect(first.derived).toBe(1);expect(first.answer.graph.dependencies.some((edge:any)=>edge.source==="p4"&&edge.target==="p0")).toBe(true);
  expect((await read()).derived).toBe(0);expect((await read()).derived).toBe(0);
  await edit("p2",'import "@syn/p1";\nexport const edited=2;\n');
  expect((await read()).derived).toBe(1);expect((await read()).derived).toBe(0);
  const head=(await world.pins.newest())!.head;expect(head).toMatch(/^[0-9a-f]{64}$/u);
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("production: a registry fault of an overlay read is settled at the verifier boundary: only that read runs again, no custody build starts and the edit is derived once",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(6));
  const world=rig(dir);await world.seal();
  const fault=Object.assign(new Error("Native dependency has no build project owner: pkg/p3 (required by p0)"),{registryFault:true});
  let faults=0,settled=0,reads=0;
  const host:any={...world.host,
   withOverlay:async(body:any)=>{reads++;if(faults===0){faults++;throw fault;}return world.host.withOverlay(body);},
   settleRegistry:async(attempt:()=>Promise<unknown>)=>{try{return await attempt();}catch(error){if(error!==fault)throw error;settled++;return attempt();}}};
  await new Promise(resolve=>setTimeout(resolve,20));
  await writeFile(join(dir,"pkg/p4/src/index.ts"),'import "@syn/p0";\nexport const edited=1;\n');
  const custody=world.made.events.filter(event=>event==="builder:wait").length,derived=world.made.log.length;
  const answer:any=await loadGenerationGraphV1(host,{policy:"fresh"});
  expect(answer.stats.served).toBe("records");expect(Object.keys(answer.graph.projects).sort()).toEqual(NAMES);
  expect(faults).toBe(1);expect(settled).toBe(1);expect(reads).toBeGreaterThan(1);
  expect(world.made.events.filter(event=>event==="builder:wait").length).toBe(custody);
  expect(world.made.log.length-derived).toBe(1);
 }finally{rmSync(dir,{recursive:true,force:true});}
});
