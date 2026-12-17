import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "./owned-run.schema.json";
import {runOwnedAcceptanceV1} from "./owned-run";

const validate=new Ajv().compile(schema);
const invocation=(signal:AbortSignal)=>({policy:{version:1 as const,owner:"test",maximumElapsedMilliseconds:0},control:{signal,remainingMilliseconds:()=>null,publish:()=>{},yieldContinuation:async()=>{}},capabilities:{}});
const wait=()=>new Promise<void>(()=>{});
test("completion is admitted only after verified cleanup",async()=>{
 const events:string[]=[];const abort=new AbortController();
 const result=await runOwnedAcceptanceV1(invocation(abort.signal),{open:()=>({closed:Promise.resolve(),requestCancellation:()=>events.push("cancel"),cleanup:async()=>{events.push("cleanup");return true;}})},100,10,50);
 expect(result).toEqual({state:"completed"});expect(validate(result)).toBe(true);expect(events).toEqual(["cleanup"]);
});
test("cancellation and timeout request cooperation before verified cleanup",async()=>{
 for(const kind of ["cancelled","timeout"] as const){
  const events:string[]=[];const abort=new AbortController();
  const promise=runOwnedAcceptanceV1(invocation(abort.signal),{open:()=>({closed:wait(),requestCancellation:()=>events.push("cancel"),cleanup:async()=>{events.push("cleanup");return true;}})},kind==="timeout"?10:100,5,50);
  if(kind==="cancelled")abort.abort();
  const result=await promise;expect(result).toEqual({state:kind});expect(validate(result)).toBe(true);expect(events).toEqual(["cancel","cleanup"]);
 }
});
test("failure, unverifiable cleanup and hung cleanup never claim completion",async()=>{
 const abort=new AbortController();
 for(const [closed,cleanup,state] of [[Promise.reject(Error("fail")),async()=>true,"failed"],[Promise.resolve(),async()=>false,"cleanup-unverified"],[wait(),wait,"cleanup-unverified"]] as const){
  const result=await runOwnedAcceptanceV1(invocation(abort.signal),{open:()=>({closed,requestCancellation:()=>{},cleanup})},10,5,10);expect(result).toEqual({state});expect(validate(result)).toBe(true);
 }
});
test("invalid invocation or cancelled signal never opens a child",async()=>{
 const abort=new AbortController();abort.abort();let opened=false;
 await expect(runOwnedAcceptanceV1(invocation(abort.signal),{open:()=>{opened=true;throw Error();}},10,5,10)).rejects.toBeDefined();
 expect(opened).toBe(false);
});

test.skipIf(process.platform==="win32")("cooperative cancellation reaches a real bounded owned leaf",async()=>{
 const controller=new AbortController();let ready!:()=>void;const started=new Promise<void>(resolve=>{ready=resolve;});
 let observed:number|undefined;
 const outcome=runOwnedAcceptanceV1(invocation(controller.signal),{open:()=>{
  const child=Bun.spawn([process.execPath,"-e",'process.on("SIGTERM",()=>process.exit(0));console.log("ready");setTimeout(()=>process.exit(2),3000)'],{stdout:"pipe",stderr:"ignore"});
  void child.stdout.getReader().read().then(()=>ready());
  const closed=child.exited.then(code=>{observed=code;if(code!==0)throw Error("leaf failed");});
  return {closed,requestCancellation:()=>child.kill("SIGTERM"),cleanup:async()=>{await closed;return observed===0;}};
 }},5000,500,500);
 await started;controller.abort();
 expect(await outcome).toEqual({state:"cancelled"});expect(observed).toBe(0);
});
