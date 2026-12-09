import {expect,test} from "bun:test";
import {mkdtemp,readdir,rm,stat,truncate,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import cases from "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🕸️graph/📥️load/💾️owner-checkpoint/🧪️tests/🔣️.json";
import {openOwnerCheckpointV1} from "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🕸️graph/📥️load/💾️owner-checkpoint/🟦️.ts";

const suffix=(index:number)=>{const {owner,targets,inputs}=cases.questions[index]!;return owner+"\0"+JSON.stringify([targets,inputs]);};
const result=(index:number)=>({facts:{project:{name:cases.questions[index]!.owner,targets:{}},files:["manifest-"+index],dependencies:[]},rows:[{kind:"exists"as const,path:"/root/manifest-"+index,fact:true}]});
const port=()=>({check:()=>undefined,yieldContinuation:async()=>undefined,publish:(_paths:readonly string[],_plan:unknown,write:()=>void)=>{write();return true;}});
const fixture=async(body:(directory:string)=>Promise<void>)=>{const directory=await mkdtemp(join(tmpdir(),"owner-torn-"));try{await body(directory);}finally{await rm(directory,{recursive:true,force:true});}};

/** ✂️ A killed worker leaves whole packs or a torn one; a torn tail costs the torn record only. */
test("a torn tail drops only the last record of a pack and never another pack",()=>fixture(async directory=>{
 const writer=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 for(let index=0;index<3;index++)writer.save(suffix(index),result(index));
 expect(writer.flush()).toBe(true);
 const packs=(await readdir(directory)).filter(name=>name.endsWith(".pack")).sort();
 expect(packs.length).toBeGreaterThanOrEqual(3);
 const last=join(directory,packs.at(-1)!);
 await truncate(last,(await stat(last)).size-5);
 const reopened=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 const restored=await Promise.all([0,1,2].map(index=>reopened.read(suffix(index))));
 expect(restored.filter(entry=>entry!==undefined).length).toBe(2);
 expect(restored.slice(0,2).every(entry=>entry!==undefined)).toBe(true);
}));

test("garbage after the last record of a pack does not hide its records",()=>fixture(async directory=>{
 const writer=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 writer.save(suffix(0),result(0));writer.flush();
 const [pack]=(await readdir(directory)).filter(name=>name.endsWith(".pack"));
 const {appendFile}=await import("node:fs/promises");await appendFile(join(directory,pack!),"torn");
 const reopened=await openOwnerCheckpointV1(directory,cases.scope,cases.format,port());
 expect(await reopened.read(suffix(0))).toBeDefined();
}));
