import {expect,test} from "bun:test";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {runFleetRunCliV1,type RemoteRunCommandPortsV1} from "../../🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🟦️.ts";
import {profileCurrentPhaseV1} from "../../⏱️profile/🟨️.mjs";
import cases from "./🧪️cases.json" with {type:"json"};
import {verifyFleetTestReceiptV1} from "./🟦️.ts";

const worker=process.env.SEMIO_TEST_FLEET_RECEIPT;
test.skipIf(!worker)("the public fleet-run terminal keeps verified human output and the original wire result",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"fleet-receipt-"));
 let receipt:unknown,attempts=0;
 const own:RemoteRunCommandPortsV1={
  scratch:root,registry:join(root,"registry"),progress:()=>{},
  ports:{
   replica:{origin:"requester",cut:async()=>({requester:{segment:1,bytes:1}}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>"cut"},
   candidates:async()=>[{origin:"g1-worker"}],
   openSession:async()=>({endpoint:"http://fixture.invalid",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined}),
   ship:async()=>{attempts++;return {digest:{hash:"a",size_bytes:1},files:1,bytes:1,uploaded:1,repair:async()=>undefined,release:async()=>{}};},
   execute:async()=>({kind:"done",actionResult:{},cached:false,origin:"g1-worker"}),
   read:async()=>({directory:new Map(),files:new Map(),exitCode:0,stderr:Buffer.alloc(0),stdout:Buffer.from(JSON.stringify({
    version:1,kind:"operation",origin:"g1-worker",operation:"test-file",status:"done",exitCode:0,seconds:0.1,tail:{stdout:"",stderr:""},result:receipt
   }))}),
  }
 };
 try{
  for(const file of ["a.rs","b.rs"])writeFileSync(join(root,file),"");
  for(const language of ["en","de"] as const){
   for(const vector of [cases[0]!,cases[4]!,cases[7]!,cases[9]!]){
    receipt=vector.result;
    const args=["run","--on=any","--platform=linux-x64","test-file","--json","a.rs"],output:string[]=[];
    const retained=await runFleetRunCliV1(root,args,{SEMIO_LANGUAGE:language},line=>output.push(line),own);
    const expected=output.splice(0);
    const env={SEMIO_LANGUAGE:language,SEMIO_FLEET_NATIVE_READER:worker!,SEMIO_TOOL_REPO:worker!};
    const native=await runFleetRunCliV1(root,args,env,line=>output.push(line),own);
    expect(native).toBe(retained);expect(native).toBe(vector.verified?0:1);
    expect(output).toEqual(expected);
    expect(JSON.parse(output.at(-1)!)).toEqual(receipt);
    expect(profileCurrentPhaseV1()).toBe("tool.fleet.test-receipt.native.served");
    output.length=0;
    expect(await runFleetRunCliV1(root,args,{...env,SEMIO_FLEET_RUN_WIRE:"1"},line=>output.push(line),own)).toBe(0);
    expect(output).toHaveLength(1);
    expect(JSON.parse(output[0]!)).toMatchObject({operation:"test-file",kind:"done",result:{result:receipt}});
    expect(profileCurrentPhaseV1()).not.toBe("tool.fleet.test-receipt.native.served");
   }
  }
  expect(attempts).toBe(24);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test.skipIf(!worker)("aborting while the worker is pending cannot publish a retained success",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"fleet-receipt-cancel-")),controller=new AbortController();
 try{
  writeFileSync(join(root,"a.rs"),"");
  const environment={SEMIO_FLEET_NATIVE_READER:worker!,SEMIO_TOOL_REPO:worker!};
  const pending=verifyFleetTestReceiptV1(root,["a.rs"],cases[0]!.result,environment,controller.signal);
  queueMicrotask(()=>controller.abort());
  expect(await pending).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the retained verdict matches every neutral receipt case when no native reader is provided",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"fleet-receipt-retained-"));
 try{
  for(const file of ["a.rs","b.rs"])writeFileSync(join(root,file),"");
  for(const {id,requested,result,verified} of cases)expect(await verifyFleetTestReceiptV1(root,requested,result,{},new AbortController().signal),id).toBe(verified);
 }finally{rmSync(root,{recursive:true,force:true});}
});
