import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {cargoPlanInWorkerV1} from "../../../🧭️invocation/🗓️schedule/🦀️fingerprint/🟦️.ts";
import {commandFingerprintV1,runSingleFlightCommandV1} from "../../../🧭️invocation/🗓️schedule/🟦️.ts";
import {withCommandFingerprintCapacityV1} from "../../../🌡️host-capacity/🟦️.ts";
import {SCHEDULED_JOB_V1} from "../../🎟️ticket/🟦️.ts";
import {createFileSchedulerStoreV1} from "../../💾️store/🟦️.ts";
import {SCHEDULER_POLICY_V1} from "../../🟦️.ts";
import cases from "./fingerprint-admission.json" with {type:"json"};

const scratch=()=>mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"input-grant-"));

test.each(cases)("command fingerprint admission for $name",async row=>{
 const directory=scratch();
 try{
  using database=new Database(":memory:");
  const expected=database.query<{requests:number;reads:number;runs:number;exit:number|null},[number,string|null,string]>(
   `SELECT NOT (?1 OR ?2 IS 'before') AS requests,
           NOT (?1 OR ?2 IS 'before' OR ?3 <> 'grant') AS reads,
           (?2 IS NULL AND ?3 <> 'refuse') AS runs,
           CASE WHEN ?2 IS NOT NULL THEN 130 WHEN ?3 = 'refuse' THEN NULL ELSE 0 END AS exit`,
  ).get(Number(row.nested),row.cancel,row.admission);
  expect(expected).toEqual({requests:row.requests,reads:row.reads,runs:row.runs,exit:row.exit});
  const store=createFileSchedulerStoreV1(join(directory,".cache"),{...SCHEDULER_POLICY_V1,pollMs:5},{host:()=>({budgetMegabytes:4096})});
  const environment:NodeJS.ProcessEnv={HOME:directory,SEMIO_BUILD_TOOL:"nx",SEMIO_LANGUAGE:"en"};
  const controller=new AbortController();
  if(row.nested)environment[SCHEDULED_JOB_V1]="fixture-parent";
  if(row.cancel==="before")controller.abort();
  const refused=new Error("input admission refused");
  let requests=0,reads=0,runs=0,held=false;
  const activeClasses=()=>store.transact(state=>({events:[],result:Object.values(state.jobs)
   .filter(job=>job.status==="running").map(job=>job.class)}));
  const exit=await runSingleFlightCommandV1({
   args:["capacity","run","--memory=128","--","fixture"],cwd:directory,environment,write:()=>undefined,
   signal:controller.signal,store,
   fingerprintCapacity:async(input,read)=>{
    requests++;
    expect(input.megabytes).toBe(128);
    if(row.admission==="refuse")throw refused;
    if(row.admission==="unfunded")return undefined;
    held=true;
    try{return await read(input.signal!);}
    finally{held=false;}
   },
   fingerprint:async(cwd,policy,signal)=>{
    reads++;
    expect(held).toBe(true);
    expect(policy.fingerprintEntries).toBe(12500);
    expect(await activeClasses()).toEqual([]);
    if(row.cancel==="during")controller.abort();
    return commandFingerprintV1(cwd,policy,signal);
   },
   run:async()=>{
    runs++;
    expect(held).toBe(false);
    expect(await activeClasses()).toEqual(row.nested?[]:["compile"]);
    return 0;
   },
  }).catch(error=>{expect(error).toBe(refused);return null;});
  expect({requests,reads,runs,exit}).toEqual(expected!);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("disabled capacity issues no working-directory read",async()=>{
 const directory=scratch();
 try{
  const result=await withCommandFingerprintCapacityV1({environment:{SEMIO_HOST_CAPACITY:"off",SEMIO_LANGUAGE:"en"},
   megabytes:128,directory,write:()=>undefined},async()=>{throw Error("unfunded inspection");});
  expect(result).toBeUndefined();
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("Cargo plans source and closure together and drains the worker on cancellation",async()=>{
 const directory=scratch(),crate=join(directory,"crate"),source=join(crate,"src","lib.rs"),args=["cargo","--","test","-p","example"];
 const environment={HOME:directory,SEMIO_LANGUAGE:"en",SEMIO_HOST_CAPACITY_DIRECTORY:join(directory,".cache")};
 try{
  mkdirSync(join(crate,"src"),{recursive:true});
  writeFileSync(join(directory,"Cargo.toml"),'[workspace]\nmembers=["crate"]\n');
  writeFileSync(join(crate,"Cargo.toml"),'[package]\nname="example"\nversion="0.1.0"\n');
  writeFileSync(source,"pub fn example() {}");
  const original=await cargoPlanInWorkerV1(directory,directory,args,environment);
  writeFileSync(source,"pub fn example() -> bool { true }");
  const edited=await cargoPlanInWorkerV1(directory,directory,args,environment);
  expect(original.fingerprint).toMatch(/^[a-f0-9]{64}$/u);
  expect(edited.fingerprint).not.toBe(original.fingerprint);
  expect(edited.estimate).toEqual(original.estimate);
  const controller=new AbortController(),pending=cargoPlanInWorkerV1(directory,directory,args,environment,controller.signal);
  controller.abort(Error("planning cancelled"));
  await expect(pending).rejects.toThrow("planning cancelled");
 }finally{rmSync(directory,{recursive:true,force:true});}
});
