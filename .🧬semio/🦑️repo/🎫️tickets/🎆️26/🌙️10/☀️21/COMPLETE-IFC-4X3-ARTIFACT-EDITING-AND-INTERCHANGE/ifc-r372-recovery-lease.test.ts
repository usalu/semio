/** 🧪 Exercises competing immutable epochs and interrupted recovery owners. */
import {expect,test} from "bun:test";
import {mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {claimR372RecoveryEpoch} from "./ifc-r372-recovery-lease.ts";

const generated=resolve(import.meta.dirname,"🗑️generated"),original="20261231T000000000Z-1-a",first="20261231T000000000Z-2-b",second="20261231T000000000Z-3-c",third="20261231T000000000Z-4-d",qualification="20261231T000000000Z-5-e";
test("two live contenders cannot both claim an epoch and a stopped winner can be resumed",async()=>{
 const directory=await mkdtemp(join(generated,"r372-epoch-test-"));
 try{
  const states=new Map([[original,"failed"],[first,"running"],[second,"running"],[third,"running"]]);
  const readRun=async(id:string)=>{await Promise.resolve();return{id,state:states.get(id)!,command:id===original?"repo ifc-r372-qualify-publish --apply":"repo ifc-r372-recovery-sidecar --resume"};};
  const base={directory,journalPin:"a".repeat(64),qualification,registry:"b".repeat(64),originalPublisher:original,readRun};
  const contenders=await Promise.allSettled([claimR372RecoveryEpoch({...base,current:first}),claimR372RecoveryEpoch({...base,current:second})]);
  const wins=contenders.flatMap(result=>result.status==="fulfilled"&&result.value?[result.value]:[]);
  expect(wins).toHaveLength(1);expect(wins[0]!.epoch).toBe(0);
  const old=JSON.parse(await readFile(join(directory,"epochs/epoch-0"),"utf8"));
  await expect(claimR372RecoveryEpoch({...base,current:third})).rejects.toThrow(/active/);
  states.set(old.owner,"failed");
  expect((await claimR372RecoveryEpoch({...base,current:third}))?.epoch).toBe(1);
  states.set(third,"failed");
  await writeFile(join(directory,"epochs/epoch-0"),"tampered");
  await expect(claimR372RecoveryEpoch({...base,current:second})).rejects.toThrow();
 }finally{await rm(directory,{recursive:true,force:true});}
});
test("a missing or altered prior epoch cannot be skipped",async()=>{
 const directory=await mkdtemp(join(generated,"r372-epoch-test-"));
 try{
  const readRun=async(id:string)=>({id,state:id===original?"failed":"running",command:id===original?"ifc-r372-qualify-publish":"ifc-r372-recovery-sidecar"});
  const base={directory,journalPin:"a".repeat(64),qualification,registry:"b".repeat(64),originalPublisher:original,current:first,readRun};
  await claimR372RecoveryEpoch(base);
  await writeFile(join(directory,"epochs/epoch-2"),"orphan");
  await expect(claimR372RecoveryEpoch({...base,current:second})).rejects.toThrow(/chain/);
 }finally{await rm(directory,{recursive:true,force:true});}
});
