import{afterAll,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,readdirSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

/** 🔀️ Two selections that alternate over the same owners (A, B, A, B) each keep their own record of an owner: the name of a record carries the owner and the facts of the selection, so the third and fourth run find the records of the first two and infer nothing. */
test("selections that alternate over the same owners keep both records and infer 0 from the third run on",async()=>{
 const root=mkdtempSync(join(realpathSync(tmpdir()),"observation-alternate-"));roots.push(root);
 mkdirSync(join(root,"src"),{recursive:true});mkdirSync(join(root,"inference","np"),{recursive:true});
 for(let index=0;index<12;index++)writeFileSync(join(root,"src",`${index}.txt`),`source ${index}`);
 await Bun.sleep(2100);
 const run=async(suffix:string)=>{const child=Bun.spawn([process.execPath,join(import.meta.dir,"🏃️attempt.ts"),root,"12",suffix],{stdout:"pipe",stderr:"inherit"});const calls=JSON.parse(await new Response(child.stdout).text()) as number[];await child.exited;return calls.length;};
 expect([await run("-a"),await run("-b"),await run("-a"),await run("-b")]).toEqual([12,12,0,0]);
 expect(readdirSync(join(root,"inference","np")).filter(name=>name.endsWith(".json")).length).toBe(24);
},180000);
