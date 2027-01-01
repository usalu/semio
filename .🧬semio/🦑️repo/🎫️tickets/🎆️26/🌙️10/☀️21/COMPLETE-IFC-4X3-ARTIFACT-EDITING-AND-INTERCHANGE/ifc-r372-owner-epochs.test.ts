/** 🧪 Verifies simultaneous genesis and uninterrupted immutable owner succession. */
import {expect,test} from "bun:test";
import {mkdtemp,rm,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {claimR372Owner} from "./ifc-r372-owner-epochs.ts";
const root=resolve(import.meta.dirname,"🗑️generated"),first="20261231T000000000Z-1-a",second="20261231T000000000Z-2-b",qualification="20261231T000000000Z-3-c";
test("one owner claims genesis and the stopped winner permits one successor",async()=>{const directory=await mkdtemp(join(root,"r372-owner-test-"));try{const states=new Map([[first,"running"],[second,"running"]]);const readRun=async(id:string)=>({id,state:states.get(id)!,command:"ifc-r372-revised-publisher"});const scope={directory,qualification,registry:"a".repeat(64),plan:"b".repeat(64),implementation:"c".repeat(64),readRun};const claims=await Promise.allSettled([claimR372Owner({...scope,current:first}),claimR372Owner({...scope,current:second})]);const winners=claims.filter(x=>x.status==="fulfilled"&&x.value);expect(winners).toHaveLength(1);const winner=claims[0]!.status==="fulfilled"&&claims[0]!.value?first:second,other=winner===first?second:first;await expect(claimR372Owner({...scope,current:other})).rejects.toThrow();states.set(winner,"failed");expect((await claimR372Owner({...scope,current:other}))?.epoch).toBe(1);states.set(other,"failed");await expect(claimR372Owner({...scope,current:first,registry:"f".repeat(64)})).rejects.toThrow();await writeFile(join(directory,"owner-epochs","epoch-0"),"tampered");await expect(claimR372Owner({...scope,current:first})).rejects.toThrow();}finally{await rm(directory,{recursive:true,force:true});}});

test("a repaired publisher admits only the pinned stopped genesis before claiming succession",async()=>{
 const directory=await mkdtemp(join(root,"r372-owner-repair-"));
 try{
  const states=new Map([[first,"running"],[second,"running"]]);
  const readRun=async(id:string)=>({id,state:states.get(id)!,command:"ifc-r372-revised-publisher"});
  const old={directory,qualification,registry:"a".repeat(64),plan:"b".repeat(64),implementation:"c".repeat(64),readRun};
  expect((await claimR372Owner({...old,current:first}))?.epoch).toBe(0);
  const scope={...old,implementation:"d".repeat(64),current:second};
  await expect(claimR372Owner(scope)).rejects.toThrow();
  const repairedGenesis={owner:first,implementation:old.implementation};
  await expect(claimR372Owner({...scope,repairedGenesis})).rejects.toThrow("Previous owner remains active");
  states.set(first,"failed");
  await expect(claimR372Owner({...scope,repairedGenesis:{...repairedGenesis,owner:second}})).rejects.toThrow();
  expect(await claimR372Owner({...scope,repairedGenesis})).toMatchObject({epoch:1,initialOwner:first});
  states.set(second,"failed");
  states.set(first,"running");
  await expect(claimR372Owner({...old,current:first})).rejects.toThrow();
 }finally{await rm(directory,{recursive:true,force:true});}
});
