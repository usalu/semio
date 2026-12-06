import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdir,mkdtemp,writeFile,rm} from "node:fs/promises";
import {join} from "node:path";
import {fetchRetainedCargoLockV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("retained Cargo fetch requires the same captured lock before and after it runs",async()=>{
 const generated=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!generated)throw Error("Owned retained Cargo test artifacts required");
 const root=await mkdtemp(join(generated,"ret-lock-")),db=new Database(":memory:");
 try{
  const overlay=join(root,"overlay"),cut=join(root,"cut"),lock="Cargo.lock",manifest="package/Cargo.toml",signal=new AbortController().signal;
  await mkdir(overlay);await mkdir(cut);await writeFile(join(cut,lock),fixture.source);
  for(const row of fixture.cases){
   await writeFile(join(overlay,lock),row.change==="before"?fixture.diverged:fixture.source);
   const actions:string[][]=[];
   const run=fetchRetainedCargoLockV1(overlay,cut,manifest,lock,signal,async(args,cwd,current)=>{
    expect(cwd).toBe(overlay);expect(current).toBe(signal);actions.push(args);
    if(row.change==="during")await writeFile(join(overlay,lock),fixture.diverged);
   });
   const accepted=db.query("select ?='none'").values(row.change)[0]![0]===1;
   expect(accepted).toBe(row.accepted);
   if(accepted)await expect(run).resolves.toBeUndefined();else await expect(run).rejects.toThrow();
   expect(actions).toEqual(row.change==="before"?[]:[["fetch","--locked","--manifest-path",manifest]]);
  }
 }finally{db.close();await rm(root,{recursive:true,force:true});}
});
