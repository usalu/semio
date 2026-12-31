import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{backgroundPromotionEnvironmentV1,runAdmittedPromotionV1}from"../🟦️.ts";
import{automaticReinstallV1,startImplementationV1}from"../../🟦️.ts";
import fixture from"./🔣️.json" with{type:"json"};
import reinstall from"./🔣️reinstall.json" with{type:"json"};

test("detached promotion requires an independent complete grant before staging",async()=>{
 const original={SEMIO_HOST_CAPACITY_GRANT:"parent",SEMIO_HOST_CAPACITY_PLAN:"parent-plan",SEMIO_HOST_CAPACITY_HANDOVER:"parent-handover",SEMIO_HOST_CAPACITY_REQUESTER:"parent-request",SEMIO_SCHEDULED_JOB:"parent-job",SEMIO_HOST_CAPACITY_DIRECTORY:"/host"},clean=backgroundPromotionEnvironmentV1(original),db=new Database(":memory:");
 try{
  expect(clean).toEqual({SEMIO_HOST_CAPACITY_DIRECTORY:"/host",SEMIO_SEALED_BACKGROUND_PROMOTION:"1"});expect(original.SEMIO_HOST_CAPACITY_GRANT).toBe("parent");
  for(const row of fixture.cases){let calls=0;const action=runAdmittedPromotionV1(clean,4096,async body=>body({bypassed:row.bypassed,reservedMegabytes:row.reserved,environment:{SEMIO_HOST_CAPACITY_GRANT:"new"}}),async actual=>{calls++;expect(actual.SEMIO_HOST_CAPACITY_GRANT).toBe("new");return "done";});
   if(row.runs)await expect(action).resolves.toBe("done");else await expect(action).rejects.toThrow();
   const oracle=db.query("select ?1=0 and ?2>=4096 as runs").get(Number(row.bypassed),row.reserved) as {runs:number};expect(Boolean(oracle.runs)).toBe(row.runs);expect(calls).toBe(Number(row.runs));
  }
  let called=false;await expect(runAdmittedPromotionV1(clean,4096,async()=>{throw Error("not admitted");},async()=>{called=true;})).rejects.toThrow("not admitted");expect(called).toBe(false);
 }finally{db.close();}
});

test("refused detached promotion performs no source stage",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-promotion-")),before=process.exitCode;let stages=0,admissions=0;
 try{await startImplementationV1(root,["fleet","status"],{SEMIO_REPO_SEAL:"promote",SEMIO_SEALED_BACKGROUND_PROMOTION:"1"},{entry:"fixture",backgroundAdmission:async()=>{admissions++;throw Error("capacity refused");},promote:async()=>{stages++;throw Error("unexpected stage");}});expect(admissions).toBe(1);expect(stages).toBe(0);expect(process.exitCode).toBe(1);}finally{process.exitCode=before??0;rmSync(root,{recursive:true,force:true});}
});

test("only the exact automatic reinstall reserves before promotion",async()=>{
 using db=new Database(":memory:");for(const row of reinstall){const oracle=db.query("select ?1='heal' and ?2='run' and ?3='repo-mcp:install' and ?4=2 as yes"),words=row.argv[0]==="repo"?row.argv.slice(1):row.argv;expect(automaticReinstallV1(row.argv,{SEMIO_REPO_INSTALL_SOURCE:row.source})).toBe(row.automatic);expect(Boolean((oracle.get(row.source,words[0]??"",words[1]??"",words.length)as{yes:number}).yes)).toBe(row.automatic);}
 const root=mkdtempSync(join(tmpdir(),"semio-reinstall-")),before=process.exitCode;
 try{for(const refuse of [true,false]){const events:string[]=[],environment={SEMIO_REPO_INSTALL_SOURCE:"heal"};await startImplementationV1(root,["run","repo-mcp:install"],environment,{entry:"fixture",backgroundAdmission:async(env,_memory,body)=>{events.push("admit");if(refuse)throw Error("capacity refused");try{return await body({...env,SEMIO_HOST_CAPACITY_GRANT:"issued"});}finally{events.push("release");}},promote:async(_root,_entry,env)=>{events.push("promote:"+env.SEMIO_HOST_CAPACITY_GRANT);return{status:"blocked",pointer:{digest:"a".repeat(64)}};}});expect(process.exitCode).toBe(75);expect(events).toEqual(refuse?["admit"]:["admit","promote:issued","release"]);}
  let stages=0;await startImplementationV1(root,["run","repo-mcp:install"],{SEMIO_REPO_INSTALL_SOURCE:"heal",SEMIO_REPO_SEAL:"promote"},{entry:"fixture",backgroundAdmission:async()=>{throw Error("capacity refused");},promote:async()=>{stages++;throw Error("unexpected");}});expect(process.exitCode).toBe(75);expect(stages).toBe(0);
  let manualAdmissions=0;await startImplementationV1(root,["run","repo-mcp:install"],{SEMIO_REPO_INSTALL_SOURCE:"manual"},{entry:"fixture",backgroundAdmission:async()=>{manualAdmissions++;throw Error("unexpected");},promotionCapacity:(env,_write,signal,work)=>work(env,signal??new AbortController().signal),promote:async()=>{stages++;return{status:"blocked",pointer:{digest:"a".repeat(64)}};}});expect(manualAdmissions).toBe(0);expect(stages).toBe(1);
 }finally{process.exitCode=before??0;rmSync(root,{recursive:true,force:true});}
});
