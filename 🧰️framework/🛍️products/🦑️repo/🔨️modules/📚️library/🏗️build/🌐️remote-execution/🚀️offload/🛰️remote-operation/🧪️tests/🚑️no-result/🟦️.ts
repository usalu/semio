/** 🚑️ Contract: a `test-file` operation that did not exit 0 and names no failed file ends as `no-result`, never `failed`; the requester asks another worker; three such runs in a row take the worker out for 15 minutes. */
import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createRemoteOperationsV1} from "../../👷️worker/🟦️.ts";
import {runFleetRunCliV1} from "../../⌨️command/🟦️.ts";
import diagnostics from "../failure-tail.json" with {type:"json"};

const cut={"g1-m01":{segment:2,bytes:50}};
const request=(origin:string)=>({version:1 as const,kind:"operation" as const,nonce:"1".repeat(32),operation:{id:"test-file",arguments:{paths:["a.ts"],json:true}},target:{kind:"worker" as const,name:origin},cut,language:"en" as const,budget:{seconds:600,memoryMegabytes:768}});
const verdict=(status:string,extra:object={})=>JSON.stringify({version:1,status:status==="passed"?"passed":status==="failed"?"failed":"incomplete",seconds:1,bail:false,counts:{passed:0,failed:0,skipped:0,notRun:1},files:[{file:"a.ts",mode:"plain",table:null,suite:"plain",status,seconds:1,...extra}]});
const fault=verdict("not-run",{notRun:"fault",fault:{exitCode:null,signal:"SIGKILL"},error:"the test program ended without any test result"});

const scratch=async<T>(work:(directory:string)=>Promise<T>):Promise<T>=>{const directory=mkdtempSync(join(tmpdir(),"semio-no-result-"));try{return await work(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const workerOf=(origin:string,directory:string,clock:{ms:number})=>createRemoteOperationsV1({root:directory,replica:{origin,cut:async()=>cut,ready:async()=>({ready:true,detail:"ready"}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>"d"} as never,repo:"/bin/repo",environment:{PATH:"/bin"},capabilities:["test"],available:async()=>20000,waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{},now:()=>clock.ms,directory});

/** Runs one request on the worker with the given exit status and verdict text; returns the answer document or the refusal. */
const answer=async(worker:ReturnType<typeof workerOf>,origin:string,exitCode:number,stdout:string,stderr="")=>{
 const begun=await worker.begin(request(origin),new AbortController().signal);
 if(begun.kind!=="run")return{refused:begun};
 const streams=await begun.finish({exitCode,stdout:new TextEncoder().encode(stdout),stderr:new TextEncoder().encode(stderr)});
 return{refused:undefined,streams,result:JSON.parse(new TextDecoder().decode(streams.stdout)) as {status:string;fault?:{code:string;en:string;de:string}}};
};

test("only a named failed file is failed; a fault, capacity or a missing verdict is no-result in both languages",()=>scratch(async directory=>{
 for(const [exit,stdout,code] of [[1,verdict("failed",{error:"(fail) t"}),"failed"],[3,fault,"no-result"],[3,verdict("not-run",{notRun:"capacity"}),"no-result"],[1,"","no-result"]] as const){
  const {result}=await answer(workerOf("g1-m04",directory,{ms:1}),"g1-m04",exit,stdout);
  expect(result!.fault?.code,stdout).toBe(code);
  if(code==="no-result"){expect(result!.fault!.en).toContain("not a test failure");expect(result!.fault!.de).toContain("kein fehlgeschlagener Test");}
 }
}));

test("no result retains the bounded native compiler diagnostic in both languages",()=>scratch(async directory=>{
 const diagnostic=diagnostics.find(row=>row.name==="a rustc diagnostic with its location survives its command line")!;
 const {result}=await answer(workerOf("g1-m04",directory,{ms:1}),"g1-m04",2,fault,diagnostic.text);
 expect(result?.fault?.code).toBe("no-result");
 for(const message of [result?.fault?.en,result?.fault?.de]){
  expect(message).toContain(diagnostic.tail);
  expect(message).not.toContain("warning: unused import");
  expect(message).not.toContain("process didn't exit successfully");
 }
}));

test("three runs without a result in a row take the worker out for 15 minutes",()=>scratch(async directory=>{
 const clock={ms:1000},worker=workerOf("g1-m04",directory,clock),run=()=>answer(worker,"g1-m04",3,fault);
 for(let at=0;at<3;at++){expect((await run()).refused).toBeUndefined();clock.ms+=1000;}
 expect((await run()).refused).toMatchObject({kind:"refuse",reason:"not-ready"});
 clock.ms+=898_000;
 expect((await run()).refused).toMatchObject({kind:"refuse"});
 clock.ms+=2000;
 expect((await run()).refused).toBeUndefined();
}));

test("capacity never takes a worker out",()=>scratch(async directory=>{
 const worker=workerOf("g1-m04",directory,{ms:1});
 for(let at=0;at<5;at++)expect((await answer(worker,"g1-m04",3,verdict("not-run",{notRun:"capacity"}))).refused).toBeUndefined();
}));

test("the requester asks another worker after no-result and takes that worker's verdict",()=>scratch(async directory=>{
 const workers=["g1-w0","g1-w1"],answers:[number,string][]=[[3,fault],[0,verdict("passed")]],declined:string[]=[];let asked=0,read=new Uint8Array(),exit=0;
 const ports={registry:join(directory,"registry"),scratch:directory,progress:(line:string)=>declined.push(line),ports:{replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},candidates:async()=>workers.map(origin=>({origin})),openSession:async()=>({endpoint:"http://example.test",content:{},instance:"test",executionToken:undefined,workspace:undefined}),ship:async()=>({digest:{hash:"a",size_bytes:1},repair:async()=>{},release:async()=>{}}),lock:undefined,
  execute:async()=>{const at=asked++,ran=await answer(workerOf(workers[at]!,directory,{ms:1}),workers[at]!,answers[at]![0],answers[at]![1]);read=new Uint8Array(ran.streams!.stdout);exit=ran.streams!.exitCode;return{kind:"completed",actionResult:{execution_metadata:{}}};},
  read:async()=>({stdout:Buffer.from(read),stderr:Buffer.from(""),exitCode:exit})}};
 const lines:string[]=[];
 const code=await runFleetRunCliV1(directory,["run","test-file","--on=any","--seconds=600","--json","--","a.ts"],{SEMIO_LANGUAGE:"en",SEMIO_FLEET_RUN_WIRE:"1"},line=>lines.push(line),ports as never);
 const outcome=JSON.parse(lines.at(-1)!) as {kind:string;worker?:string;fault?:{code:string;en:string}};
 expect(asked,JSON.stringify(outcome)).toBe(2);
 expect(outcome).toMatchObject({kind:"done",worker:"g1-w1"});
 expect(code).toBe(0);
 expect(declined.join("\n")).toContain("g1-w0: declined (no-result");
}));
