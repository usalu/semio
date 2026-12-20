import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {chmodSync,cpSync,existsSync,mkdirSync,mkdtempSync,readdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {captureCheckoutSnapshotV1,checkoutSnapshotProtocolV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {makeTestTreeWritableV1} from "../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {requireRetainedRustExecutablePlanV1,withRetainedRustWorkerSourceV1,type IssuedRetainedRustExecutablePlanV1} from "../📸️retained/👷️worker/🟦️.ts";
import fixture from "./retained-worker.json" with {type:"json"};

test("retained Rust source authority spans exact selection and refuses unrecorded or changed evidence",async()=>{
 const sql=new Database(":memory:");
 try{
  for(const row of fixture.cases){
   const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"rt-")),controller=new AbortController();
   const put=(path:string,bytes:string)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,bytes);};
   const change=(file:string)=>{chmodSync(file,0o600);writeFileSync(file,"changed");};
   let callback=false,selected=false,outcome="refused",selectAfter:(()=>Promise<unknown>)|undefined,issuedPlan:IssuedRetainedRustExecutablePlanV1|undefined;
   try{
    put(join(root,"Cargo.toml"),"[workspace]");
    put(join(root,"m","Cargo.toml"),"[package]");
    put(join(root,"m","lib.rs"),"source");
    const cut=await captureCheckoutSnapshotV1({workspace:root,entries:["Cargo.toml","m"],settle:false,retention:{minimumFreeBytes:0}});
    const holderDirectory=join(dirname(cut.root),checkoutSnapshotProtocolV1().holdersName,cut.id);
    const holders=()=>existsSync(holderDirectory)?readdirSync(holderDirectory).sort():[];
    const before=holders();
    const file=join(cut.root,"m","lib.rs"),excluded=join(cut.root,"target","local.rs");
    if(row.member==="excluded")put(excluded,"untracked");
    const manifest=row.member==="manifest-excluded"?"target/Cargo.toml":"Cargo.toml";
    if(row.member==="manifest-excluded")put(join(cut.root,manifest),"[workspace]");
    if(row.change==="before")change(file);
    if(row.change==="origin")change(join(root,"m","lib.rs"));
    if(row.change==="abort-before")controller.abort();
    const digest=row.digest==="exact"?cut.digest:"f".repeat(64),signal=controller.signal;
    try{
     await withRetainedRustWorkerSourceV1(root,{version:1,digest,manifest,package:"sample",target:{kind:"lib"},filter:"case"},signal,async scope=>{
      callback=true;
      expect(holders().filter(name=>!before.includes(name)).length,row.id).toBe(1);
      const metadata={workspace_root:scope.root,workspace_members:["sample"],packages:[{
       id:"sample",name:"sample",manifest_path:join(scope.root,"m","Cargo.toml"),
       targets:[{kind:["lib"],name:"sample",src_path:row.member==="excluded"?join(scope.root,"target","local.rs"):row.kind==="directory"?join(scope.root,"m"):join(scope.root,"m","lib.rs"),test:true}],
      }]};
      selectAfter=()=>scope.select(metadata);
      expect((await selectAfter()) as unknown,row.id).toMatchObject({binary:"sample"});
      issuedPlan=await scope.selectExecutable(metadata);
      await requireRetainedRustExecutablePlanV1(issuedPlan,root);
      await expect(requireRetainedRustExecutablePlanV1(issuedPlan,join(root,"other")),row.id).rejects.toThrow();
      await expect(requireRetainedRustExecutablePlanV1({...issuedPlan},root),row.id).rejects.toThrow();
      expect(issuedPlan.arguments,row.id).toEqual(["test","--manifest-path",scope.manifest,"--offline","--locked","-p","sample","--lib","--no-run","--message-format=json"]);
      selected=true;
      if(row.change==="after")change(file);
      if(row.change==="replace"){
       const displaced=cut.root+"-displaced";
       renameSync(cut.root,displaced);
       cpSync(displaced,cut.root,{recursive:true});
      }
      if(row.change==="abort")controller.abort();
     });
     outcome="completed";
    }catch{if(signal.aborted)outcome="cancelled";}
    const expected=sql.query("select (?1='exact' and ?2 not in ('before','abort-before') and ?3<>'manifest-excluded') as callback, (?1='exact' and ?2 not in ('before','abort-before') and ?3='captured' and ?4='file') as selected, case when ?2 in ('abort','abort-before') then 'cancelled' when ?1<>'exact' or ?2 in ('before','after','replace') or ?3<>'captured' or ?4<>'file' then 'refused' else 'completed' end as outcome").get(row.digest,row.change,row.member,row.kind);
    expect(expected,row.id).toEqual({callback:Number(row.callback),selected:Number(row.selected),outcome:row.outcome});
    expect({callback,selected,outcome},row.id).toEqual({callback:row.callback,selected:row.selected,outcome:row.outcome});
    if(selectAfter)await expect(selectAfter(),row.id).rejects.toThrow();
    if(issuedPlan)await expect(requireRetainedRustExecutablePlanV1(issuedPlan,root),row.id).rejects.toThrow();
    expect(holders(),row.id).toEqual(before);
   }finally{makeTestTreeWritableV1(root);rmSync(root,{recursive:true,force:true});}
  }
 }finally{sql.close();}
});
