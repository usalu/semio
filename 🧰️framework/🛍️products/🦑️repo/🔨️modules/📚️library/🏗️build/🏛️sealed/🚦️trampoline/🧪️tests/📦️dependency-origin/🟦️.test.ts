import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtemp,realpath,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {checkoutSnapshotIdV1,retireCheckoutSnapshotV1,withCheckoutSnapshotV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {withSealedDependencySyncWorkspaceV1} from "../../🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

test("scoped sync uses only a held checkout's matching original working directory",async()=>{
 const origin=await realpath(await mkdtemp(join(tmpdir(),"repo-sealed-dependency-origin-")));let id:string|undefined;
 try{
  await writeFile(join(origin,"source.txt"),"retained\n");
  await withCheckoutSnapshotV1({workspace:origin,entries:["source.txt"],settle:false,churn:"tolerant"},async held=>{
   id=checkoutSnapshotIdV1(held.digest);
   using sqlite=new Database(":memory:");
   const classify=sqlite.query<{verdict:string},[string,string,string]>(`select case when ?1 <> 'retained' or json_extract(?2,'$[0]') <> 'dependencies' or json_extract(?2,'$[1]') <> 'sync' or json_extract(?2,'$[2]') <> '--scope' then 'source' when ?3='origin' then 'origin' else 'refused' end verdict`);
   for(const row of cases){
    const args=row.argv.filter(word=>!word.startsWith("--tool="));
    expect(classify.get(row.source,JSON.stringify(args),row.cwd)?.verdict).toBe(row.expected);
    const root=row.source==="retained"?held.root:origin,cwd=row.cwd==="origin"?origin:join(origin,"foreign");
    let calls=0;
    const run=withSealedDependencySyncWorkspaceV1(root,row.argv,{},new AbortController().signal,async workspace=>{calls++;return workspace;},cwd);
    if(row.expected==="refused"){await expect(run).rejects.toThrow("original working directory");expect(calls).toBe(0);}
    else{expect(await run).toBe(row.expected==="origin"?origin:root);expect(calls).toBe(1);}
   }
  });
 }finally{
  if(id)await retireCheckoutSnapshotV1({workspace:origin,id});
  await rm(origin,{recursive:true,force:true});
 }
});
