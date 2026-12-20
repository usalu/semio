import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {runFleetRunCliV1,type RemoteRunCommandPortsV1} from "../../⌨️command/🟦️.ts";
import {runLocalV1} from "../../⌨️command/🏠️local/🟦️.ts";
import {boundRemoteRunV1,remoteDeadlineMillisecondsV1} from "../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./deadline.json" with {type:"json"};

const child=fileURLToPath(new URL("./hang-child.ts",import.meta.url)),schemaPath=fileURLToPath(new URL("../../🧬️schema/🔣️.json",import.meta.url));
const never=()=>new Promise<never>(()=>{});
const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch{return false;}};
const oracle=(phase:string,elapsed:number)=>{
 const run=spawnSync("python3",[fileURLToPath(new URL("./deadline-oracle.py",import.meta.url))],{input:JSON.stringify({schema:schemaPath,operation:fixture.operation,seconds:fixture.seconds,elapsed,phase}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout) as {fault:{code:string;en:string;de:string};graceSeconds:number;phases:string[]};
};

test("the declared grace and phases come from the schema, not from the code",()=>{
 const expected=oracle("start",0);
 expect(schema.policy.deadline.graceSeconds).toBe(expected.graceSeconds);
 expect(schema.policy.deadline.phases).toEqual(expected.phases);
 expect(remoteDeadlineMillisecondsV1(900)).toBe((900+expected.graceSeconds)*1000);
 expect((schema.policy.faults as string[]).includes("deadline")).toBe(true);
});

for(const row of fixture.cases)for(const language of ["en","de"] as const)test(`fleet run ends within its deadline in phase ${row.phase} (${row.id}, ${language})`,async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-fleet-deadline-")),pidFile=join(root,"child.pid");
 let aborted=0;
 const replica={origin:"requester",cut:row.stall==="cut"?never:async()=>({requester:{segment:1,bytes:1}}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>"cut"};
 const execute=async(input:{signal?:AbortSignal;onStage?:(stage:string)=>void})=>{
  if(row.stall==="stalled-after-accept")input.onStage?.("EXECUTING");
  if(!row.honoursAbort)return never();
  return new Promise<never>(resolve=>{input.signal?.addEventListener("abort",()=>{aborted++;resolve({kind:"declined",reason:"cancelled",detail:"cancelled"} as never);},{once:true});});
 };
 const fallback=row.stall==="fallback";
 const ports:RemoteRunCommandPortsV1={
  scratch:root,registry:join(root,"registry"),progress:()=>{},deadline:{milliseconds:fixture.deadlineMilliseconds,settleMilliseconds:fixture.settleMilliseconds},
  ...fallback?{local:async(_argv,input)=>runLocalV1([child,pidFile],input)}:{},
  ports:{
   replica:replica as never,
   candidates:async()=>fallback?[]:[{origin:"worker-0"}],
   openSession:row.stall==="session"?never:async()=>({endpoint:"http://fixture.invalid",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined}),
   ship:async()=>({digest:{hash:"a".repeat(64),size_bytes:1},files:1,bytes:1,uploaded:0,release:async()=>{},repair:async()=>undefined}),
   execute:execute as never,
  },
 };
 const lines:string[]=[],began=Date.now();
 try{
  const code=await runFleetRunCliV1(root,["run","--on=any","--seconds="+fixture.seconds,fixture.operation],{SEMIO_LANGUAGE:language,SEMIO_REPO_BINARY:process.execPath,SEMIO_FLEET_RUN_WIRE:"1"},line=>lines.push(line),ports);
  const took=Date.now()-began;
  expect(code).toBe(2);
  expect(took).toBeLessThan(fixture.maximumTotalMilliseconds);
  expect(took).toBeGreaterThanOrEqual(fixture.deadlineMilliseconds-50);
  const answer=JSON.parse(lines[0]!);
  expect(answer).toMatchObject({version:1,operation:fixture.operation,kind:"fault"});
  const elapsed=Number((language==="en"?/stuck in the phase .+ after (\d+) s/u:/hing nach (\d+) s in der Phase/u).exec(answer.fault[language])?.[1]);
  expect(Math.abs(elapsed-took/1000)).toBeLessThanOrEqual(1);
  expect(answer.fault).toEqual(oracle(row.phase,elapsed).fault);
  if(row.honoursAbort&&!fallback)expect(aborted).toBe(1);
  if(fallback){
   expect(existsSync(pidFile)).toBe(true);
   const pid=Number(readFileSync(pidFile,"utf8"));
   for(let wait=0;wait<40&&alive(pid);wait++)await new Promise(resolve=>setTimeout(resolve,50));
   expect(alive(pid)).toBe(false);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a run that settles by itself is returned unchanged and a late failure of an abandoned run is swallowed",async()=>{
 expect(await boundRemoteRunV1({milliseconds:1000,abort:()=>{},run:async enter=>{enter("upload");return 7;}})).toEqual({kind:"settled",value:7});
 await expect(boundRemoteRunV1({milliseconds:1000,abort:()=>{},run:async()=>{throw Error("boom");}})).rejects.toThrow("boom");
 let fail!:(error:Error)=>void;
 const late=new Promise<never>((_,reject)=>{fail=reject;});
 const stuck=await boundRemoteRunV1({milliseconds:20,settleMilliseconds:20,abort:()=>{},run:async enter=>{enter("download");return late;}});
 fail(Error("late"));
 expect(stuck).toMatchObject({kind:"deadline",phase:"download"});
});
