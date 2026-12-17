import {expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {remoteRunArgumentsV1,runFleetRunCliV1,type RemoteRunCommandPortsV1} from "../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../../🧪️tests/native-source-vectors.json" with {type:"json"};
import checkoutSchema from "../../../🔬️checkout-test/🧬️schema/🔣️.json" with {type:"json"};
import platformCases from "./platforms.json" with {type:"json"};
import receiptCases from "./test-file-receipts.json" with {type:"json"};
import nativeArguments from "./native-arguments.json" with {type:"json"};
import nativeArgumentsLaw from "../🧬️native-arguments.json" with {type:"json"};

test("dashboard native vectors match the retained catalogue parser",()=>{
 const valid=new Ajv({strict:false}).compile(nativeArgumentsLaw.result);
 for(const row of nativeArguments.cases){
  if(row.result===null)continue;
  expect(valid(row.result)).toBe(true);
  expect(remoteRunArgumentsV1(row.args)).toMatchObject({id:"test-file",target:{kind:"worker",name:row.result.worker},arguments:{paths:[row.result.path]}});
 }
});

test("fleet run forwards a closed native-source request only with wire output and a matching test",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-native-source-issuer-"));
 const requests:Record<string,unknown>[]=[],lines:string[]=[];
 const own:RemoteRunCommandPortsV1={scratch:root,registry:join(root,"registry"),progress:()=>{},ports:{
  replica:{origin:"requester",cut:async()=>({requester:{segment:1,bytes:1}}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>"cut"},
  candidates:async()=>[{origin:"g1-m04"}],
  openSession:async()=>({endpoint:"http://fixture.invalid",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined}),
  ship:async({spec})=>{
   const path=spec.files.values().next().value;
   if(!path)throw Error("Missing staged request");
   requests.push(JSON.parse(readFileSync(path,"utf8")));
   return {declined:"infrastructure",detail:"fixture"} as const;
  }
 }};
 const validate=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/NativeSourceRequest"});
 const args=["run","--on=g1-m04","--platform=linux-x64","test-file","--json","a.rs"];
 const env={SEMIO_LANGUAGE:"en",SEMIO_FLEET_RUN_WIRE:"1"};
 const write=(line:string)=>lines.push(line);
 try{
  for(const vector of vectors.cases){
   expect(validate(vector.value),vector.name).toBe(vector.valid);
   const count=requests.length;
   expect(await runFleetRunCliV1(root,args,{...env,SEMIO_FLEET_NATIVE_SOURCE:JSON.stringify(vector.value)},write,own)).toBe(2);
   expect(requests,vector.name).toHaveLength(count+Number(vector.valid));
   expect(JSON.parse(lines.pop()!).fault.code).toBe(vector.valid?"unavailable":"refused-argument");
   if(vector.valid)expect(requests.at(-1)?.nativeSource).toEqual(vector.value);
  }
  const value=JSON.stringify(vectors.cases[0]!.value);
  expect(await runFleetRunCliV1(root,args,{SEMIO_LANGUAGE:"en",SEMIO_FLEET_NATIVE_SOURCE:value},write,own)).toBe(2);
  expect(lines.pop()).toContain("SEMIO_FLEET_NATIVE_SOURCE");
  expect(await runFleetRunCliV1(root,args,{...env,SEMIO_FLEET_NATIVE_SOURCE:"{"},write,own)).toBe(2);
  expect(JSON.parse(lines.pop()!).fault.code).toBe("refused-argument");
  const wrongPlatform=args.map(arg=>arg==="--platform=linux-x64"?"--platform=win32-x64":arg);
  expect(await runFleetRunCliV1(root,wrongPlatform,{...env,SEMIO_FLEET_NATIVE_SOURCE:value},write,own)).toBe(2);
  expect(JSON.parse(lines.pop()!).fault.code).toBe("refused-argument");
  expect(requests).toHaveLength(1);
  expect(await runFleetRunCliV1(root,args,env,write,own)).toBe(2);
  expect(requests).toHaveLength(2);
  expect(requests[1]).not.toHaveProperty("nativeSource");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("direct test-file requires verified worker results while wire preserves transport status",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-fleet-test-result-")),lines:string[]=[],diagnostics:string[]=[];
 let result:unknown,request:unknown,structured=false;
 const own:RemoteRunCommandPortsV1={scratch:root,registry:join(root,"registry"),progress:line=>diagnostics.push(line),ports:{replica:{origin:"requester",cut:async()=>({requester:{segment:1,bytes:1}}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>"cut"},candidates:async()=>[{origin:"g1-m04"}],fleetWorkers:async()=>({own:"requester",workers:[{origin:"g1-m04",properties:[{name:"OSFamily",value:"linux"},{name:"Arch",value:"amd64"}],concurrency:1,running:0,draining:false}]}),openSession:async()=>({endpoint:"http://fixture.invalid",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined}),ship:async({spec})=>{
  const file=spec.files.values().next().value;
  if(file===undefined)throw Error("Missing staged test-file request");
  const envelope=JSON.parse(readFileSync(file,"utf8"));
  request=envelope;
  structured=envelope.operation.arguments.json===true;
  return {digest:{hash:"a",size_bytes:1},files:1,bytes:1,uploaded:1,repair:async()=>undefined,release:async()=>{}};
 },execute:async()=>({kind:"done",actionResult:{},cached:false,origin:"host-1"}),read:async()=>({directory:new Map(),files:new Map(),exitCode:0,stderr:Buffer.alloc(0),stdout:Buffer.from(JSON.stringify({version:1,kind:"operation",origin:"g1-m04",operation:"test-file",status:"done",exitCode:0,seconds:1,tail:{stdout:structured?"":receiptCases.human.tail,stderr:""},result:structured?result:undefined}))})}};
 writeFileSync(join(root,"a.rs"),"");writeFileSync(join(root,"b.rs"),"");
 const args=["run","--on=g1-m04","test-file","--json","a.rs"],row={file:"a.rs",mode:"cargo",table:null,suite:"unit",status:"passed",seconds:0.1,pass:1,fail:0};
 try{
  const oracle=new Ajv().compile({type:"object",required:["status","unverified"],properties:{status:{const:"passed"},unverified:{const:false}}});
  for(const {status,unverified,expected} of receiptCases.cases){
   expect(oracle({status,unverified})?0:1).toBe(expected);
   result={version:1,status:"passed",seconds:1,bail:false,counts:{passed:Number(status==="passed"),failed:0,skipped:Number(status==="skipped"),notRun:Number(status==="not-run")},files:[{...row,status,...unverified?{unverified:[{kind:"managed",id:"rust"}]}:{}}]};
   lines.length=0;expect(await runFleetRunCliV1(root,args,{SEMIO_LANGUAGE:"en"},line=>lines.push(line),own),status).toBe(expected);expect(JSON.parse(lines.at(-1)!)).toEqual(result);
  }
  const good={version:1,status:"passed",seconds:1,bail:false,counts:{passed:1,failed:0,skipped:0,notRun:0},files:[row]};
  const validRequest=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/Request"});
  for(const [language,{diagnostic,summary}] of Object.entries(receiptCases.human.languages)){
   lines.length=0;diagnostics.length=0;result=good;
   expect(await runFleetRunCliV1(root,receiptCases.human.args,{SEMIO_LANGUAGE:language},line=>lines.push(line),own),language).toBe(0);
   expect(validRequest(request)).toBe(true);
   expect(request).toMatchObject({operation:{arguments:{paths:["a.rs"],json:true}}});
   expect(diagnostics).toEqual([]);
   expect(lines.at(-1)).toContain(summary);
   result=undefined;
   expect(await runFleetRunCliV1(root,receiptCases.human.args,{SEMIO_LANGUAGE:language},()=>{},own),language).toBe(1);
   expect(diagnostics).toEqual([diagnostic]);
  }
  for(const [name,value,expected] of [["empty",{...good,files:[]},1],["wrong",{...good,files:[{...row,file:"b.rs"}]},1],["duplicate",{...good,counts:{...good.counts,passed:2},files:[row,row]},1],["counts",{...good,counts:{...good.counts,passed:2}},1],["multiple suites",{...good,counts:{...good.counts,passed:2},files:[row,{...row,suite:"integration"}]},0]] as const){
   result=value;lines.length=0;expect(await runFleetRunCliV1(root,args,{SEMIO_LANGUAGE:"en"},line=>lines.push(line),own),name).toBe(expected);expect(JSON.parse(lines.at(-1)!)).toEqual(result);
  }
  const two=[...args,"b.rs"];result=good;expect(await runFleetRunCliV1(root,two,{SEMIO_LANGUAGE:"en"},line=>lines.push(line),own),"missing second path").toBe(1);
  result={...good,counts:{...good.counts,passed:2},files:[row,{...row,file:"b.rs"}]};expect(await runFleetRunCliV1(root,two,{SEMIO_LANGUAGE:"en"},line=>lines.push(line),own),"both paths").toBe(0);
  lines.length=0;expect(await runFleetRunCliV1(root,args,{SEMIO_LANGUAGE:"en",SEMIO_FLEET_RUN_WIRE:"1"},line=>lines.push(line),own)).toBe(0);expect(JSON.parse(lines.at(-1)!).kind).toBe("done");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("platform refusal names the canonical values in both languages",()=>{
 const oracle=new Ajv().compile(checkoutSchema.definitions.ExecutionPlatform);
 for(const row of platformCases.cases){
  expect(oracle(row.value),row.value).toBe(row.valid);
  const args=["run","--on=g1-m04","--platform",row.value,"graph"];
  if(row.valid)expect<string|undefined>(remoteRunArgumentsV1(args).platform).toBe(row.value);
  else{try{remoteRunArgumentsV1(args);throw Error("accepted invalid platform");}catch(error){const message=String(error);expect(message).toContain("Unsupported platform");expect(message).toContain("Nicht unterstützte Plattform");for(const value of checkoutSchema.definitions.ExecutionPlatform.enum)expect(message).toContain(value);}}
 }
});

test("when no worker is ready the operation runs locally with a reason line in the language asked for, and any other refusal stays a refusal",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-fallback-"));
 const base:RemoteRunCommandPortsV1=({scratch:root,registry:join(root,"registry"),progress:()=>{},ports:{
  replica:{origin:"requester",cut:async()=>({requester:{segment:1,bytes:1}}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>"cut"},
  candidates:async()=>[],
  openSession:async()=>({endpoint:"http://fixture.invalid",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined}),
 }});
 try{
  for(const language of ["en","de"] as const){
   const lines:string[]=[],notices:string[]=[],calls:(readonly string[])[]=[];
   const own:RemoteRunCommandPortsV1={...base,progress:line=>notices.push(line),local:async argv=>{calls.push(argv);return{exitCode:0,stdout:"local ok\n",stderr:""};}};
   expect(await runFleetRunCliV1(root,["run","--on=any","doctor"],{SEMIO_LANGUAGE:language},line=>lines.push(line),own),language).toBe(0);
   expect(calls).toEqual([["doctor"]]);
   expect(notices.join("\n")).toContain(language==="en"?"running locally instead":"läuft stattdessen lokal");
   expect(notices.join("\n")).not.toContain(language==="en"?"lokal":"locally");
   expect(lines.join("\n")).toContain("local ok");
  }
  const wire:string[]=[];
  expect(await runFleetRunCliV1(root,["run","--on=any","doctor"],{SEMIO_LANGUAGE:"en",SEMIO_FLEET_RUN_WIRE:"1"},line=>wire.push(line),{...base,local:async()=>({exitCode:3,stdout:"",stderr:"bad"})})).toBe(0);
  expect(JSON.parse(wire[0]!)).toMatchObject({kind:"done",worker:"local",result:{status:"failed",exitCode:3,origin:"local",operation:"doctor"}});
  const off:string[]=[];
  expect(await runFleetRunCliV1(root,["run","--on=any","doctor"],{SEMIO_LANGUAGE:"en",SEMIO_FLEET_RUN_FALLBACK:"off"},line=>off.push(line),{...base,local:async()=>{throw Error("no fallback was asked for");}})).toBe(2);
  expect(off.join("\n")).toContain("no ready checkout candidate");
  const refused:string[]=[];
  expect(await runFleetRunCliV1(root,["run","--on=g1-m04","doctor"],{SEMIO_LANGUAGE:"en"},line=>refused.push(line),{...base,ports:{...base.ports,candidates:async()=>[{origin:"g1-m04"}],ship:async()=>({declined:"infrastructure",detail:"x"}) as const},local:async()=>{throw Error("a declined run is not a missing worker");}})).not.toBe(0);
 }finally{rmSync(root,{recursive:true,force:true});}
});
