/** 🛌️ Contract: a publication that did not get its memory leaves the verified promotion as that typed refusal, wherever in it a stage asked for the memory, and is never recorded as an attempt the content failed.
 * @see ../🏃️promote/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{sealedEntryOfV1}from"../../🟦️.ts";
import{publicationDeferredV1}from"../../🔁️promoter/🎟️capacity/🟦️.ts";
import{promoteVerifiedV1}from"../🏃️promote/🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

for(const where of["the first capture","the restage of an unusable group"])test(`a deferral of ${where} leaves as the typed refusal`,async()=>{
 const root=mkdtempSync(join(tmpdir(),"deferred-"));roots.push(root);
 const repair=where!=="the first capture",pointer=(entry:string)=>({version:1 as const,entry,digest:"a".repeat(64),loader:"b".repeat(64),bytes:1,files:1,promotedAtMs:1,previous:[]});
 if(repair)for(const entry of["door.ts","kernel.ts"]){const held=sealedEntryOfV1(root,entry);mkdirSync(dirname(held.pointer),{recursive:true});writeFileSync(held.pointer,JSON.stringify(pointer(entry)));}
 mkdirSync(sealedEntryOfV1(root,"door.ts").directory,{recursive:true});
 let stages=0;
 const run=promoteVerifiedV1({root,door:"door.ts",kernels:["kernel.ts"],argv:["repo","test-file"],environment:{},say:()=>{},parallel:1,
  stage:async entry=>{if(!repair||++stages>2)throw publicationDeferredV1(989,300);return{status:"fresh",pointer:pointer(entry)};},
  commit:async(_entry,staged)=>staged,discard:()=>{}});
 await expect(run).rejects.toMatchObject({code:"SEMIO_PUBLICATION_DEFERRED"});
 expect(existsSync(join(sealedEntryOfV1(root,"door.ts").directory,"verifications.jsonl"))).toBe(false);
 if(repair)expect(stages).toBe(3);
});
