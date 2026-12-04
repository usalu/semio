import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { runScheduledInvocationV1,runThroughBreaksV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🗓️schedule/🟦️.ts";
import { SCHEDULED_JOB_V1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🎟️ticket/🟦️.ts";
import fixture from "./nested-scheduler-context.json" with {type:"json"};

test("nested scheduled invocations reuse the caller job and signal",async()=>{
 const db=new Database(":memory:");
 try{
  db.run("CREATE TABLE expected(id TEXT, jobId TEXT, aborted INTEGER)");
  for(const row of fixture.cases)db.run("INSERT INTO expected VALUES (?,?,?)",[row.id,row.jobId,+row.aborted]);
  const expected=db.query("SELECT id, jobId, aborted, 1 AS calls, 0 AS shared FROM expected ORDER BY id").all();
  const actual=[];
  for(const row of fixture.cases){
   const controller=new AbortController();
   if(row.aborted)controller.abort();
   const environment={[SCHEDULED_JOB_V1]:row.jobId};
   const store=new Proxy({} as NonNullable<Parameters<typeof runScheduledInvocationV1>[0]["store"]>,{get(){throw Error("nested work entered host scheduler");}});
   let calls=0,jobId="",aborted=0;
   const result=await runScheduledInvocationV1({args:[],fingerprint:row.id,workspace:process.cwd(),environment,signal:controller.signal,store,write(){throw Error("nested work emitted scheduler output");},async work(context){
    calls++;
    jobId=context.jobId;
    aborted=+context.signal.aborted;
    expect(context.signal).toBe(controller.signal);
    context.progress({phase:"fixture",done:1,total:1});
   }});
   expect(result.exit).toBe("ok");
   expect(environment[SCHEDULED_JOB_V1]).toBe(row.jobId);
   actual.push({id:row.id,jobId,aborted,calls,shared:+result.shared});
  }
  expect(actual.sort((a,b)=>a.id.localeCompare(b.id))).toEqual(expected);
 }finally{db.close();}
});

test("the invocation forwards dependency readmission to its owner",async()=>{
 const schema=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🔁️dependencies/🧬️schema/🔣️.json",{with:{type:"json"}});
 const readmission=schema.default.$defs.Readmission.const.exitCode;
 const db=new Database(":memory:");
 try{
  db.run("CREATE TABLE reads (id TEXT, simulatedReadmission INTEGER)");
  for(const row of fixture.readmissions)db.run("INSERT INTO reads VALUES (?,?)",[row.id,+row.readmission]);
  const expected=db.query("SELECT id, 1-simulatedReadmission AS replans, 1-simulatedReadmission AS waits, 2-simulatedReadmission AS runs, simulatedReadmission AS forwarded FROM reads ORDER BY id").all();
  const actual=[];
  for(const row of fixture.readmissions){
   const failure=Object.assign(new Error(row.id),{name:"OwnedCommandFailure",label:"repository:command",outcome:{status:row.readmission?readmission:1,signal:null}});
   let runs=0,replans=0,waits=0;
   const forwarded=await runThroughBreaksV1({first:"original",fingerprintOf:plan=>plan,policy:{breakRetries:1,breakDelayMs:1},language:"en",write(){},async replan(){replans++;return "updated";},async sleep(){waits++;},async run(){
    if(++runs===1)throw failure;
    return {exit:"ok",shared:false};
   }}).then(()=>0,(error:unknown)=>{
    expect(error).toBe(failure);
    return 1;
   });
   actual.push({id:row.id,replans,waits,runs,forwarded});
  }
  expect(actual.sort((a,b)=>a.id.localeCompare(b.id))).toEqual(expected);
 }finally{db.close();}
});
