/** 🧪 Verifies publication ownership excludes concurrent and unrelated managed runs. */
import {expect,test} from "bun:test";
import {mkdtemp,rm,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {claimIfcReleaseOwner} from "./ifc-prepared-release-owner.ts";

test("the immutable release owner chain accepts only authenticated stopped predecessors",async()=>{
 const directory=await mkdtemp(resolve(import.meta.dirname,"🗑️generated/release-owner-"));
 try{
  const a="20270101T050000000Z-1-a",b="20270101T050000000Z-2-b",states=new Map([[a,"running"],[b,"running"]]);
  const command="ifc-test-owner --publish",scope="a".repeat(64),readRun=async(id:string)=>({id,state:states.get(id)!,command});
  const args={directory,scope,command,readRun};
  const competing=await Promise.allSettled([claimIfcReleaseOwner({...args,owner:a}),claimIfcReleaseOwner({...args,owner:b})]);
  const winners=competing.flatMap((result,i)=>result.status==="fulfilled"&&result.value?[i]:[]);
  expect(winners).toHaveLength(1);
  const old=winners[0]===0?a:b,next=old===a?b:a;
  await expect(claimIfcReleaseOwner({...args,owner:next})).rejects.toThrow("Publication owner remains active");
  states.set(old,"failed");
  await expect(claimIfcReleaseOwner({...args,owner:next,scope:"b".repeat(64)})).rejects.toThrow();
  expect((await claimIfcReleaseOwner({...args,owner:next}))?.index).toBe(1);
  states.set(next,"finished");states.set(old,"running");
  await writeFile(join(directory,"owner-0"),"changed");
  await expect(claimIfcReleaseOwner({...args,owner:old})).rejects.toThrow();
 }finally{await rm(directory,{recursive:true,force:true});}
});
