import {remoteExecutionAvailableMegabytesV1} from "../../../🌡️load/🟦️.ts";
import immediateRevision from "./zero-wait-revision.json" with {type:"json"};
import {afterEach,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {decodeProtobufV1,encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import type {RemoteExecutionDigestV1} from "../../../🟦️.ts";
import {executeRemoteExecutionActionV1} from "../../../👷️worker/🟦️.ts";
import {selectRemoteExecutionSandboxV1} from "../../../🔒️sandbox/🟦️.ts";
import type {OffloadSessionV1} from "../../🟦️.ts";
import type {executeOffloadV1} from "../../🔌️client/🟦️.ts";
import type {TestFileNeedsOutcomeV1} from "../../../../🔬️test-file/🧰️needs/🟦️.ts";
import {stagedTextDigestV1} from "../🧾️text/🟦️.ts";
import {checkoutTestFaultOfV1,checkoutTestUnmetOfV1,followCheckoutTestChunksV1,offloadCheckoutTestV1} from "../🔌️client/🟦️.ts";
import {openNativeCheckoutOutputV1} from "../🌊️stream/🟦️.ts";
import {checkoutTestGateV1,checkoutTestLoadPerCoreV1,checkoutTestLoadVerdictV1,readCheckoutTestMeasuresV1,recordCheckoutTestMeasureV1} from "../🚦️gate/🟦️.ts";
import {checkoutTestForwardedV1,CHECKOUT_TEST_POLICY_V1,checkoutTestBothV1,checkoutTestCoversV1,checkoutTestModeV1,checkoutTestPathIsV1,checkoutTestPlatformV1,checkoutTestProblemV1,checkoutTestTextV1,validateCheckoutTestActionV1,checkoutTestChunkKeyV1,decodeCheckoutTestChunkV1,encodeCheckoutTestChunkV1,type CheckoutTestChunkV1,type CheckoutTestCutV1} from "../📐️policy/🟦️.ts";
import {awaitCheckoutRevisionV1,fleetCheckoutReplicaV1,type CheckoutTestReplicaV1} from "../🧭️replica/🟦️.ts";
import {createImplementationFlightV1} from "../🛫️flight/🟦️.ts";
import {CHECKOUT_SERVES_POLICY_V1} from "../🍽️serves/🟦️.ts";
import {checkoutTestFaultV1,createCheckoutTestChunkWriterV1,createCheckoutTestsV1,promoteImplementationV1,type CheckoutTestImplementationPortV1,type CheckoutTestOverlayPortV1} from "../👷️worker/🟦️.ts";
import type {CheckoutServesImplementationV1} from "../🍽️serves/🟦️.ts";
import {checkoutTestOverlayInputV1,type CheckoutTestOverlayEntryV1,type CheckoutTestUnmetV1} from "../📐️policy/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import streamSession from "../🌊️stream/🧬️session.json" with {type:"json"};
import offsetAckSchema from "./🌊️stream/offset-ack.schema.json" with {type:"json"};
import observationCases from "./replica-observation.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};

const scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=():string=>{const path=mkdtempSync(join(tmpdir(),"semio-checkout-test-"));scratch.push(path);return path;};
const sha=(data:Uint8Array|string):string=>createHash("sha256").update(data).digest("hex");
const ajv=new Ajv({strict:false,allowUnionTypes:true}),definitions=schema.definitions,validator=(name:string)=>ajv.compile({$schema:schema.$schema,definitions,$ref:`#/definitions/${name}`});

class Memory implements RemoteExecutionContentV1{
 blobs=new Map<string,Uint8Array>();results=new Map<string,Uint8Array>();
 async has(_:string,hash:string){return this.blobs.has(hash);}
 async missing(_:string,digests:readonly RemoteExecutionDigestV1[]){return digests.filter(digest=>!this.blobs.has(digest.hash));}
 async read(_:string,digest:RemoteExecutionDigestV1){return this.blobs.get(digest.hash);}
 async stream(_:string,digest:RemoteExecutionDigestV1){const bytes=this.blobs.get(digest.hash);return bytes?(async function*(){yield bytes;})():undefined;}
 async write(_:string,digest:RemoteExecutionDigestV1,source:Uint8Array|AsyncIterable<Uint8Array>){if(source instanceof Uint8Array)this.blobs.set(digest.hash,source);else{const parts:Uint8Array[]=[];for await(const part of source)parts.push(part);this.blobs.set(digest.hash,Buffer.concat(parts));}}
 async readActionResult(_:string,hash:string){return this.results.get(hash);}
 async writeActionResult(_:string,hash:string,bytes:Uint8Array){this.results.set(hash,bytes);}
}

const python=(input:unknown):{cover:{covered:boolean;behind:string[]}[];path:boolean[];gate:{offload:boolean;reason:string;asked:string[]}[];load:string[]}=>{
 const result=spawnSync(testPythonV1()??"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(input),encoding:"utf8",maxBuffer:1<<26});
 expect(result.status,result.stderr).toBe(0);
 return JSON.parse(result.stdout);
};

const cut=(segment:number,bytes:number):CheckoutTestCutV1=>({"g1-m01":{segment,bytes}});
const replica=(own:Partial<CheckoutTestReplicaV1>&{origin:string}):CheckoutTestReplicaV1=>({cut:async()=>cut(2,50),ready:async()=>({ready:true,detail:"ready"}),digest:()=>sha("file"),...own});
const singleObservation={waitMilliseconds:1000,pollMilliseconds:1001};

test("the policy satisfies its closed schema under the in-repo validator and under Ajv, and both reject the same mutations",()=>{
 const check=validator("Policy");
 expect(check(CHECKOUT_TEST_POLICY_V1),JSON.stringify(check.errors?.[0])).toBe(true);
 expect(checkoutTestProblemV1("Policy",CHECKOUT_TEST_POLICY_V1)).toBeUndefined();
 const mutations:Record<string,(value:any)=>void>={extra:value=>{value.extra=1;},noProgram:value=>{delete value.program;},noWait:value=>{delete value.wait;},badPoll:value=>{value.wait.pollMilliseconds=0;},badLimit:value=>{value.limits.maximumRequestBytes=0;},noCandidates:value=>{value.limits.maximumCandidates=0;},badVersion:value=>{value.version=2;}};
 for(const [name,mutate] of Object.entries(mutations)){
  const copy=JSON.parse(JSON.stringify(CHECKOUT_TEST_POLICY_V1));mutate(copy);
  expect(check(copy),name+" ajv").toBe(false);
  expect(checkoutTestProblemV1("Policy",copy),name+" in-repo").toBeDefined();
 }
});

test("the wire messages satisfy their closed schemas under both validators and both reject the same mutations",()=>{
 const request={version:1,nonce:"0".repeat(32),file:"a/b.ts",fileSha256:sha("x"),cut:cut(1,2),language:"en",budgetSeconds:60},result={version:1,origin:"g1-m06",cut:cut(1,2),result:{any:"thing"}};
 for(const [name,value,mutations] of [["Request",request,{extra:(v:any)=>{v.extra=1;},badSha:(v:any)=>{v.fileSha256="zz";},badNonce:(v:any)=>{v.nonce="x";},noNonce:(v:any)=>{delete v.nonce;},badLanguage:(v:any)=>{v.language="fr";},zeroBudget:(v:any)=>{v.budgetSeconds=0;},badCut:(v:any)=>{v.cut={"g1-m01":{segment:-1,bytes:0}};},noFile:(v:any)=>{delete v.file;}}],["Result",result,{extra:(v:any)=>{v.extra=1;},noOrigin:(v:any)=>{delete v.origin;},badVersion:(v:any)=>{v.version=2;},notObject:(v:any)=>{v.result="x";}}]] as const){
  const check=validator(name);
  expect(check(value),name+JSON.stringify(check.errors?.[0])).toBe(true);
  expect(checkoutTestProblemV1(name,value),name).toBeUndefined();
  for(const [mutation,mutate] of Object.entries(mutations)){
   const copy=JSON.parse(JSON.stringify(value));mutate(copy);
   expect(check(copy),name+" "+mutation+" ajv").toBe(false);
   expect(checkoutTestProblemV1(name,copy),name+" "+mutation+" in-repo").toBeDefined();
  }
 }
});

test("forwards the requested test level through the closed wire schema", async () => {
 const file="a/b.ts", root=temporary(), signal=new AbortController().signal;
 const worker=createCheckoutTestsV1({root,replica:replica({origin:"g1-m06"}),repo:"repo",environment:{}});
 const check=validator("Request");
 for(const {level,expected} of vectors.testLevels){
  const environment={SEMIO_TEST_LEVEL:level};
  const request={version:1,nonce:"0".repeat(32),file,fileSha256:sha("file"),cut:cut(1,2),language:"en",budgetSeconds:60,environment};
  expect(check(request),level).toBe(expected);
  expect(checkoutTestProblemV1("Request",request)===undefined,level).toBe(expected);
  const job=await worker.begin(new TextEncoder().encode(JSON.stringify(request)),signal);
  try{
   expect(job.kind,level).toBe(expected?"run":"fail");
   if(job.kind==="run"){
    expect(checkoutTestForwardedV1(environment),level).toEqual({environment});
    expect(job.env.SEMIO_TEST_LEVEL,level).toBe(level);
   }
  }finally{
   if(job.kind==="run") await job.dispose();
  }
 }
});

test("every text exists in both languages with the same placeholders, and differs between them",()=>{
 const keys=Object.keys(schema.messages.en);
 expect(Object.keys(schema.messages.de).sort()).toEqual([...keys].sort());
 for(const key of keys){
  const names=(text:string)=>[...text.matchAll(/\{(\w+)\}/gu)].map(match=>match[1]!).sort(),en=(schema.messages.en as Record<string,string>)[key]!,de=(schema.messages.de as Record<string,string>)[key]!;
  expect(names(de),key).toEqual(names(en));
  expect(de,key).not.toBe(en);
  expect(checkoutTestBothV1(key,{file:"f",origin:"o",seconds:1,reason:"r",detail:"d"})).toBe(`${checkoutTestTextV1("en",key,{file:"f",origin:"o",seconds:1,reason:"r",detail:"d"})} / ${checkoutTestTextV1("de",key,{file:"f",origin:"o",seconds:1,reason:"r",detail:"d"})}`);
 }
 expect(()=>checkoutTestTextV1("en","missing")).toThrow();
});

test("replica cover, path validity and the offload gate follow the language-neutral vectors and an independent Python implementation of them",async()=>{
 const oracle=python({cover:vectors.cover,path:vectors.path,gate:vectors.gate});
 vectors.cover.forEach((row,index)=>{
  expect(checkoutTestCoversV1(row.need as CheckoutTestCutV1,row.have as CheckoutTestCutV1),row.name).toEqual({covered:row.covered,behind:row.behind});
  expect(oracle.cover[index],row.name+" python").toEqual({covered:row.covered,behind:row.behind});
 });
 vectors.path.forEach((row,index)=>{
  expect(checkoutTestPathIsV1(row.path),JSON.stringify(row.path)).toBe(row.valid);
  expect(oracle.path[index],JSON.stringify(row.path)+" python").toBe(row.valid);
 });
 for(const [index,row] of vectors.gate.entries()){
  const asked:string[]=[],answer=await checkoutTestGateV1({mode:row.mode as "auto"|"never"|"always",host:async()=>{asked.push("host");return row.host as "admit"|"wait";},idle:async()=>{asked.push("idle");return row.idle;}});
  expect(answer,row.name).toEqual({offload:row.offload,reason:row.reason as never});
  expect(asked,row.name).toEqual(row.asked);
  expect(oracle.gate[index],row.name+" python").toEqual({offload:row.offload,reason:row.reason,asked:row.asked});
 }
});

test("the mode comes from the environment, an unknown value is the default",()=>{
 expect(checkoutTestModeV1({})).toBe("auto");
 expect(checkoutTestModeV1({SEMIO_TEST_FILE_OFFLOAD:"never"})).toBe("never");
 expect(checkoutTestModeV1({SEMIO_TEST_FILE_OFFLOAD:"always"})).toBe("always");
 expect(checkoutTestModeV1({SEMIO_TEST_FILE_OFFLOAD:"maybe"})).toBe("auto");
});

test("the platform names the machine kind, the control properties and the checkout test format, sorted, and the machine it is pinned to only when asked",()=>{
 const host=[{name:"OSFamily",value:"macos"},{name:"Arch",value:"arm64"}],auto=checkoutTestPlatformV1(host,"g1-server"),pinned=checkoutTestPlatformV1(host,"g1-server","g1-m06");
 expect(auto.map(row=>row.name)).toEqual([...auto.map(row=>row.name)].sort());
 expect(auto).toContainEqual({name:CHECKOUT_TEST_POLICY_V1.property.format,value:CHECKOUT_TEST_POLICY_V1.property.formatValue});
 expect(auto).toContainEqual({name:"semio-origin",value:"g1-server"});
 expect(auto).toContainEqual({name:"semio-offload",value:"if-idle"});
 expect(auto.some(row=>row.name==="semio-pin")).toBe(false);
 expect(pinned).toContainEqual({name:"semio-pin",value:"g1-m06"});
 expect(pinned).toContainEqual({name:"semio-offload",value:"if-idle"});
 expect(checkoutTestPlatformV1(host,undefined).some(row=>row.name==="semio-origin")).toBe(false);
});

test("an action is accepted only as the bare program: no arguments, environment, outputs or working directory, in English and German",()=>{
 const good={arguments:[CHECKOUT_TEST_POLICY_V1.program.name],environment_variables:[],output_paths:[],working_directory:""};
 expect(validateCheckoutTestActionV1(good)).toBeUndefined();
 const bad:Record<string,object>={program:{...good,arguments:["/bin/sh"]},arguments:{...good,arguments:[good.arguments[0]!,"x"]},environment:{...good,environment_variables:[{name:"A",value:"b"}]},outputs:{...good,output_paths:["out/x"]},files:{...good,output_files:["x"]},directories:{...good,output_directories:["x"]},directory:{...good,working_directory:"x"}};
 for(const [name,command] of Object.entries(bad)){
  const reason=validateCheckoutTestActionV1(command as never);
  expect(reason,name).toBeDefined();
  expect(reason,name).toContain(" / ");
 }
});

test("zero revision wait observes the current cut exactly once without polling",async()=>{
 for(const row of immediateRevision){
  let reads=0;
  const local=replica({origin:"g1-test",cut:async()=>{reads++;return row.bytes===null?undefined:cut(1,row.bytes);}});
  const found=await awaitCheckoutRevisionV1({replica:local,need:cut(1,10),file:"f.ts",fileSha256:sha("file"),waitMilliseconds:0,
   sleep:async()=>{throw Error("unexpected poll");}});
  expect<unknown>(found).toEqual(row.expected);
  expect(reads).toBe(1);
 }
});

test("a single pass with a 1 ms poll still completes when the worker is slow, and a covered cut is held while a behind cut is still named",async()=>{
 expect(CHECKOUT_TEST_POLICY_V1.wait.passMilliseconds).toBeGreaterThanOrEqual(5000);
 const slow=(bytes:number)=>replica({origin:"g1-slow",cut:async()=>{await new Promise(done=>setTimeout(done,60));return cut(1,bytes);}}),fast=replica({origin:"g1-fast",cut:async()=>cut(1,10)});
 const ask=(local:CheckoutTestReplicaV1)=>awaitCheckoutRevisionV1({replica:local,need:cut(1,10),file:"f.ts",fileSha256:sha("file"),waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{throw Error("unexpected poll");}});
 const oracle=await ask(fast);
 expect(oracle).toEqual({held:true});
 expect(await ask(slow(10))).toEqual(oracle);
 expect(await ask(slow(5))).toEqual({held:false,reason:"behind",detail:"g1-m01 1:10 > 1:5"});
});

test("a replica is awaited until it holds the cut and the file of the requester, and is never guessed",async()=>{
 let polls=0,clock=0;
 const sleep=async(milliseconds:number)=>{clock+=milliseconds;},now=()=>clock;
 const advancing=replica({origin:"g1-m06",cut:async()=>++polls<4?cut(1,5):cut(1,10)});
 expect(await awaitCheckoutRevisionV1({replica:advancing,need:cut(1,10),file:"f.ts",fileSha256:sha("file"),waitMilliseconds:20000,pollMilliseconds:1000,now,sleep})).toEqual({held:true});
 expect(polls).toBe(4);
 clock=0;
 const stuck=await awaitCheckoutRevisionV1({replica:replica({origin:"g1-m06",cut:async()=>cut(1,5)}),need:cut(1,10),file:"f.ts",fileSha256:sha("file"),waitMilliseconds:3000,pollMilliseconds:1000,now,sleep});
 expect(stuck).toEqual({held:false,reason:"behind",detail:"g1-m01 1:10 > 1:5"});
 expect(clock).toBeLessThanOrEqual(3000);
 clock=0;
 const other=await awaitCheckoutRevisionV1({replica:replica({origin:"g1-m06",digest:()=>sha("other")}),need:cut(1,10),file:"f.ts",fileSha256:sha("file"),waitMilliseconds:2000,pollMilliseconds:1000,now,sleep});
 expect(other).toEqual({held:false,reason:"file",detail:"f.ts"});
 const missing=await awaitCheckoutRevisionV1({replica:replica({origin:"g1-m06",cut:async()=>undefined}),need:cut(1,10),file:"f.ts",fileSha256:sha("file"),waitMilliseconds:0,pollMilliseconds:1000,now,sleep});
 expect(missing).toMatchObject({held:false,reason:"behind"});
 const aborted=new AbortController();aborted.abort();
 await expect(awaitCheckoutRevisionV1({replica:replica({origin:"g1-m06"}),need:cut(1,1),file:"f.ts",fileSha256:sha("file"),signal:aborted.signal})).rejects.toThrow();
});

const request=(extra:object={})=>new TextEncoder().encode(JSON.stringify({version:1,nonce:"1".repeat(32),file:"a/b.ts",fileSha256:sha("file"),cut:cut(2,40),language:"de",budgetSeconds:60,...extra}));

test("a worker runs a request only on a Ready machine whose replica holds the revision: not Ready, behind, a different file, an unreadable request and a path out of the checkout are each answered, never run",async()=>{
 const tests=(own:Partial<CheckoutTestReplicaV1>)=>createCheckoutTestsV1({root:"/checkout",replica:replica({origin:"g1-m06",...own}),repo:"/bin/repo",environment:{PATH:"/bin",KEEP:"1",DROP:undefined},...singleObservation}),signal=new AbortController().signal;
 expect(tests({}).properties).toEqual([{name:CHECKOUT_TEST_POLICY_V1.property.format,value:CHECKOUT_TEST_POLICY_V1.property.formatValue}]);
 const ready=await tests({}).begin(request(),signal);
 expect(ready.kind).toBe("run");
 if(ready.kind==="run"){
  expect(ready.argv).toEqual(["/bin/repo","test-file","--json","--","a/b.ts"]);
  expect(ready.cwd).toBe("/checkout");
  expect(ready.env).toMatchObject({PATH:"/bin",KEEP:"1",SEMIO_TEST_FILE_OFFLOAD:"never",SEMIO_LANGUAGE:"de"});
  expect(ready.env.SEMIO_TEST_FILE_RESULT).toContain("verdict.json");
  expect("DROP" in ready.env).toBe(false);
  expect("SEMIO_TEST_BUDGET_STRETCH_BASIS_POINTS" in ready.env).toBe(false);
  const floored=await tests({}).begin(request({stretchBasisPoints:30000}),signal);
  expect(floored.kind==="run"?floored.env.SEMIO_TEST_BUDGET_STRETCH_BASIS_POINTS:undefined).toBe("30000");
  expect((await tests({}).begin(request({stretchBasisPoints:5}),signal)).kind).toBe("fail");
  const served=await tests({}).begin(request({environment:{SEMIO_TEST_SERVICE_ORIGIN:"http://192.168.1.7:6058"}}),signal);
  expect(served.kind==="run"?served.env.SEMIO_TEST_SERVICE_ORIGIN:undefined).toBe("http://192.168.1.7:6058");
  expect("SEMIO_TEST_SERVICE_ORIGIN" in ready.env).toBe(false);
  for(const environment of [{SEMIO_TEST_SERVICE_ORIGIN:"file:///etc"},{SEMIO_TEST_SERVICE_ORIGIN:"http://u:p@h"},{PATH:"/evil"}])expect((await tests({}).begin(request({environment}),signal)).kind).toBe("fail");
  expect(checkoutTestForwardedV1({SEMIO_TEST_SERVICE_ORIGIN:"http://h:1",PATH:"/bin"})).toEqual({environment:{SEMIO_TEST_SERVICE_ORIGIN:"http://h:1"}});
  expect(checkoutTestForwardedV1({PATH:"/bin",SEMIO_TEST_SERVICE_ORIGIN:""})).toEqual({});
  const inner={status:"passed"},verdictFile=(ready.env as Record<string,string>).SEMIO_TEST_FILE_RESULT!;
  mkdirSync(dirname(verdictFile),{recursive:true});writeFileSync(verdictFile,JSON.stringify(inner));
  const polluted=new TextEncoder().encode("bun test v1.4.2\n{\"status\":\"failed\"}\nerror TS2345: noise"),wrapped=await ready.finish({exitCode:0,stdout:polluted,stderr:new TextEncoder().encode("e")});
  expect(JSON.parse(new TextDecoder().decode(wrapped.stdout))).toEqual({version:1,origin:"g1-m06",cut:cut(2,50),result:inner});
  expect(new TextDecoder().decode(wrapped.stderr)).toBe("e");
  expect(existsSync(verdictFile),"the verdict directory is removed").toBe(false);
 }
 const notReady=await tests({ready:async()=>({ready:false,detail:"working"})}).begin(request(),signal);
 expect(notReady).toMatchObject({kind:"refuse",reason:"not-ready"});
 expect((notReady as {message:string}).message).toContain("working");
 expect("momentary" in notReady,"a setup that is not ready does not pass by itself").toBe(false);
 expect(await tests({cut:async()=>cut(1,1)}).begin(request(),signal),"behind is a fact about the request, not the machine").toMatchObject({kind:"refuse",reason:"replica-behind"});
 expect(await tests({digest:()=>sha("other")}).begin(request(),signal)).toMatchObject({kind:"refuse",reason:"input-differs"});
 {
  const run=await tests({}).begin(request(),signal);
  if(run.kind!=="run")throw Error("a run was expected");
  const directory=dirname((run.env as Record<string,string>).SEMIO_TEST_FILE_RESULT!);
  expect(existsSync(directory)).toBe(true);run.dispose();run.dispose();
  expect(existsSync(directory),"dispose removes the verdict directory of a request that never finished, and twice is fine").toBe(false);
 }
 for(const [name,bytes] of [["empty",new Uint8Array()],["json",new TextEncoder().encode("{")],["shape",request({extra:1})],["path",request({file:"../x.ts"})],["absolute",request({file:"/etc/passwd"})],["big",new Uint8Array(CHECKOUT_TEST_POLICY_V1.limits.maximumRequestBytes+1)]] as const){
  expect(await tests({}).begin(bytes,signal),name).toMatchObject({kind:"fail",code:3});
 }
});

const RESULT=(file:string,failed:boolean)=>JSON.stringify({version:1,status:failed?"failed":"passed",seconds:0.1,bail:false,counts:{passed:failed?0:1,failed:failed?1:0,skipped:0,notRun:0},files:[{file,mode:"plain",table:null,suite:"plain",status:failed?"failed":"passed",seconds:0.1,pass:1,fail:failed?1:0}]});
const program=(file:string,body:string)=>[process.execPath,"-e",`const file=${JSON.stringify(file)};${body}`];
const PASS_OR_FAIL=(file:string):readonly string[]=>program(file,`process.stderr.write('progress '+file+' offload='+process.env.SEMIO_TEST_FILE_OFFLOAD+' language='+process.env.SEMIO_LANGUAGE+'\\n');process.stdout.write('bun test v1.4.2\\n');require('fs').writeFileSync(process.env.SEMIO_TEST_FILE_RESULT,${JSON.stringify(RESULT(file,file.includes('fail')))});process.exit(${file.includes('fail')?1:0});`);

function fixture(input:Readonly<{overlay?:CheckoutTestOverlayPortV1;worker?:Partial<CheckoutTestReplicaV1>;argv?:(repo:string,file:string)=>readonly string[];argvFor?:Readonly<Record<string,(repo:string,file:string)=>readonly string[]>>;actions?:"any"|"none";mount?:boolean;peers?:readonly string[];spread?:string;busyFor?:number;timeoutSeconds?:number;needsFor?:Readonly<Record<string,()=>Promise<TestFileNeedsOutcomeV1>>>;others?:Readonly<Record<string,Partial<CheckoutTestReplicaV1>>>}>={}){
 const verdicts=temporary(),memory=new Memory(),log:{properties:readonly {name:string;value:string}[];stage:string[];actions:string[];pins:(string|undefined)[];pauses:number[]}={properties:[],stage:[],actions:[],pins:[],pauses:[]},directory=temporary(),root=temporary();
 const requester=replica({origin:"g1-server",cut:async()=>cut(2,50),digest:()=>sha("file"),...input.peers===undefined?{}:{peers:async()=>input.peers!}}),worker=replica({origin:"g1-m06",cut:async()=>cut(2,60),...input.worker});
 const build=(own:CheckoutTestReplicaV1)=>createCheckoutTestsV1({root,replica:own,repo:process.execPath,environment:{...process.env},argv:input.argvFor?.[own.origin]??input.argv??((_,file)=>PASS_OR_FAIL(file)),...singleObservation,scratch:verdicts,...input.overlay?{overlay:input.overlay}:{},...input.needsFor?.[own.origin]===undefined?{}:{needs:input.needsFor[own.origin]!}}),tests=build(worker),machines:Record<string,ReturnType<typeof build>>={"g1-m06":tests,...Object.fromEntries(Object.entries(input.others??{}).map(([origin,overrides])=>[origin,build(replica({origin,cut:async()=>cut(2,60),...overrides}))]))};
 const execute=(async(call:Parameters<typeof executeOffloadV1>[0])=>{
  const actionBytes=memory.blobs.get(call.action.hash)!,action=decodeProtobufV1(REAPI_V1.action,actionBytes) as {platform:{properties:{name:string;value:string}[]}};
  log.properties=action.platform.properties;log.actions.push(call.action.hash);
  const pin=action.platform.properties.find(row=>row.name==="semio-pin")?.value;log.pins.push(pin);
  if(log.actions.length<=(input.busyFor??0))return{kind:"declined",reason:"no-idle-machine",detail:"No other machine has headroom"} as const;
  const chosen=pin===undefined?input.spread===undefined?tests:machines[input.spread]:machines[pin];
  if(chosen===undefined)return{kind:"declined",reason:"no-idle-machine",detail:"no such machine"} as const;
  call.onStage?.("EXECUTING");log.stage.push("EXECUTING");
  const result=await executeRemoteExecutionActionV1({instance:call.instance,action:{hash:call.action.hash,size:call.action.size_bytes},timeoutSeconds:input.timeoutSeconds??60,content:memory,directory,workerName:"host-1",sandbox:selectRemoteExecutionSandboxV1("isolated-root"),materialize:"copy",inlineOutputBytes:1<<20,signal:call.signal??new AbortController().signal,actions:input.actions??"any",...input.mount===false?{}:{checkoutTests:chosen}});
  if(result.outcome==="refused")return{kind:"declined",reason:"no-idle-machine",detail:result.status.message} as const;
  if(result.outcome==="cancelled")return{kind:"declined",reason:"cancelled",detail:""} as const;
  if(result.outcome!=="completed")return{kind:"declined",reason:"worker-policy",detail:result.status.message} as const;
  return{kind:"done",actionResult:decodeProtobufV1(REAPI_V1.actionResult,result.actionResult!),cached:false,origin:"host-1"} as const;
 }) as typeof executeOffloadV1;
 const session:OffloadSessionV1={endpoint:"http://x",content:memory,instance:"main",token:undefined,executionToken:undefined,workspace:undefined};
 let clock=1_000_000;
 const ask=(file:string,extra:Partial<Parameters<typeof offloadCheckoutTestV1>[0]>={})=>offloadCheckoutTestV1({root,memoRoot:temporary(),environment:{},file,budgetSeconds:60,language:"en",...extra,ports:{replica:requester,openSession:async()=>session,execute,sleep:async milliseconds=>{log.pauses.push(milliseconds);clock+=milliseconds;},now:()=>clock}});
 return{ask,log,memory,verdicts};
}

test("a test file goes through the scheduler to a worker and its result and exit status come back, attributed to the worker's origin, with the worker's own output and the offload mode never",async()=>{
 const {ask,log}=fixture(),stages:string[]=[];
 const passed=await ask("a/ok.ts",{onStage:stage=>{stages.push(stage);}});
 expect(passed.kind).toBe("done");
 if(passed.kind==="done"){
  expect(passed.origin).toBe("g1-m06");
  expect(passed.exitCode).toBe(0);
  expect(passed.result).toMatchObject({status:"passed",files:[{file:"a/ok.ts",status:"passed"}]});
  expect(passed.stderr).toContain("progress a/ok.ts offload=never language=en");
 }
 expect(stages).toEqual(["EXECUTING"]);
 expect(log.properties).toContainEqual({name:CHECKOUT_TEST_POLICY_V1.property.format,value:CHECKOUT_TEST_POLICY_V1.property.formatValue});
 expect(log.properties).toContainEqual({name:"semio-offload",value:"if-idle"});
 const failed=await ask("a/fail.ts");
 expect(failed.kind,"a failing file is a verdict, not a reason to run it again here").toBe("done");
 if(failed.kind==="done"){expect(failed.exitCode).toBe(1);expect(failed.result).toMatchObject({status:"failed"});expect(failed.origin).toBe("g1-m06");}
 const again=await ask("a/ok.ts");
 expect(again.kind).toBe("done");
 expect(new Set(log.actions).size,"the same file asked twice is two actions, so no result is taken from a cache").toBe(log.actions.length);
});

test("a file is first placed by the scheduler on any machine with room, then tried on the Ready machines one after the other when that one lacks what it needs, and ends here when none takes it",async()=>{
 const notReady={ready:async()=>({ready:false,detail:"working"})},behind={cut:async()=>cut(1,1)};
 const {ask,log}=fixture({peers:["g1-m05","g1-m04","g1-m06"],others:{"g1-m05":notReady,"g1-m04":behind}});
 const done=await ask("a/ok.ts");
 expect(done.kind).toBe("done");
 if(done.kind==="done")expect(done.origin).toBe("g1-m06");
 expect(log.pins,"no pin: the scheduler picks among every machine that has room").toEqual([undefined]);
 const crowded=fixture({peers:["g1-m01","g1-m02","g1-m03","g1-m04","g1-m05"],spread:"g1-m01",others:Object.fromEntries(["g1-m01","g1-m02","g1-m03","g1-m04","g1-m05"].map(origin=>[origin,notReady]))});
 expect(await crowded.ask("a/ok.ts")).toMatchObject({kind:"local",reason:"no-idle-machine"});
 expect(crowded.log.pins.length,"asked again after each pause").toBeGreaterThan(1);
 expect(crowded.log.pins.every(pin=>pin===undefined),"no machine has room for the scheduler: a pin could not find one either").toBe(true);
 const busy=fixture({peers:["g1-m05","g1-m06"],busyFor:2,others:{"g1-m05":{}}}),late=await busy.ask("a/ok.ts");
 expect(late.kind,"every machine is full: all are asked again after a pause and one takes the file when it has room").toBe("done");
 expect(busy.log.pauses).toEqual([CHECKOUT_TEST_POLICY_V1.wait.pauseMilliseconds,CHECKOUT_TEST_POLICY_V1.wait.pauseMilliseconds]);
 expect(busy.log.pins).toEqual([undefined,undefined,undefined]);
 const none=fixture({peers:[]});
 expect(await none.ask("a/ok.ts")).toMatchObject({kind:"local",reason:"no-idle-machine",detail:expect.stringContaining("Ready")});
 expect(none.log.pins).toEqual([]);
 const patient=fixture({peers:["g1-m06"],busyFor:1e9});
 expect(await patient.ask("a/ok.ts",{retryMilliseconds:CHECKOUT_TEST_POLICY_V1.wait.pauseMilliseconds*2+1}),"the wait is bounded").toMatchObject({kind:"local",reason:"no-idle-machine"});
 expect(patient.log.pauses).toHaveLength(2);
 expect(await fixture({peers:["g1-m06"],busyFor:1e9}).ask("a/ok.ts",{retryMilliseconds:0}),"without a wait there is no second try").toMatchObject({kind:"local",reason:"no-idle-machine"});
 const failing=fixture({peers:["g1-m05","g1-m06"],others:{"g1-m05":{}},argv:(_,file)=>program(file,"process.stderr.write('boom');process.exit(2);")});
 expect(await failing.ask("a/ok.ts")).toMatchObject({kind:"local",reason:"remote-failed-local-redo"});
 expect(failing.log.pins,"a file that failed to run is not tried on a second machine").toEqual([undefined]);
});

test("every fault returns the file to this machine with its reason: worker not Ready, replica behind, other file content, no checkout test capability, an unreadable or oversized answer",async()=>{
 const reasons=async(input:Parameters<typeof fixture>[0],file="a/ok.ts")=>{const outcome=await fixture(input).ask(file);expect(outcome.kind).toBe("local");return outcome.kind==="local"?outcome:undefined;};
 expect(await reasons({worker:{ready:async()=>({ready:false,detail:"working"})}})).toMatchObject({reason:"no-idle-machine"});
 expect(await reasons({worker:{cut:async()=>cut(1,1)}})).toMatchObject({reason:"no-idle-machine"});
 expect(await reasons({worker:{digest:()=>sha("other")}})).toMatchObject({reason:"no-idle-machine"});
 expect(await reasons({mount:false})).toMatchObject({reason:"worker-policy"});
 expect(await reasons({actions:"none"})).toMatchObject({reason:"worker-policy"});
 const polluted=await reasons({argv:(_,file)=>program(file,"process.stdout.write('bun test v1.4.2\\n{not json}\\n');process.stderr.write('boom');process.exit(2);")});
 expect(polluted).toMatchObject({reason:"remote-failed-local-redo",fault:{fault:{reason:"no-verdict",exitCode:2,signal:null,stderrTail:"boom"}}});
 expect(polluted?.fault?.fault.stdoutTail).toContain("bun test v1.4.2");
 expect(polluted?.detail).toContain("no-verdict");
 expect(polluted?.detail).toContain("Urteil");
 expect(checkoutTestProblemV1("Fault",polluted?.fault)).toBeUndefined();
 const invalid=await reasons({argv:(_,file)=>program(file,"require('fs').writeFileSync(process.env.SEMIO_TEST_FILE_RESULT,'{oops');process.exit(0);")});
 expect(invalid?.fault?.fault).toMatchObject({reason:"invalid-verdict",exitCode:0});
 const killed=await reasons({argv:(_,file)=>program(file,"process.stdout.write('x'.repeat(30000));process.exit(137);")});
 expect(killed?.fault?.fault).toMatchObject({reason:"no-verdict",exitCode:137,signal:"SIGKILL"});
 expect(killed?.fault?.fault.stdoutTail.length,"the tail is bounded").toBe(CHECKOUT_TEST_POLICY_V1.limits.maximumTailCharacters);
});

test("a verdict never travels on the standard output: the worker fault is typed and bilingual, and the schema refuses an unknown reason and a missing language",()=>{
 const streams={exitCode:139,stdout:new TextEncoder().encode("out"),stderr:new TextEncoder().encode("é".repeat(10))},fault=checkoutTestFaultV1({origin:"g1-m06",cut:cut(1,1),reason:"no-verdict",streams,tail:4});
 expect(fault.fault).toMatchObject({exitCode:139,signal:"SIGSEGV",stdoutTail:"out",stderrTail:"éééé"});
 expect(fault.fault.message.en).toContain("without a verdict");expect(fault.fault.message.de).toContain("ohne Urteil");
 expect(checkoutTestProblemV1("Fault",fault)).toBeUndefined();
 expect(checkoutTestProblemV1("Fault",{...fault,fault:{...fault.fault,reason:"other"}})).toBeDefined();
 expect(checkoutTestProblemV1("Fault",{...fault,fault:{...fault.fault,message:{en:"x"}}})).toBeDefined();
 expect(checkoutTestProblemV1("Result",fault)).toBeDefined();
 expect(checkoutTestFaultOfV1(new TextEncoder().encode(JSON.stringify(fault)))).toEqual(fault);
 expect(checkoutTestFaultOfV1(new TextEncoder().encode("not json"))).toBeUndefined();
 expect(checkoutTestFaultOfV1(new TextEncoder().encode(JSON.stringify({version:1,origin:"a",cut:{},result:{}})))).toBeUndefined();
});

test("no replica, no cut, an unreadable file and a declining session each end as a local run without throwing",async()=>{
 const base={root:temporary(),memoRoot:temporary(),environment:{},file:"a/ok.ts",budgetSeconds:5,language:"en" as const};
 expect(await offloadCheckoutTestV1({...base,ports:{replica:undefined,openSession:async()=>({decline:"no-endpoint",detail:"x"} as never)}})).toMatchObject({kind:"local"});
 const noCut=await offloadCheckoutTestV1({...base,ports:{replica:replica({origin:"g1-server",cut:async()=>undefined})}});
 expect(noCut).toMatchObject({kind:"local",reason:"infrastructure"});
 const noFile=await offloadCheckoutTestV1({...base,ports:{replica:replica({origin:"g1-server",digest:()=>undefined})}});
 expect(noFile).toMatchObject({kind:"local",reason:"unreadable-input"});
 const declined=await offloadCheckoutTestV1({...base,ports:{replica:replica({origin:"g1-server"}),openSession:async()=>({decline:"no-credential",detail:""})}});
 expect(declined).toMatchObject({kind:"local",reason:"no-credential"});
 const thrown=await offloadCheckoutTestV1({...base,ports:{replica:replica({origin:"g1-server"}),openSession:async()=>{throw Error("store down");}}});
 expect(thrown).toMatchObject({kind:"local",reason:"infrastructure",detail:"store down"});
});

test("a request that runs past its timeout leaves no verdict directory on the worker",async()=>{
 const {ask,verdicts}=fixture({argv:(_,file)=>program(file,"setInterval(()=>{},1000);"),timeoutSeconds:1}),answer=await ask("a/hang.ts");
 expect(answer.kind).toBe("local");
 expect(readdirSync(verdicts),"nothing of the timed out request is left").toEqual([]);
});

test("cancelling the request stops the test process on the worker and the requester answers cancelled; the scheduler's decline reasons pass through",async()=>{
 const pidFile=join(temporary(),"pid"),sleeper=`require('fs').writeFileSync(${JSON.stringify(pidFile+".part")},String(process.pid));require('fs').renameSync(${JSON.stringify(pidFile+".part")},${JSON.stringify(pidFile)});setInterval(()=>{},1000);`;
 const {ask,verdicts}=fixture({argv:(_,file)=>program(file,sleeper)}),controller=new AbortController();
 const pending=ask("a/slow.ts",{signal:controller.signal});
 for(let waited=0;!existsSync(pidFile)&&waited<20000;waited+=50)await new Promise(done=>setTimeout(done,50));
 expect(existsSync(pidFile)).toBe(true);
 const pid=Number(readFileSync(pidFile,"utf8"));
 controller.abort();
 expect(await pending).toEqual({kind:"local",reason:"cancelled",detail:"",submitted:true});
 let alive=true;
 for(let waited=0;alive&&waited<10000;waited+=50){try{process.kill(pid,0);await new Promise(done=>setTimeout(done,50));}catch{alive=false;}}
 expect(alive,"the test process of the worker is gone").toBe(false);
 expect(readdirSync(verdicts),"the verdict directory of the cancelled request is gone").toEqual([]);
 const memory=new Memory(),session:OffloadSessionV1={endpoint:"http://x",content:memory,instance:"main",token:undefined,executionToken:undefined,workspace:undefined};
 const refused=await offloadCheckoutTestV1({root:temporary(),memoRoot:temporary(),environment:{},file:"a/ok.ts",budgetSeconds:5,language:"en",ports:{replica:replica({origin:"g1-server"}),openSession:async()=>session,execute:(async()=>({kind:"declined",reason:"no-idle-machine",detail:"nobody"})) as typeof executeOffloadV1}});
 expect(refused).toEqual({kind:"local",reason:"no-idle-machine",detail:"nobody",submitted:true});
});

const memoryFor=(chunkBytes:readonly Uint8Array[],nonce:string,origin="g1-m06")=>{
 const memory=new Memory();
 let offset=0;
 chunkBytes.forEach((data,index)=>{
  const chunk:CheckoutTestChunkV1={version:1,nonce,index,offset,origin,data:Buffer.from(data).toString("base64"),last:index===chunkBytes.length-1};
  offset+=data.length;
  memory.results.set(checkoutTestChunkKeyV1(nonce,index),encodeProtobufV1(REAPI_V1.actionResult,{stderr_raw:encodeCheckoutTestChunkV1(chunk),exit_code:0}));
 });
 return memory;
};
const NONCE="a".repeat(32);

test("H44: the live output pieces, the measured durations and the policy numbers satisfy their closed schemas under both validators and both reject the same mutations",()=>{
 const chunk={version:1,nonce:NONCE,index:0,offset:0,origin:"g1-m06",data:Buffer.from("héllo\n").toString("base64"),last:false},measures={version:1,files:{"a/b.ts":{local:{seconds:12.5,at:1700000000000},remote:{seconds:3.1,at:1700000001000}},"c.ts":{}}};
 for(const [name,value,mutations] of [["Chunk",chunk,{extra:(v:any)=>{v.extra=1;},badNonce:(v:any)=>{v.nonce="x";},negativeIndex:(v:any)=>{v.index=-1;},badOffset:(v:any)=>{v.offset=1.5;},noOrigin:(v:any)=>{delete v.origin;},badData:(v:any)=>{v.data="***";},lastText:(v:any)=>{v.last="yes";},noLast:(v:any)=>{delete v.last;}}],["Measures",measures,{extra:(v:any)=>{v.extra=1;},noFiles:(v:any)=>{delete v.files;},negative:(v:any)=>{v.files["a/b.ts"].local.seconds=-1;},noAt:(v:any)=>{delete v.files["a/b.ts"].remote.at;},unknownSide:(v:any)=>{v.files["c.ts"].other={seconds:1,at:1};}}]] as const){
  const check=validator(name);
  expect(check(value),name+JSON.stringify(check.errors?.[0])).toBe(true);
  expect(checkoutTestProblemV1(name,value),name).toBeUndefined();
  for(const [mutation,mutate] of Object.entries(mutations)){
   const copy=JSON.parse(JSON.stringify(value));mutate(copy);
   expect(check(copy),name+" "+mutation+" ajv").toBe(false);
   expect(checkoutTestProblemV1(name,copy),name+" "+mutation+" in-repo").toBeDefined();
  }
 }
 const policy=validator("Policy");
 for(const [name,mutate] of Object.entries({noLoad:(v:any)=>{delete v.load;},noStream:(v:any)=>{delete v.stream;},badRatio:(v:any)=>{v.load.remoteWorthRatio=2;},zeroParallel:(v:any)=>{v.limits.maximumParallel=0;},zeroChunk:(v:any)=>{v.stream.maximumChunkBytes=0;}})){
  const copy=JSON.parse(JSON.stringify(CHECKOUT_TEST_POLICY_V1));mutate(copy);
  expect(policy(copy),name+" ajv").toBe(false);
  expect(checkoutTestProblemV1("Policy",copy),name+" in-repo").toBeDefined();
 }
 expect(CHECKOUT_TEST_POLICY_V1.wait).toMatchObject({retryMilliseconds:8000,pauseMilliseconds:3000});
});

test("H44: the load verdict follows the language-neutral vectors and an independent Python implementation, and the vectors name the policy they were made for",()=>{
 expect(vectors.policy).toEqual(CHECKOUT_TEST_POLICY_V1.load);
 const now=1_000_000_000,oracle=python({load:vectors.load,policy:vectors.policy,gateLoad:vectors.gateLoad});
 vectors.load.forEach((row,index)=>{
  const side=(timing:{seconds:number;ageSeconds:number}|null)=>timing===null?undefined:{seconds:timing.seconds,at:now-timing.ageSeconds*1000};
  const measure=row.local===null&&row.remote===null?undefined:{...side(row.local)===undefined?{}:{local:side(row.local)!},...side(row.remote)===undefined?{}:{remote:side(row.remote)!}};
  expect(checkoutTestLoadVerdictV1({loadPerCore:row.loadPerCore,measure,now}),row.name).toBe(row.verdict as "offload"|"keep");
  expect(oracle.load[index],row.name+" python").toBe(row.verdict);
 });
 expect(checkoutTestLoadPerCoreV1([24,10,5],8)).toBe(3);
 expect(checkoutTestLoadPerCoreV1([0,0,0],8)).toBe(0);
 expect(checkoutTestLoadPerCoreV1([5],0)).toBe(5);
});

test("H44: the gate asks the CPU load only when the host admits, and a saturated host offers the file with the reason host-load",async()=>{
 const oracle=python({gate:vectors.gateLoad,policy:vectors.policy});
 for(const [index,row] of vectors.gateLoad.entries()){
  const asked:string[]=[],answer=await checkoutTestGateV1({mode:row.mode as "auto"|"never"|"always",host:async()=>{asked.push("host");return row.host as "admit"|"wait";},idle:async()=>{asked.push("idle");return row.idle;},load:async()=>{asked.push("load");return row.load as "offload"|"keep";}});
  expect(answer,row.name).toEqual({offload:row.offload,reason:row.reason as never});
  expect(asked,row.name).toEqual(row.asked);
  expect(oracle.gate[index],row.name+" python").toEqual({offload:row.offload,reason:row.reason,asked:row.asked});
 }
});

test("H44: measured durations are recorded atomically per file and side, bounded to the newest files, and a damaged document reads as empty",()=>{
 const root=temporary();
 expect(readCheckoutTestMeasuresV1(root)).toEqual({version:1,files:{}});
 recordCheckoutTestMeasureV1(root,"a.ts","local",100.04,1000);
 recordCheckoutTestMeasureV1(root,"a.ts","remote",14.46,2000);
 recordCheckoutTestMeasureV1(root,"b.ts","local",1,3000);
 expect(readCheckoutTestMeasuresV1(root).files).toEqual({"a.ts":{local:{seconds:100,at:1000},remote:{seconds:14.5,at:2000}},"b.ts":{local:{seconds:1,at:3000}}});
 expect(checkoutTestProblemV1("Measures",readCheckoutTestMeasuresV1(root))).toBeUndefined();
 for(let index=0;index<CHECKOUT_TEST_POLICY_V1.load.maximumFiles+5;index++)recordCheckoutTestMeasureV1(root,`many/${index}.ts`,"local",1,10_000+index);
 const kept=Object.keys(readCheckoutTestMeasuresV1(root).files);
 expect(kept).toHaveLength(CHECKOUT_TEST_POLICY_V1.load.maximumFiles);
 expect(kept).not.toContain("a.ts");
 expect(kept).toContain(`many/${CHECKOUT_TEST_POLICY_V1.load.maximumFiles+4}.ts`);
 writeFileSync(join(root,CHECKOUT_TEST_POLICY_V1.load.file),"{broken");
 expect(readCheckoutTestMeasuresV1(root)).toEqual({version:1,files:{}});
 recordCheckoutTestMeasureV1(root,"x.ts","remote",2,5);
 expect(Object.keys(readCheckoutTestMeasuresV1(root).files)).toEqual(["x.ts"]);
 expect(readdirSync(root).filter(name=>name!==CHECKOUT_TEST_POLICY_V1.load.file)).toEqual([]);
});

test("H44: a piece of live output is keyed by nonce and index, round-trips, and anything else decodes to nothing",()=>{
 const chunk:CheckoutTestChunkV1={version:1,nonce:NONCE,index:3,offset:30,origin:"g1-m06",data:Buffer.from("abc").toString("base64"),last:true};
 expect(decodeCheckoutTestChunkV1(encodeCheckoutTestChunkV1(chunk))).toEqual(chunk);
 expect(checkoutTestChunkKeyV1(NONCE,3)).toBe(sha(`${CHECKOUT_TEST_POLICY_V1.stream.key}/${NONCE}/3`));
 expect(checkoutTestChunkKeyV1(NONCE,3)).not.toBe(checkoutTestChunkKeyV1(NONCE,4));
 expect(checkoutTestChunkKeyV1(NONCE,3)).not.toBe(checkoutTestChunkKeyV1("b".repeat(32),3));
 expect(()=>encodeCheckoutTestChunkV1({...chunk,index:-1})).toThrow();
 for(const bytes of [undefined,new Uint8Array(),new TextEncoder().encode("{"),new TextEncoder().encode(JSON.stringify({...chunk,extra:1})),new Uint8Array(CHECKOUT_TEST_POLICY_V1.stream.maximumChunkBytes*2+1).fill(32)])expect(decodeCheckoutTestChunkV1(bytes)).toBeUndefined();
});

test("H44: the chunk writer keeps order and offsets, cuts large writes at the piece size, flushes on a timer, ends with a last piece, and stops quietly when a write fails or the pieces are used up",async()=>{
 const pieces:CheckoutTestChunkV1[]=[],writer=createCheckoutTestChunkWriterV1({nonce:NONCE,origin:"g1-m06",flushMilliseconds:20,maximumChunkBytes:8,write:async(_,chunk)=>{pieces.push(chunk);}});
 writer.push(new TextEncoder().encode("ab"));
 expect(pieces).toHaveLength(0);
 await new Promise(done=>setTimeout(done,80));
 expect(pieces.map(piece=>Buffer.from(piece.data,"base64").toString())).toEqual(["ab"]);
 writer.push(new TextEncoder().encode("0123456789ABCDEF!"));
 writer.push(new TextEncoder().encode("xyz"));
 await writer.close();
 const text=pieces.map(piece=>Buffer.from(piece.data,"base64").toString()).join("");
 expect(text).toBe("ab0123456789ABCDEF!xyz");
 expect(pieces.map(piece=>piece.index)).toEqual(pieces.map((_,index)=>index));
 let offset=0;
 for(const piece of pieces){expect(piece.offset).toBe(offset);offset+=Buffer.from(piece.data,"base64").length;expect(Buffer.from(piece.data,"base64").length).toBeLessThanOrEqual(8);expect(piece.origin).toBe("g1-m06");}
 expect(pieces.filter(piece=>piece.last)).toHaveLength(1);
 expect(pieces[pieces.length-1]!.last).toBe(true);
 writer.push(new TextEncoder().encode("late"));
 await writer.close();
 expect(pieces.map(piece=>Buffer.from(piece.data,"base64").toString()).join("")).toBe(text);
 const failing:number[]=[],broken=createCheckoutTestChunkWriterV1({nonce:NONCE,origin:"o",flushMilliseconds:1,maximumChunkBytes:2,write:async index=>{failing.push(index);throw Error("store down");}});
 broken.push(new TextEncoder().encode("abcdef"));
 await broken.close();
 expect(failing).toEqual([0]);
 const few:CheckoutTestChunkV1[]=[],limited=createCheckoutTestChunkWriterV1({nonce:NONCE,origin:"o",maximumChunkBytes:1,maximumChunks:2,write:async(_,chunk)=>{few.push(chunk);}});
 limited.push(new TextEncoder().encode("abcd"));
 await limited.close();
 expect(few.map(piece=>Buffer.from(piece.data,"base64").toString())).toEqual(["a","b"]);
 const stuck=createCheckoutTestChunkWriterV1({nonce:NONCE,origin:"o",drainMilliseconds:50,write:()=>new Promise<void>(()=>{})}),started=Date.now();
 stuck.push(new TextEncoder().encode("x"));
 await stuck.close();
 expect(Date.now()-started,"close never waits longer than the drain").toBeLessThan(2000);
});

test("H44: the follower shows the pieces in order while a file runs, never splits a character, refuses a piece out of order, and finishes the rest of the output with the same decoder",async()=>{
 const euro=new TextEncoder().encode("a€b\n"),memory=memoryFor([euro.subarray(0,2),euro.subarray(2,3),euro.subarray(3)],NONCE),seen:string[]=[],origins:string[]=[];
 const follow=followCheckoutTestChunksV1({nonce:NONCE,read:async hash=>memory.results.get(hash),onText:(text,origin)=>{seen.push(text);origins.push(origin);},signal:new AbortController().signal,pollMilliseconds:5});
 await new Promise(done=>setTimeout(done,60));
 await follow.stop();
 expect(seen.join("")).toBe("a€b\n");
 expect(seen.every(text=>!text.includes("�"))).toBe(true);
 expect(new Set(origins)).toEqual(new Set(["g1-m06"]));
 expect(follow.bytes()).toBe(euro.length);
 const late=memoryFor([new TextEncoder().encode("one\n"),new TextEncoder().encode("two\n")],NONCE),kept:string[]=[];
 const hidden=new Map(late.results);late.results.delete(checkoutTestChunkKeyV1(NONCE,1));
 const waiting=followCheckoutTestChunksV1({nonce:NONCE,read:async hash=>late.results.get(hash),onText:text=>{kept.push(text);},signal:new AbortController().signal,pollMilliseconds:5});
 await new Promise(done=>setTimeout(done,40));
 expect(kept).toEqual(["one\n"]);
 late.results.set(checkoutTestChunkKeyV1(NONCE,1),hidden.get(checkoutTestChunkKeyV1(NONCE,1))!);
 await waiting.stop();
 expect(kept.join("")).toBe("one\ntwo\n");
 expect(waiting.finish(new TextEncoder().encode("rest"))).toBe("rest");
 const skewed=memoryFor([new TextEncoder().encode("zero\n"),new TextEncoder().encode("one\n")],NONCE),swapped=new Map(skewed.results),got:string[]=[];
 skewed.results.set(checkoutTestChunkKeyV1(NONCE,1),swapped.get(checkoutTestChunkKeyV1(NONCE,0))!);
 const checked=followCheckoutTestChunksV1({nonce:NONCE,read:async hash=>skewed.results.get(hash),onText:text=>{got.push(text);},signal:new AbortController().signal,pollMilliseconds:5});
 await checked.stop();
 expect(got.join(""),"a piece that is not the next one ends the following").toBe("zero\n");
 const garbage=new Memory();garbage.results.set(checkoutTestChunkKeyV1(NONCE,0),new Uint8Array([1,2,3]));
 const none:string[]=[],ignoring=followCheckoutTestChunksV1({nonce:NONCE,read:async hash=>garbage.results.get(hash),onText:text=>{none.push(text);},signal:new AbortController().signal,pollMilliseconds:5});
 await ignoring.stop();
 expect(none).toEqual([]);
 expect(ignoring.bytes()).toBe(0);
});

const SLOW=(file:string,milliseconds=1500):readonly string[]=>program(file,`process.stderr.write('first line of '+file+'\\n');setTimeout(()=>{process.stderr.write('second line\\n');process.stdout.write('bun test v1.4.2\\n');require('fs').writeFileSync(process.env.SEMIO_TEST_FILE_RESULT,${JSON.stringify(RESULT("X",false))}.replace('"X"',JSON.stringify(file)));process.exit(0);},${milliseconds});`);

test("H44: a running test file shows its output live: the first line arrives long before the file ends, live text and the remainder add up to the whole output, and a store that refuses the pieces only means the output comes at the end",async()=>{
 const {ask}=fixture({argv:(_,file)=>SLOW(file,3000)}),received:{text:string;origin:string;at:number}[]=[],start=Date.now();
 const done=await ask("a/slow.ts",{environment:fleetOutputActor?{SEMIO_FLEET_NATIVE_READER:fleetOutputActor,SEMIO_TOOL_REPO:fleetOutputActor}:{},onOutput:(text,origin)=>{received.push({text,origin,at:Date.now()});}});
 const end=Date.now();
 expect(done.kind).toBe("done");
 if(done.kind==="done"){
  expect(done.streamed).toBe(true);
  expect(received.length).toBeGreaterThan(0);
  expect(received[0]!.text).toContain("first line of a/slow.ts");
  expect(received[0]!.origin).toBe("g1-m06");
  expect(received[0]!.at,"the first line did not wait for the end of the file").toBeLessThan(end-1000);
  expect(received.map(row=>row.text).join("")+done.stderr).toContain("first line of a/slow.ts");
  expect(received.map(row=>row.text).join("")+done.stderr).toContain("second line");
  expect((received.map(row=>row.text).join("")+done.stderr).match(/first line/gu)).toHaveLength(1);
 }
 expect(end-start).toBeGreaterThan(2500);
 const refusing=fixture({argv:(_,file)=>SLOW(file,500)}),shown:string[]=[];
 refusing.memory.writeActionResult=async()=>{throw Error("cache read-only");};
 const whole=await refusing.ask("a/slow.ts",{onOutput:text=>{shown.push(text);}});
 expect(whole.kind).toBe("done");
 if(whole.kind==="done"){expect(whole.streamed).toBe(false);expect(shown).toEqual([]);expect(whole.stderr).toContain("first line of a/slow.ts");expect(whole.stderr).toContain("second line");}
},30000);

test("H44: files that are out at once leave the choice to the scheduler: a claimed machine is skipped by a pinned retry, and a run whose Ready machines are all claimed ends here at once",async()=>{
 const claim=new Set<string>(),first=fixture({peers:["g1-m05","g1-m06"],others:{"g1-m05":{}}});
 claim.add("g1-m05");
 const done=await first.ask("a/ok.ts",{claim});
 expect(done.kind).toBe("done");
 expect(first.log.pins).toEqual([undefined]);
 expect(claim.size,"every claim is released when the run ends").toBe(1);
 const full=fixture({peers:["g1-m05"],others:{"g1-m05":{}}}),taken=new Set(["g1-m05"]);
 const outcome=await full.ask("a/ok.ts",{claim:taken});
 expect(outcome).toMatchObject({kind:"local",reason:"no-idle-machine",detail:expect.stringContaining("already runs")});
 expect(full.log.pins).toEqual([]);
 expect(full.log.pauses,"no retry while every machine is claimed").toEqual([]);
 const both=fixture({peers:["g1-m05","g1-m06"],others:{"g1-m05":{}},argv:(_,file)=>SLOW(file)}),shared=new Set<string>();
 const [one,two]=await Promise.all([both.ask("a/one.ts",{claim:shared}),both.ask("a/two.ts",{claim:shared})]);
 expect([one.kind,two.kind]).toEqual(["done","done"]);
 expect(both.log.pins,"two files in parallel are two actions of the scheduler, which spreads them").toEqual([undefined,undefined]);
 expect(shared.size).toBe(0);
});

const OVERLAY_ENTRIES:readonly CheckoutTestOverlayEntryV1[]=[{path:"x/a.ts",op:"write",base:sha("old"),after:sha("new")},{path:"x/new.ts",op:"write",after:sha("n2")},{path:"x/gone.ts",op:"delete",base:sha("g")}];
const overlayRequest=(kind:"typecheck"|"tests",entries:readonly object[]=OVERLAY_ENTRIES)=>request({overlay:{entries,gate:{kind,paths:["x/a.ts"]}}});

test("the job of a type check, of a test gate and of a test file names the folder it runs in as the one that takes the stored tools, and none starts a reinstall",async()=>{
 const at=fileURLToPath(new URL("./🗃️stored-job/",import.meta.url)),fixture=JSON.parse(readFileSync(join(at,"🔣️.json"),"utf8")) as {variable:string;reinstall:string;jobs:{job:string;stored:"folder"|"checkout";reinstall:string|null}[]};
 const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(at,"🐍️.py")],{encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);
 const directory=temporary();mkdirSync(join(directory,"lone"),{recursive:true});writeFileSync(join(directory,"Cargo.toml"),"[workspace]\nmembers=[]\n");writeFileSync(join(directory,"lone/Cargo.toml"),"[package]\nname=\"lone\"\nversion=\"0.1.0\"\n");
 const signal=new AbortController().signal,held:Record<string,string|undefined>={"x/a.ts":sha("old"),"x/gone.ts":sha("g"),"a/b.ts":sha("file")};
 const make=(folder:string)=>createCheckoutTestsV1({root:"/checkout",replica:replica({origin:"g1-m06",digest:file=>held[file]}),repo:"/bin/repo",environment:{PATH:"/bin"},...singleObservation,overlay:async()=>({directory:folder,dispose:()=>{}})});
 const bytes:Record<string,Uint8Array>={typecheck:overlayRequest("typecheck"),tests:overlayRequest("tests"),cargo:request({overlay:{entries:OVERLAY_ENTRIES,gate:{kind:"cargo",paths:["lone/Cargo.toml"]}}}),"test-file":request()};
 const got:[string|undefined,string|null][]=[];
 for(const row of fixture.jobs){
  const folder=row.job==="cargo"?directory:"/overlay/w",run=await make(folder).begin(bytes[row.job]!,signal,async()=>new Uint8Array());
  if(run.kind!=="run")throw Error(row.job+": "+run.message);
  const named=run.env[fixture.variable];
  got.push([named===folder?"folder":named==="/checkout"?"checkout":named,run.env[fixture.reinstall]??null]);run.dispose();
 }
 expect(got).toEqual(fixture.jobs.map(row=>[row.stored,row.reinstall]));
 expect(JSON.parse(oracle.stdout)).toEqual(got);
});

test("a worker builds the overlay of a changeset delta only on a replica that holds every base, refuses a mismatch with a typed bilingual fault, and runs the gate in the overlay",async()=>{
 const held:Record<string,string|undefined>={"x/a.ts":sha("old"),"x/gone.ts":sha("g")},built:string[]=[],disposed:string[]=[],signal=new AbortController().signal;
 const port:CheckoutTestOverlayPortV1=async asked=>{built.push(asked.entries.map(row=>row.path).join(","));return{directory:"/overlay/"+asked.nonce.slice(0,4),dispose:()=>{disposed.push(asked.nonce);}};};
 const make=(overlay:CheckoutTestOverlayPortV1|null=port)=>createCheckoutTestsV1({root:"/checkout",replica:replica({origin:"g1-m06",digest:file=>held[file]}),repo:"/bin/repo",environment:{PATH:"/bin"},...singleObservation,...overlay?{overlay}:{}});
 const typecheck=await make().begin(overlayRequest("typecheck"),signal,async()=>new Uint8Array());
 expect(typecheck.kind).toBe("run");
 if(typecheck.kind==="run"){
  expect(typecheck.argv).toEqual(["/bin/repo","typecheck","--","x/a.ts"]);
  expect(typecheck.cwd).toBe("/overlay/1111");
  expect(typecheck.env).toMatchObject({SEMIO_TEST_FILE_OFFLOAD:"never",SEMIO_MACHINE_STATE_DIRECTORY:"/checkout/.cache",SEMIO_WORKSPACE_ROOT:"/overlay/1111",SEMIO_LANGUAGE:"de"});
  const wrapped=await typecheck.finish({exitCode:1,stdout:new TextEncoder().encode("error TS2322"),stderr:new Uint8Array()});
  expect(JSON.parse(new TextDecoder().decode(wrapped.stdout))).toEqual({version:1,origin:"g1-m06",cut:cut(2,50),result:{kind:"typecheck",exitCode:1,tail:"error TS2322"}});
  expect(disposed,"the overlay is removed when the gate ends").toEqual(["1".repeat(32)]);
 }
 const tests=await make().begin(overlayRequest("tests"),signal,async()=>new Uint8Array());
 expect(tests.kind==="run"?tests.argv:[]).toEqual(["/bin/repo","test-file","--json","--","x/a.ts"]);
 held["x/a.ts"]=sha("drifted");
 const drifted=await make().begin(overlayRequest("tests"),signal,async()=>new Uint8Array());
 expect(drifted,"a base that differs is a fact about the request, not the machine").toMatchObject({kind:"refuse",reason:"input-differs"});
 if(drifted.kind==="refuse")expect(drifted.message).toContain("differs from the base of the changeset at: x/a.ts");
 if(drifted.kind==="refuse")expect(drifted.message).toContain("weicht von der Basis des Änderungssatzes ab bei: x/a.ts");
 held["x/a.ts"]=sha("old");held["x/new.ts"]=sha("exists");
 const exists=await make().begin(overlayRequest("tests"),signal,async()=>new Uint8Array());
 expect(exists.kind==="refuse"?exists.message:"").toContain("x/new.ts");
 delete held["x/new.ts"];
 expect(built).toHaveLength(2);
 expect(await make(null).begin(overlayRequest("tests"),signal,async()=>new Uint8Array()),"a worker without the overlay port refuses the request shape").toMatchObject({kind:"fail",code:3});
 const broken=await make(async()=>{throw Error("no clone");}).begin(overlayRequest("tests"),signal,async()=>new Uint8Array());
 expect(broken.kind==="refuse"?broken.message:"").toContain("cannot build the overlay");
});

test("a cargo gate runs `repo cargo` for the crates its manifests name in the workspace they share (the manifest of a non-root workspace is passed), declares the memory of its jobs, and wraps the exit status, the first errors and the tail",async()=>{
 const signal=new AbortController().signal,directory=temporary(),put=(path:string,text:string)=>{mkdirSync(dirname(join(directory,path)),{recursive:true});writeFileSync(join(directory,path),text);};
 put("Cargo.toml","[workspace]\nmembers=[]\n");put("hub/Cargo.toml","[workspace]\nmembers=[\"api\",\"core\"]\n");
 put("hub/api/Cargo.toml","[package]\nname=\"hubapi\"\nversion=\"0.1.0\"\n");put("hub/core/Cargo.toml","[package]\nname=\"hubcore\"\nversion=\"0.1.0\"\n");put("lone/Cargo.toml","[package]\nname=\"lone\"\nversion=\"0.1.0\"\n");
 const make=()=>createCheckoutTestsV1({root:"/checkout",replica:replica({origin:"g1-m06",digest:file=>({"hub/api/Cargo.toml":sha("old")} as Record<string,string|undefined>)[file]}),repo:"/bin/repo",environment:{PATH:"/bin"},...singleObservation,overlay:async()=>({directory,dispose:()=>{}})});
 const ask=(paths:readonly string[])=>make().begin(request({overlay:{entries:[{path:"hub/api/Cargo.toml",op:"write",base:sha("old"),after:sha("new")}],gate:{kind:"cargo",paths}}}),signal,async()=>new Uint8Array());
 const run=await ask(["hub/api/Cargo.toml","hub/core/Cargo.toml"]);
 expect(run.kind).toBe("run");
 if(run.kind==="run"){
  const jobs=run.argv[run.argv.indexOf("--jobs")+1]!;
  expect(run.argv).toEqual(["/bin/repo","cargo","--store=shared","--configuration=prototype","--","check","--keep-going","--tests","--message-format=json","--manifest-path","hub/Cargo.toml","--jobs",jobs,"-p","hubapi","-p","hubcore"]);
  expect(Number(jobs)).toBeGreaterThanOrEqual(1);
  expect(run.cwd).toBe(directory);
  expect(run.env).toMatchObject({SEMIO_MACHINE_STATE_DIRECTORY:"/checkout/.cache",SEMIO_WORKSPACE_ROOT:directory});
  const wrapped=await run.finish({exitCode:101,stdout:new TextEncoder().encode(""),stderr:new TextEncoder().encode("error: could not compile")});
  expect(JSON.parse(new TextDecoder().decode(wrapped.stdout))).toMatchObject({version:1,origin:"g1-m06",result:{kind:"cargo",exitCode:101,errors:{},built:[],tail:"error: could not compile"}});
 }
 const root=await ask(["lone/Cargo.toml"]);
 expect(root.kind==="run"?root.argv.slice(-2):[]).toEqual(["-p","lone"]);
 expect(root.kind==="run"?root.argv.includes("--manifest-path"):true,"a crate of the root workspace needs no manifest argument").toBe(false);
 const mixed=await ask(["hub/api/Cargo.toml","lone/Cargo.toml"]);
 expect(mixed,"manifests of two workspaces are not one cargo call").toMatchObject({kind:"fail"});
});

test("the overlay request satisfies its closed schema under both validators and both reject the same mutations",()=>{
 const base=JSON.parse(new TextDecoder().decode(overlayRequest("typecheck")));
 expect(checkoutTestProblemV1("Request",base)).toBeUndefined();
 expect(validator("Request")(base)).toBe(true);
 const mutations:Record<string,(value:any)=>void>={extraOverlay:value=>{value.overlay.extra=1;},badOp:value=>{value.overlay.entries[0].op="move";},badDigest:value=>{value.overlay.entries[0].after="zz";},noEntries:value=>{value.overlay.entries=[];},noPaths:value=>{value.overlay.gate.paths=[];},badKind:value=>{value.overlay.gate.kind="rust";},extraEntry:value=>{value.overlay.entries[0].mode=1;}};
 for(const [name,mutate] of Object.entries(mutations)){const copy=JSON.parse(JSON.stringify(base));mutate(copy);expect(checkoutTestProblemV1("Request",copy),name).not.toBeUndefined();expect(validator("Request")(copy),name).toBe(false);}
});

test("the type check of a changeset runs within the reservation of its task and asks the gate for nothing more, its test files and an ordinary file keep asking for themselves",async()=>{
 const {checkoutRunEnvironmentV1}=await import("../👷️worker/🟦️.ts"),{withHostCapacityV1,newHostCapacityIdV1}=await import("../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts"),{BUILD_HOST_CAPACITY_POLICY_V1:capacity}=await import("../../../../🌡️host-capacity/🎛️control/🟦️.ts");
 const held:Record<string,string>={"x/a.ts":sha("old"),"x/gone.ts":sha("g"),"a/b.ts":sha("file")},folder=temporary(),directory=temporary(),worker=()=>createCheckoutTestsV1({root:"/checkout",replica:replica({origin:"g1-m06",digest:file=>held[file]}),repo:"/bin/repo",environment:{PATH:"/bin"},...singleObservation,overlay:async()=>({directory:folder,dispose:()=>{}})});
 const ask=(megabytes:number)=>({id:newHostCapacityIdV1(),operation:"exec" as const,priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1}),control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:()=>new Promise<void>(done=>setImmediate(done))};
 await withHostCapacityV1({directory,policy:capacity,control,environment:{},request:ask(64)},async outer=>{
  for(const [name,bytes,inherits] of [["typecheck",overlayRequest("typecheck"),true],["tests",overlayRequest("tests"),false],["file",request(),false]] as const){
   const begun=await worker().begin(bytes,new AbortController().signal,async()=>new Uint8Array());if(begun.kind!=="run")throw Error(name+JSON.stringify(begun));
   const environment=checkoutRunEnvironmentV1(begun,outer.environment);expect(environment.SEMIO_HOST_CAPACITY_GRANT,name).toBe(inherits?outer.id:undefined);
   if(inherits)await withHostCapacityV1({directory,policy:capacity,control,environment,request:ask(1048576)},async inner=>{expect(inner.inherited).toBe(true);expect(inner.id).toBe(outer.id);expect(inner.reservedMegabytes).toBe(64);});
   begun.dispose();
  }
 });
});

test("a gate of a changeset goes through the scheduler: the delta travels as input files named by digest, the worker checks its bases and builds the overlay, and the typecheck exit status and tail come back with the worker's origin",async()=>{
 const reads:string[]=[],overlay=temporary(),bytes=new Map([[sha("new"),new TextEncoder().encode("new")],[sha("n2"),new TextEncoder().encode("n2")]]);
 const port:CheckoutTestOverlayPortV1=async asked=>{for(const row of asked.entries)if(row.after!==undefined)reads.push(row.path+"="+new TextDecoder().decode(await asked.read(row.after)));return{directory:overlay,text:()=>stagedTextDigestV1(asked.entries),dispose:()=>{reads.push("disposed");}};};
 const {ask}=fixture({overlay:port,worker:{digest:file=>({"x/a.ts":sha("old"),"x/gone.ts":sha("g")} as Record<string,string|undefined>)[file]},argv:(_,file)=>program(file,"process.stdout.write('x/a.ts(1,1): error TS2322\\n');process.exit(1);")});
 const value={entries:OVERLAY_ENTRIES,gate:{kind:"typecheck" as const,paths:["x/a.ts"]}};
 const done=await ask("x/a.ts",{overlay:{value,bytes}});
 expect(done.kind,JSON.stringify(done)).toBe("done");
 if(done.kind==="done"){expect(done.origin).toBe("g1-m06");expect(done.exitCode).toBe(1);expect(done.result).toMatchObject({kind:"typecheck",exitCode:1,tail:expect.stringContaining("TS2322")});}
 expect(reads).toEqual(["x/a.ts=new","x/new.ts=n2","disposed"]);
 const silent=fixture({overlay:async asked=>({...await port(asked),text:undefined}),worker:{digest:file=>({"x/a.ts":sha("old"),"x/gone.ts":sha("g")} as Record<string,string|undefined>)[file]},argv:(_,file)=>program(file,"process.exit(0);")}),unnamed=await silent.ask("x/a.ts",{overlay:{value,bytes}});
 expect(unnamed.kind,"an answer that does not name the staged text it ran on is not taken").toBe("local");
 const drift=fixture({overlay:port,worker:{digest:()=>sha("other")}}),refused=await drift.ask("x/a.ts",{overlay:{value,bytes}});
 expect(refused.kind,"a replica that differs from the base is refused, the gate then runs here").toBe("local");
 expect(checkoutTestOverlayInputV1(sha("new"))).toBe("checkout-test/overlay/"+sha("new"));
});

test("H159: a file that declares needs is claimed only by a machine that has them: the others answer typed and the next is asked, no machine with them is a typed answer and never a run",async()=>{
 const lacking=async():Promise<TestFileNeedsOutcomeV1>=>({met:false,unmet:[{kind:"managed",id:"cargo-nextest"}],provisioned:[]}),equipped=async():Promise<TestFileNeedsOutcomeV1>=>({met:true,provisioned:["cargo-nextest"]}),needs={managed:["cargo-nextest"]};
 const mixed=fixture({peers:["g1-m05","g1-m06"],spread:"g1-m05",others:{"g1-m05":{}},needsFor:{"g1-m05":lacking,"g1-m06":equipped}}),done=await mixed.ask("a/ok.ts",{needs});
 expect(done.kind).toBe("done");
 if(done.kind==="done")expect(done.origin).toBe("g1-m06");
 expect(mixed.log.pins,"the machine without the tool is asked first and the next one takes the file").toEqual([undefined,"g1-m06"]);
 const nobody=fixture({peers:["g1-m05","g1-m06"],spread:"g1-m05",others:{"g1-m05":{}},needsFor:{"g1-m05":lacking,"g1-m06":lacking}}),unmet=await nobody.ask("a/ok.ts",{needs});
 expect(unmet).toMatchObject({kind:"unmet",origin:"g1-m06",unmet:[{kind:"managed",id:"cargo-nextest"}]});
 expect(unmet.kind==="unmet"?unmet.detail:"").toContain("cargo-nextest");
 expect(unmet.kind==="unmet"?unmet.detail:"").toContain("Maschinen");
 expect(nobody.log.pins).toEqual([undefined,"g1-m06"]);
 const crowded=fixture({peers:["g1-m06","g1-m05"],spread:"g1-m05",busyFor:1,others:{"g1-m05":{}},needsFor:{"g1-m05":lacking,"g1-m06":equipped}}),late=await crowded.ask("a/ok.ts",{needs});
 expect(late.kind,"a machine that was too busy to answer may have the tool: it is asked again, not counted as lacking").toBe("done");
 expect(crowded.log.pins).toEqual([undefined,undefined,"g1-m06"]);
 const plain=fixture({needsFor:{"g1-m06":async()=>{throw Error("a file without needs is never checked");}}});
 expect((await plain.ask("a/ok.ts")).kind).toBe("done");
});

test("a machine without a pinned tool is passed over and the next one takes the file, every Ready machine is asked before the file is given up, and then it is a typed lack, never a red",async()=>{
 const toolless=(_:string,file:string):readonly string[]=>program(file,`process.stdout.write('bun test v1.4.2\\n');require('fs').writeFileSync(process.env.SEMIO_TEST_FILE_RESULT,${JSON.stringify(RESULT(file,true).replace('"fail":1','"fail":1,"error":"[toolchain] The pinned test tool bazel is not provisioned on this host (tried: x)"'))});process.exit(1);`);
 const names=["g1-m01","g1-m02","g1-m03","g1-m04","g1-m05","g1-m07","g1-m06"],bare=Object.fromEntries(names.slice(0,-1).map(origin=>[origin,{}])),lacking=Object.fromEntries(Object.keys(bare).map(origin=>[origin,toolless]));
 const one=fixture({peers:names,spread:"g1-m01",others:bare,argvFor:lacking}),done=await one.ask("a/ok.ts");
 expect(done.kind).toBe("done");
 if(done.kind==="done")expect(done.origin).toBe("g1-m06");
 expect(one.log.pins.length,"more machines than one round of candidates were asked").toBe(names.length);
 const none=fixture({peers:names,spread:"g1-m01",others:bare,argvFor:{...lacking,"g1-m06":toolless}});
 expect(await none.ask("a/ok.ts")).toMatchObject({kind:"unmet",missingTool:"bazel",unmet:[{kind:"managed",id:"bazel"}]});
 expect(none.log.pins.length).toBe(names.length);
});

test("H159: the typed answer of a machine that lacks a need satisfies its closed schema under both validators and is told from a verdict and from a fault",()=>{
 const check=validator("Unmet"),good:CheckoutTestUnmetV1={version:1,origin:"g1-m05",cut:cut(1,2),unmet:[{kind:"managed",id:"cargo-nextest"}],message:{en:"x",de:"y"}};
 expect(check(good),JSON.stringify(check.errors?.[0])).toBe(true);
 expect(checkoutTestProblemV1("Unmet",good)).toBeUndefined();
 const mutations:Record<string,(value:any)=>void>={extra:value=>{value.extra=1;},none:value=>{value.unmet=[];},kind:value=>{value.unmet[0].kind="magic";},noMessage:value=>{delete value.message;},noGerman:value=>{delete value.message.de;}};
 for(const [name,mutate] of Object.entries(mutations)){
  const copy=JSON.parse(JSON.stringify(good));mutate(copy);
  expect(check(copy),name+" ajv").toBe(false);
  expect(checkoutTestProblemV1("Unmet",copy),name+" in-repo").toBeDefined();
 }
 const bytes=new TextEncoder().encode(JSON.stringify(good));
 expect(checkoutTestUnmetOfV1(bytes)).toEqual(good);
 expect(checkoutTestUnmetOfV1(new TextEncoder().encode(JSON.stringify({version:1,origin:"g",cut:cut(1,1),result:{}})))).toBeUndefined();
 expect(checkoutTestUnmetOfV1(new TextEncoder().encode("not json"))).toBeUndefined();
 expect(checkoutTestFaultOfV1(bytes)).toBeUndefined();
 const request={version:1,nonce:"0".repeat(32),file:"a/b.ts",fileSha256:sha("x"),cut:cut(1,2),language:"en",budgetSeconds:60,needs:{managed:["cargo-nextest"],system:["sw_vers"],conditions:["dependency-image-headroom"]}},checkRequest=validator("Request");
 expect(checkRequest(request)).toBe(true);
 expect(checkoutTestProblemV1("Request",request)).toBeUndefined();
 for(const bad of [{managed:["Cargo"]},{extra:[]},{managed:"cargo-nextest"}]){expect(checkRequest({...request,needs:bad})).toBe(false);expect(checkoutTestProblemV1("Request",{...request,needs:bad})).toBeDefined();}
});

test("the action declares the need of its file: the megabytes of its budget row, the class megabytes for a file nobody measured",async()=>{
 const sized=fixture(),plain=fixture();
 const outcome=await sized.ask("a/ok.ts",{needMegabytes:1400});
 expect(outcome.kind,JSON.stringify(outcome)).toBe("done");
 expect(sized.log.properties).toContainEqual({name:"semio-peak-mb",value:"1400"});
 expect(sized.log.properties).toContainEqual({name:"semio-need-class",value:"test-file"});
 expect((await plain.ask("a/ok.ts")).kind).toBe("done");
 expect(plain.log.properties).toContainEqual({name:"semio-peak-mb",value:"1536"});
});

test("an outstanding replica observation respects its deadline and caller cancellation",async()=>{
 for(const row of observationCases){
  const controller=new AbortController();
  let observed:AbortSignal|undefined;
  const waiting=awaitCheckoutRevisionV1({replica:replica({origin:"g1-test",cut:async(signal?:AbortSignal)=>{
   observed=signal;
   if(row.stop==="caller")queueMicrotask(()=>controller.abort());
   return new Promise<never>(()=>{});
  }}),file:"f.ts",fileSha256:sha("file"),need:cut(1,1),signal:controller.signal,waitMilliseconds:30});
  const result=await Promise.race([waiting.then(value=>value.held?"held":value.reason,()=>controller.signal.aborted?"cancelled":"error"),Bun.sleep(500).then(()=>"hung")]);
  expect(result,row.stop).toBe(row.result);
  expect(observed?.aborted).toBe(true);
 }
});

test.skipIf(!process.env.SEMIO_TEST_FLEET_READER)("checkout selection reads the native readiness snapshot of its own store",async()=>{
 const root=temporary(),store=join(root,"store"),now=Date.now(),machine=join(root,".cache","f");
 mkdirSync(machine,{recursive:true});
 writeFileSync(join(machine,"machine.json"),JSON.stringify({originId:"g1-self",groupId:"g1",storeRoot:store}));
 for(const [name,platform,ready] of [["g1-self","windows",true],["g1-peer","windows",true],["g1-other","linux",true],["g1-busy","windows",false]] as const){
  const directory=join(store,"v1","origins",name);
  mkdirSync(directory,{recursive:true});
  writeFileSync(join(directory,"ready.json"),JSON.stringify({version:1,origin:name,platform,ready,state:ready?"ready":"running",updatedMs:now,stage:"tools"}));
 }
 const view=fleetCheckoutReplicaV1(root,()=>now,process.env.SEMIO_TEST_FLEET_READER)!;
 expect(await view.ready()).toEqual({ready:true,detail:"ready"});
 expect(await view.peers!("win32-x64")).toEqual(["g1-peer"]);
 expect(await view.peers!("linux-x64")).toEqual(["g1-other"]);
 expect(await view.peers!("win32-x64",undefined,"g1-peer")).toEqual(["g1-peer"]);
 expect(await view.peers!("win32-x64",undefined,"g1-other")).toEqual([]);
 expect(await view.peers!("win32-x64",undefined,"g1-missing")).toEqual([]);
 const stop=AbortSignal.abort(Error("named observation cancelled"));
 await expect(view.peers!("win32-x64",stop,"g1-peer")).rejects.toThrow("named observation cancelled");
});

test("an unavailable worker observation keeps the requested test local",async()=>{
 const gate=await checkoutTestGateV1({mode:"always",host:async()=>"admit",idle:async()=>{throw Error("store unavailable");}});
 expect(gate).toEqual({offload:false,reason:"no-idle-machine"});
});

test("neutral checkout output stream vectors match independent Python and the follower",async()=>{
 const corpus=JSON.parse(readFileSync(fileURLToPath(new URL("./🌊️stream/🔣️.json",import.meta.url)),"utf8")) as {version:number;nonce:string;cases:{name:string;frames:Record<string,unknown>[];rest:string;expected:{streamed:string;remainder:string;bytes:number}}[]};
 const streamSchema=JSON.parse(readFileSync(fileURLToPath(new URL("./🌊️stream/🧬️.json",import.meta.url)),"utf8"));
 expect(ajv.validate(streamSchema,corpus),JSON.stringify(ajv.errors)).toBe(true);
 const oracle=spawnSync(testPythonV1()??"python3",["-I",fileURLToPath(new URL("./🌊️stream/🐍️.py",import.meta.url))],{input:JSON.stringify(corpus),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(corpus.cases.map(item=>item.expected));
 for(const item of corpus.cases){
  const values=new Map(item.frames.map((frame,index)=>{
   const raw=typeof frame.raw==="string"?new TextEncoder().encode(frame.raw):new TextEncoder().encode(JSON.stringify(frame));
   return [checkoutTestChunkKeyV1(corpus.nonce,index),encodeProtobufV1(REAPI_V1.actionResult,{stderr_raw:raw})] as const;
  }));
  let streamed="";
  const follower=followCheckoutTestChunksV1({nonce:corpus.nonce,signal:new AbortController().signal,pollMilliseconds:1,read:async key=>values.get(key),onText:text=>{streamed+=text;}});
  await follower.stop();
  expect({streamed,remainder:follower.finish(Buffer.from(item.rest,"base64")),bytes:follower.bytes()},item.name).toEqual(item.expected);
 }
});


const fleetOutputActor=process.env.SEMIO_TEST_FLEET_OUTPUT_ACTOR;

test.skipIf(!fleetOutputActor)("selected native output follows the independent checkout stream vectors",async()=>{
 const corpus=JSON.parse(readFileSync(fileURLToPath(new URL("./🌊️stream/🔣️.json",import.meta.url)),"utf8")) as {nonce:string;cases:{name:string;frames:Record<string,unknown>[];rest:string;expected:{streamed:string;remainder:string;bytes:number}}[]};
 const typed=(frame:Record<string,unknown>)=>new TextEncoder().encode(typeof frame.raw==="string"?frame.raw:JSON.stringify(frame));
 const first=corpus.cases[0]!.frames[0]!;
 const actor=openNativeCheckoutOutputV1(fleetOutputActor!,corpus.nonce,new AbortController().signal);
 try{expect(await actor.accept(typed(first))).toMatchObject({accepted:true,index:1,offset:2,ended:false,text:"a",origin:"worker-a",checkpoint:{pending:[226],started:true}});}
 finally{await actor.close();}
 for(const item of corpus.cases){
  const values=new Map(item.frames.map((frame,index)=>[checkoutTestChunkKeyV1(corpus.nonce,index),encodeProtobufV1(REAPI_V1.actionResult,{stderr_raw:typed(frame)})] as const));
  let streamed="";
  const follower=followCheckoutTestChunksV1({nonce:corpus.nonce,signal:new AbortController().signal,pollMilliseconds:1,
   read:async key=>values.get(key),onText:text=>{streamed+=text;}},fleetOutputActor);
  await follower.stop();
  expect(streamed,item.name).toBe(item.expected.streamed);
  expect(follower.bytes(),item.name).toBe(item.expected.bytes);
  expect(follower.finish(Buffer.from(item.rest,"base64")),item.name).toBe(item.expected.remainder);
 }
});

test("selected native output can fall back before text and stops on parent cancellation",async()=>{
 const nonce="0123456789abcdef0123456789abcdef";
 const frames=[{version:1,nonce,index:0,offset:0,origin:"worker-a",data:"YQ==",last:false},
  {version:1,nonce,index:1,offset:1,origin:"worker-a",data:"Yg==",last:true}] as const;
 const values=new Map(frames.map(frame=>[checkoutTestChunkKeyV1(nonce,frame.index),
  encodeProtobufV1(REAPI_V1.actionResult,{stderr_raw:encodeCheckoutTestChunkV1(frame)})] as const));
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"stream-missing-"));
 try{
  for(const cancel of [false,true]){
   const controller=new AbortController(),displayed:string[]=[];
   const follower=followCheckoutTestChunksV1({nonce,signal:controller.signal,pollMilliseconds:1,
    read:async key=>values.get(key),onText:piece=>{displayed.push(piece);if(cancel)controller.abort();}},
   cancel&&fleetOutputActor?fleetOutputActor:join(root,"absent-effector"));
   await follower.stop();
   expect(displayed.join("")).toBe(cancel?"a":"ab");
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test.skipIf(process.platform==="win32")("selected native output never repeats delivered text on transport exit and resumes partial initial bytes",async()=>{
 const nonce="0123456789abcdef0123456789abcdef";
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"stream-exit-"));
 try{
  const corpus=JSON.parse(readFileSync(fileURLToPath(new URL("./🌊️stream/🔣️checkpoint.json",import.meta.url)),"utf8")) as {cases:{name:string;first:string;second:string;rest:string;shown:string;checkpoint:{pending:number[];started:boolean};pieces:string[];remainder:string}[]};
  for(const item of corpus.cases){
   const first=Buffer.from(item.first,"hex"),second=Buffer.from(item.second,"hex");
   const frames=[{version:1,nonce,index:0,offset:0,origin:"worker-a",data:first.toString("base64"),last:false},
    {version:1,nonce,index:1,offset:first.length,origin:"worker-a",data:second.toString("base64"),last:true}] as const;
   const values=new Map(frames.map(frame=>[checkoutTestChunkKeyV1(nonce,frame.index),
    encodeProtobufV1(REAPI_V1.actionResult,{stderr_raw:encodeCheckoutTestChunkV1(frame)})] as const));
   const binary=join(root,item.name);
   const acknowledgement=JSON.stringify({accepted:true,index:1,offset:first.length,ended:false,text:item.shown,origin:"worker-a",checkpoint:item.checkpoint});
   writeFileSync(binary,`#!/bin/sh\nIFS= read -r open\nprintf '%s\\n' '{"ready":true}'\nIFS= read -r first\nprintf '%s\\n' '${acknowledgement}'\nIFS= read -r second\nexit 7\n`,{mode:0o700});
   const displayed:string[]=[],reads:string[]=[];
   const follower=followCheckoutTestChunksV1({nonce,signal:new AbortController().signal,pollMilliseconds:1,
    read:async key=>{reads.push(key);return values.get(key);},onText:piece=>{displayed.push(piece);}},binary);
   await follower.stop();
   expect(displayed,item.name).toEqual(item.pieces);
   expect(follower.bytes(),item.name).toBe(first.length+second.length);
   expect(follower.finish(Buffer.from(item.rest,"hex")),item.name).toBe(item.remainder);
   const ordered=frames.map(frame=>checkoutTestChunkKeyV1(nonce,frame.index));
   expect(reads.filter((key,index)=>index===0||key!==reads[index-1])).toEqual(ordered);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("checkout output bounds accepted bytes before delivery on either reader",async()=>{
 const limits=JSON.parse(readFileSync(fileURLToPath(new URL("./🌊️stream/🔣️limits.json",import.meta.url)),"utf8")) as {cases:{index:number;bytes:number;accepted:boolean}[]};
 const key=checkoutTestChunkKeyV1(NONCE,0);
 for(const item of limits.cases.filter(row=>row.index===0)){
  const data=Buffer.alloc(item.bytes,120),raw=Buffer.from(JSON.stringify({version:1,nonce:NONCE,index:0,offset:0,origin:"worker",last:false,data:data.toString("base64")}));
  const wire=encodeProtobufV1(REAPI_V1.actionResult,{stderr_raw:raw});
  for(const executable of fleetOutputActor?[undefined,fleetOutputActor]:[undefined]){
   let shown=0;
   const follow=followCheckoutTestChunksV1({nonce:NONCE,pollMilliseconds:1,signal:new AbortController().signal,
    read:async hash=>hash===key?wire:undefined,onText:text=>{shown+=text.length;}},executable);
   await follow.stop();
   expect(shown).toBe(item.accepted?item.bytes:0);
   expect(follow.bytes()).toBe(shown);
  }
 }
});

const offsetAckCases=JSON.parse(readFileSync(fileURLToPath(new URL("./🌊️stream/offset-ack.json",import.meta.url)),"utf8")) as {version:number;nonce:string;rest:string;cases:{name:string;frames:CheckoutTestChunkV1[];acks:Record<string,unknown>[];expected:{streamed:string;remainder:string;bytes:number}}[]};

test("neutral offset acknowledgment vectors agree with independent decoding and closed schemas",()=>{
 const validCorpus=ajv.compile({...offsetAckSchema,definitions:{Chunk:schema.definitions.Chunk,Ack:streamSession.definitions.accepted}});
 expect(validCorpus(offsetAckCases),JSON.stringify(validCorpus.errors)).toBe(true);
 const validChunk=validator("Chunk"),validAck=ajv.compile(streamSession.definitions.accepted);
 const input={version:offsetAckCases.version,nonce:offsetAckCases.nonce,cases:offsetAckCases.cases.map(item=>({...item,rest:offsetAckCases.rest}))};
 const oracle=spawnSync(testPythonV1()??"python3",["-I",fileURLToPath(new URL("./🌊️stream/🐍️.py",import.meta.url))],{input:JSON.stringify(input),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(offsetAckCases.cases.map(item=>item.expected));
 for(const item of offsetAckCases.cases){
  expect(item.frames.length,item.name).toBe(item.acks.length);
  for(const frame of item.frames)expect(validChunk(frame),item.name).toBe(true);
  for(const ack of item.acks)expect(validAck(ack),item.name).toBe(true);
 }
});

test.skipIf(process.platform==="win32")("bad native offsets restore the acknowledged decoder without publishing incorrect text",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"offset-ack-"));
 try{
  for(const item of offsetAckCases.cases){
   const binary=join(root,item.name),steps=item.acks.map(ack=>`IFS= read -r frame\nprintf '%s\\n' '${JSON.stringify(ack)}'\n`).join("");
   writeFileSync(binary,`#!/bin/sh\nIFS= read -r open\nprintf '%s\\n' '{"ready":true}'\n${steps}sleep 1\n`,{mode:0o700});
   const values=new Map(item.frames.map((frame,index)=>[checkoutTestChunkKeyV1(offsetAckCases.nonce,index),encodeProtobufV1(REAPI_V1.actionResult,{stderr_raw:encodeCheckoutTestChunkV1(frame)})] as const));
   let streamed="";
   const follower=followCheckoutTestChunksV1({nonce:offsetAckCases.nonce,signal:new AbortController().signal,pollMilliseconds:1,read:async key=>values.get(key),onText:text=>{streamed+=text;}},binary);
   await follower.stop();
   expect({streamed,remainder:follower.finish(Buffer.from(offsetAckCases.rest,"base64")),bytes:follower.bytes()},item.name).toEqual(item.expected);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("checkout admission resamples the reported physical metric and honors cancellation",async()=>{
 const path=join(temporary(),"host.json"),environment={SEMIO_REMOTE_EXECUTION_HOST_VIEW:path,SEMIO_HOST_CAPACITY_DIRECTORY:dirname(path)};
 const signal=new AbortController().signal;
 for(const availableMegabytes of [4096,139]){
  const host={version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:null,openFiles:1000,openFilesMaximum:200000,attachedImages:null};
  writeFileSync(path,JSON.stringify({host,grants:[],waiters:[]}));
  expect(await remoteExecutionAvailableMegabytesV1(environment,signal)).toBe(availableMegabytes);
 }
 await expect(remoteExecutionAvailableMegabytesV1(environment,AbortSignal.abort())).rejects.toThrow();
});

const fakeImplementation=(verdict:()=>Readonly<{ready:boolean;detail:string}>,asked:string[],hold?:Promise<void>):CheckoutTestImplementationPortV1=>{
 let seen:CheckoutServesImplementationV1|undefined;
 return{observe:()=>seen,checked:async()=>undefined,subscribe:()=>()=>{},prove:async()=>({exact:true}),async promote(cut){asked.push(cut);seen={state:"promoting",sinceMs:1};await hold;const answer=verdict();seen=answer.ready?{state:"sealed"}:{state:"failed",atMs:asked.length,detail:answer.detail};return answer;}};
};

test("a worker promotes its sealed implementation to the live tree of its replica once per cut before it runs anything, and refuses with the bilingual serve verdict when it cannot, writing the failure once as the launcher refusal",async()=>{
 const signal=new AbortController().signal,asked:string[]=[],refused:string[]=[];
 let verdict:{ready:boolean;detail:string}={ready:true,detail:""};
 const make=()=>createCheckoutTestsV1({root:"/checkout",replica:replica({origin:"g1-m06"}),repo:"/bin/repo",environment:{PATH:"/bin"},...singleObservation,implementation:fakeImplementation(()=>verdict,asked),refused:message=>refused.push(message)});
 const run=await make().begin(request(),signal);
 expect(run.kind).toBe("run");
 expect(asked).toHaveLength(1);
 verdict={ready:false,detail:"blocked: a.ts:1:1 broken"};
 const refused1=await make().begin(request(),signal);
 expect(refused1,"not serving until promoted passes by itself").toMatchObject({kind:"refuse",reason:"not-ready",momentary:true});
 if(refused1.kind==="refuse"){
  expect(refused1.message).toContain("the promotion of the new implementation failed (blocked: a.ts:1:1 broken)");
  expect(refused1.message).toContain("ist gescheitert (blocked: a.ts:1:1 broken)");
 }
 expect(refused).toEqual(["blocked: a.ts:1:1 broken"]);
});

test("the serve verdict a worker reports to its load report is the one its begin applies: promoting without waiting, then sealed",async()=>{
 const signal=new AbortController().signal,asked:string[]=[];let release=():void=>{};
 const hold=new Promise<void>(done=>{release=done;}),tests=createCheckoutTestsV1({root:"/checkout",replica:replica({origin:"g1-m06"}),repo:"/bin/repo",environment:{PATH:"/bin"},...singleObservation,implementation:fakeImplementation(()=>({ready:true,detail:""}),asked,hold),now:()=>5000});
 const first=await tests.serving!(signal);
 expect(first).toMatchObject({serves:false,reason:"promoting"});
 expect((await tests.serving!(signal)).reason).toBe("promoting");
 expect(asked,"the promotion started once and is not asked again while it runs").toHaveLength(1);
 release();await hold;await Bun.sleep(0);
 expect(await tests.serving!(signal)).toMatchObject({serves:true,reason:"sealed"});
});

test("while its implementation is promoted a worker serves with the last complete state when that state serves, says so and pins the run to it; a state whose own sources changed does not serve",async()=>{
 const signal=new AbortController().signal,asked:string[]=[],state="0123456789ab".padEnd(64,"c");let serves=true;
 const tests=createCheckoutTestsV1({root:"/checkout",replica:replica({origin:"g1-m06"}),repo:"/bin/repo",environment:{PATH:"/bin"},...singleObservation,implementation:fakeImplementation(()=>({ready:false,detail:"still building"}),asked,new Promise<void>(()=>undefined)),previous:async()=>({state,serves,environment:{SEMIO_SEALED_STATE:state}}),now:()=>5000});
 expect(await tests.serving!(signal)).toMatchObject({serves:true,reason:"previous",detail:state});
 const run=await tests.begin(request(),signal);
 expect(run.kind).toBe("run");
 if(run.kind==="run"){expect(run.env.SEMIO_SEALED_STATE).toBe(state);run.dispose();}
 serves=false;
 expect(await tests.serving!(signal)).toMatchObject({serves:false,reason:"promoting"});
});

test("a worker that does not serve still runs the operations that bring it back, without waiting for the promotion, offers the recovery property while it serves nothing else and drops it once it serves, and publishes every verdict for the store",async()=>{
 const signal=new AbortController().signal,asked:string[]=[],ran:string[]=[],published:string[]=[];let release=():void=>{};
 const hold=new Promise<void>(done=>{release=done;}),operation=(id:string)=>new TextEncoder().encode(JSON.stringify({version:1,kind:"operation",nonce:"2".repeat(32),operation:{id,arguments:{}}}));
 const tests=createCheckoutTestsV1({root:"/checkout",replica:replica({origin:"g1-m06"}),repo:"/bin/repo",environment:{PATH:"/bin"},...singleObservation,implementation:fakeImplementation(()=>({ready:true,detail:""}),asked,hold),operations:{capabilities:["tools","test"],async begin(request){ran.push(request.operation.id);return{kind:"fail",code:3,message:"ran"};}},published:verdict=>published.push(`${verdict.reason}:${verdict.serves}`),now:()=>5000});
 const recovery={name:"semio-serving",value:"recovery"};
 expect(tests.properties).not.toContainEqual(recovery);
 await tests.refreshProperties!(signal);
 expect(tests.properties,"while promoting it offers only recovery to the placement").toContainEqual(recovery);
 expect(await tests.begin(operation("tools setup"),signal)).toMatchObject({kind:"fail",message:"ran"});
 const refused=await Promise.race([tests.begin(operation("test-file"),signal),Bun.sleep(50).then(()=>"waiting")]);
 expect(refused,"test-file waits for the promotion").toBe("waiting");
 expect(ran).toEqual(["tools setup"]);
 release();await hold;await Bun.sleep(0);
 await tests.refreshProperties!(signal);
 expect(tests.properties,"once sealed the recovery property is gone").not.toContainEqual(recovery);
 expect(published,"each refresh publishes the verdict of the worker as a whole").toEqual(["promoting:false","sealed:true"]);
});

test("the real implementation port runs `repo` with SEMIO_REPO_SEAL=promote in the checkout, proves every ask anew, remembers its end only to be observed, reports the tail of a failure and lets each state be observed",async()=>{
 if(process.platform==="win32")return;
 const directory=temporary(),counter=join(directory,"count"),script=join(directory,"repo");
 writeFileSync(script,`#!/bin/sh\nif [ "$SEMIO_REPO_SEAL" != promote ] || [ "$PWD" != "$(cd ${directory} && pwd -P)" ]; then echo wrong environment >&2; exit 7; fi\necho x >> ${counter}\nif [ -f ${directory}/blocked ]; then echo "blocked: a.ts:1:1 broken" >&2; exit 1; fi\nexit 0\n`,{mode:0o755});
 const port=promoteImplementationV1(directory,script,{PATH:process.env.PATH??"/usr/bin:/bin"},300000,()=>42,undefined,()=>{}),signal=new AbortController().signal;
 expect(port.observe("c1")).toBeUndefined();
 const flight=port.promote("c1",signal);
 expect(port.observe("c1")).toEqual({state:"promoting",sinceMs:42});
 expect(await flight).toEqual({ready:true,detail:""});
 expect(port.observe("c1")).toEqual({state:"sealed"});
 expect(await port.promote("c1",signal),"the same cut is proven again, and this checkout proves nothing").toEqual({ready:true,detail:""});
 expect(readFileSync(counter,"utf8").trim().split("\n")).toHaveLength(2);
 writeFileSync(join(directory,"blocked"),"");
 const failed=await port.promote("c2",signal);
 expect(failed.ready).toBe(false);
 expect(failed.detail).toContain("blocked: a.ts:1:1 broken");
 expect(port.observe("c2")).toMatchObject({state:"failed",atMs:42});
 rmSync(join(directory,"blocked"));
 expect(await port.promote("c2",signal),"a failure is not remembered").toEqual({ready:true,detail:""});
 expect(port.observe("c2")).toEqual({state:"sealed"});
});

/** 🧫️ A replica whose cut the test moves, over the real single flight with a proof and a promotion the test answers. */
const movingWorker=(pinned:Partial<Readonly<{previous:CheckoutTestPreviousStatePortV1;held:()=>readonly string[]}>>={},named:Readonly<Record<string,string>>={})=>{
 let cut=1,proofs=0,promotions=0,exact:boolean|"held"=true,release:(ready:boolean)=>void=()=>{};
 const published:string[]=[],moves:number[]=[],moving={...replica({origin:"g1-m06"}),cut:async()=>({"g1-m01":{segment:1,bytes:cut}})};
 const implementation=createImplementationFlightV1({now:()=>5000,
  prove:async()=>{proofs++;return exact===true?{exact:true}:{exact:false,reason:"source",detail:"a.ts"};},
  promote:()=>{promotions++;return new Promise(answer=>{release=ready=>answer({ready,detail:ready?"":"blocked: a.ts:1:1 broken"});});}});
 const tests=createCheckoutTestsV1({root:"/checkout",replica:moving,repo:"/bin/repo",environment:{PATH:"/bin"},...singleObservation,implementation,operations:{capabilities:["test"],async begin(){return{kind:"fail",code:3,message:"ran"};}},published:verdict=>published.push(`${verdict.reason}:${verdict.serves}`),now:()=>5000,...pinned});
 tests.subscribe!(()=>moves.push(published.length));
 const job=new TextEncoder().encode(JSON.stringify({version:1,kind:"operation",nonce:"3".repeat(32),operation:{id:"test-file",arguments:{}},...named}));
 return{tests,published,moves,counts:()=>({proofs,promotions}),write:()=>{cut++;},tree:(state:boolean)=>{exact=state;},release:(ready:boolean)=>release(ready),begin:(signal:AbortSignal=new AbortController().signal)=>tests.begin(job,signal)};
};
const pending=(work:Promise<unknown>):Promise<unknown>=>Promise.race([work,Bun.sleep(30).then(()=>"waiting")]);
import {createCheckoutTestPinnedStateV1} from "../🪢️pinned/🟦️.ts";
import type {CheckoutTestPreviousStatePortV1} from "../👷️worker/🟦️.ts";
import {pinOwnerTokenV1,pinScopePolicyV1} from "../../../../🏛️sealed/🪪️pin-scope/🟦️.ts";
const serving={name:"semio-serving",value:"recovery"},signalless=()=>new AbortController().signal;

test("a write that leaves the sealed implementation exact keeps the worker serving: nothing is promoted, the placement never sees it stop and a job runs at once",async()=>{
 const worker=movingWorker();
 for(let round=0;round<3;round++){
  worker.write();
  await worker.tests.refreshProperties!(signalless());
  expect(worker.tests.properties).not.toContainEqual(serving);
 }
 worker.write();
 expect(await worker.begin()).toMatchObject({kind:"fail",message:"ran"});
 expect(worker.counts()).toEqual({proofs:4,promotions:0});
 expect(worker.published).toEqual(["sealed:true","sealed:true","sealed:true"]);
 expect(worker.moves).toEqual([]);
});

test("the end of a promotion is published and announced at once, without waiting for the next refresh",async()=>{
 const worker=movingWorker();
 worker.tree(false);
 await worker.tests.refreshProperties!(signalless());
 expect(worker.published).toEqual(["promoting:false"]);
 expect(worker.tests.properties).toContainEqual(serving);
 worker.release(true);await Bun.sleep(5);
 expect(worker.published).toEqual(["promoting:false","sealed:true"]);
 expect(worker.tests.properties).not.toContainEqual(serving);
 expect(worker.moves).toEqual([2]);
});

test("a job asked after the tree changed never runs on the older implementation a promotion in flight is sealing: it waits for the run of its own cut",async()=>{
 const worker=movingWorker();
 worker.tree(false);
 const first=worker.begin();
 expect(await pending(first)).toBe("waiting");
 worker.write();
 const second=worker.begin();
 expect(await pending(second)).toBe("waiting");
 worker.release(true);
 expect(await first).toMatchObject({kind:"fail",message:"ran"});
 expect(await pending(second),"the run of the older cut does not serve the newer job").toBe("waiting");
 expect(worker.counts()).toEqual({proofs:2,promotions:2});
 worker.release(false);
 const refused=await second as{kind:string;message:string};
 expect(refused.kind).toBe("refuse");
 expect(refused.message).toContain("blocked: a.ts:1:1 broken");
});

test("any number of cuts seen during one promotion cost one follow-up, and the worker settles when it ends",async()=>{
 const worker=movingWorker();
 worker.tree(false);
 for(let round=0;round<6;round++){worker.write();await worker.tests.refreshProperties!(signalless());}
 expect(worker.counts()).toEqual({proofs:1,promotions:1});
 worker.tree(true);
 worker.release(true);await Bun.sleep(5);
 expect(worker.counts()).toEqual({proofs:2,promotions:1});
 expect(worker.published.at(-1)).toBe("sealed:true");
 expect(worker.tests.properties).not.toContainEqual(serving);
});

test("the real implementation port promotes exactly when its proof does not prove the tree, a failing proof included",async()=>{
 if(process.platform==="win32")return;
 const directory=temporary(),script=join(directory,"repo"),marker=join(directory,"spawns");
 writeFileSync(script,`#!/bin/sh\necho x >> "${marker}"\n`,{mode:0o755});
 const spawns=()=>existsSync(marker)?readFileSync(marker,"utf8").split("x").length-1:0;
 for(const[prove,expected] of [[async()=>({exact:true}) as const,0],[async()=>({exact:false,reason:"source",detail:"a.ts"}) as const,1],[async()=>{throw Error("unreadable");},2]] as const){
  const port=promoteImplementationV1(directory,script,{PATH:process.env.PATH??"/usr/bin:/bin"},300000,()=>42,prove,()=>{});
  expect(await port.promote("c1",signalless())).toEqual({ready:true,detail:""});
  expect(spawns()).toBe(expected);
 }
});

/** 🧫️ A worker over the real single flight whose replica, tree and job the test drives: the job is accepted to run, and `while` happens while it is being prepared, as a change that arrives during the wait for the requester's cut does. */
const preparingWorker=(during:(world:{tree(exact:boolean):void})=>void,repairs:boolean)=>{
 let exact=true,proofs=0,promotions=0,disposed=0;
 const world={tree:(state:boolean)=>{exact=state;}},moving={...replica({origin:"g1-m06"}),cut:async()=>({"g1-m01":{segment:1,bytes:1}})};
 const implementation=createImplementationFlightV1({now:()=>5000,
  prove:async()=>{proofs++;return exact?{exact}:{exact,reason:"source",detail:"a.ts"};},
  promote:async()=>{promotions++;if(repairs)exact=true;return{ready:true,detail:""};}});
 const tests=createCheckoutTestsV1({root:"/checkout",replica:moving,repo:"/bin/repo",environment:{PATH:"/bin"},...singleObservation,implementation,now:()=>5000,operations:{capabilities:["test"],async begin(){during(world);return{kind:"run",argv:["repo"],cwd:"/checkout",env:{},nonce:"3".repeat(32),origin:"g1-m06",dispose(){disposed++;},async finish(streams){return streams;}};}}});
 const job=new TextEncoder().encode(JSON.stringify({version:1,kind:"operation",nonce:"3".repeat(32),operation:{id:"test-file",arguments:{}}}));
 return{tests,counts:()=>({proofs,promotions,disposed}),begin:()=>tests.begin(job,new AbortController().signal)};
};

test("a tool change that arrives while a job is prepared is promoted before the job starts, although the cut never moved",async()=>{
 let change=false;
 const worker=preparingWorker(world=>{if(change)world.tree(false);},true);
 await worker.tests.refreshProperties!(signalless());
 expect(await worker.begin()).toMatchObject({kind:"run"});
 expect(worker.counts(),"an unchanged tree costs one proof a job").toEqual({proofs:2,promotions:0,disposed:0});
 change=true;
 expect(await worker.begin()).toMatchObject({kind:"run"});
 expect(worker.counts().promotions).toBe(1);
});

test("a job whose implementation never proves to be the live tree is refused after the bounded promotions, with the reason, and its preparation is given back",async()=>{
 const worker=preparingWorker(world=>world.tree(false),false);
 await worker.tests.refreshProperties!(signalless());
 const refused=await worker.begin() as{kind:string;message:string};
 expect(refused.kind).toBe("refuse");
 expect(refused.message).toContain("could not be proven");
 expect(refused.message).toContain("ließ sich");
 expect(refused.message).toContain("source: a.ts");
 expect(worker.counts()).toMatchObject({promotions:3,disposed:1});
});

test("the end of a run is published only for the current cut, and a slower earlier end never overwrites a later one",async()=>{
 let cut=1,end:(value:{cut:string;ready:boolean;detail:string})=>void=()=>{};
 const published:string[]=[],waits:(()=>void)[]=[],named=(bytes:number)=>JSON.stringify({"g1-m01":{segment:1,bytes}});
 let holding=false;
 const implementation={observe:()=>({state:"sealed"}) as const,checked:async()=>undefined,prove:async()=>({exact:true}) as const,promote:async()=>({ready:true,detail:""}),subscribe:(listener:typeof end)=>{end=listener;return()=>{};}};
 const tests=createCheckoutTestsV1({root:"/checkout",replica:{...replica({origin:"g1-m06"}),cut:async()=>({"g1-m01":{segment:1,bytes:cut}})},repo:"/bin/repo",environment:{PATH:"/bin"},...singleObservation,implementation,now:()=>5000,published:verdict=>published.push(verdict.reason),previous:async()=>{if(holding)await new Promise<void>(release=>waits.push(release));return undefined;}});
 await tests.serving!(signalless());
 cut=2;end({cut:named(1),ready:false,detail:"old"});await Bun.sleep(5);
 expect(published,"the end of an older cut says nothing about this one").toEqual(["sealed"]);
 holding=true;end({cut:named(2),ready:false,detail:"slow"});await Bun.sleep(5);
 holding=false;await tests.serving!(signalless());
 for(const release of waits)release();await Bun.sleep(5);
 expect(published,"the refresh made after the failure is the last word").toEqual(["sealed","sealed"]);
});

test("a promotion always ends: a descendant holding its pipes gets the grace and is ended, a command that ignores SIGTERM is ended with its tree at the limit",async()=>{
 if(process.platform==="win32")return;
 const directory=temporary(),script=join(directory,"repo"),pids=join(directory,"pids");
 const alive=(pid:number)=>{try{process.kill(pid,0);return true;}catch{return false;}},environment={PATH:process.env.PATH??"/usr/bin:/bin"};
 const port=(limit:number)=>promoteImplementationV1(directory,script,environment,limit,Date.now,async()=>({exact:false,reason:"source",detail:"a.ts"}),()=>{});
 writeFileSync(script,`#!/bin/sh\nsleep 60 &\necho $! > "${pids}"\nexit 0\n`,{mode:0o755});
 expect(await port(300000).promote("c1",signalless())).toEqual({ready:true,detail:""});
 await Bun.sleep(100);
 expect(alive(Number(readFileSync(pids,"utf8"))),"the descendant is gone").toBe(false);
 writeFileSync(script,`#!/bin/sh\ntrap '' TERM\nsleep 60 &\necho $! > "${pids}"\nwait\n`,{mode:0o755});
 const ended=await port(1500).promote("c1",signalless());
 expect(ended.ready).toBe(false);
 expect(ended.detail).toContain("did not end within 2 s");
 expect(ended.detail).toContain("endete nicht");
 await Bun.sleep(100);
 expect(alive(Number(readFileSync(pids,"utf8")))).toBe(false);
},20000);

test("what the proof answers is said in both languages, each outcome at most once per interval",async()=>{
 if(process.platform==="win32")return;
 const directory=temporary(),script=join(directory,"repo"),lines:string[]=[];
 writeFileSync(script,"#!/bin/sh\n",{mode:0o755});
 let at=0,proof:"exact"|"unavailable"="unavailable";
 const port=promoteImplementationV1(directory,script,{PATH:process.env.PATH??"/usr/bin:/bin"},300000,()=>at,async()=>proof==="exact"?{exact:true}:{exact:false,reason:"unavailable",detail:"not captured: x.ts"},line=>lines.push(line));
 await port.prove(signalless());await port.prove(signalless());
 expect(lines).toHaveLength(2);
 expect(lines[0]).toContain("sealed proof unavailable");
 expect(lines[0]).toContain("not captured: x.ts");
 expect(lines[1]).toContain("Versiegelungsbeweis unavailable");
 proof="exact";await port.prove(signalless());
 expect(lines.at(-2)).toContain("1 exact");
 at=CHECKOUT_SERVES_POLICY_V1.proofLineMilliseconds;proof="unavailable";await port.prove(signalless());
 expect(lines).toHaveLength(6);
});

test("the pinned state port offers a stored sealed group only to the requester that names its digest, and pins it once",async()=>{
 const kernels=["k1","k2"],stored=[{digest:"a".repeat(64),door:"d".repeat(64),kernels},{digest:"b".repeat(64),door:"e".repeat(64),kernels},{digest:"f".repeat(64),door:"d".repeat(64),kernels:["k1"]}],pins:string[]=[],released:string[]=[];
 const port=createCheckoutTestPinnedStateV1("/root",{stored:()=>stored,needed:()=>kernels,pin:digest=>digest==="b".repeat(64)?undefined:(pins.push(digest),{token:`t-${pins.length}`,door:stored.find(row=>row.digest===digest)!.door}),alive:()=>true,release:token=>{released.push(token);}});
 expect(await port.previous("cut",signalless())).toBeUndefined();
 expect(await port.previous("cut",signalless(),"c".repeat(64))).toBeUndefined();
 expect(await port.previous("cut",signalless(),"b".repeat(64))).toBeUndefined();
 const first=await port.previous("cut",signalless(),"a".repeat(64));
 expect(first).toEqual({state:"a".repeat(64),serves:true,environment:{SEMIO_SEALED_PARTITION_PIN:"t-1",SEMIO_SEALED_PARTITION_DIGEST:"a".repeat(64),SEMIO_SEALED_PARTITION_ROOT:"/root",SEMIO_SEALED_DOOR_DIGEST:"d".repeat(64),[pinScopePolicyV1.owner]:pinOwnerTokenV1()}});
 expect(await port.previous("other",signalless(),"a".repeat(64))).toEqual(first);
 expect(pins).toEqual(["a".repeat(64)]);
 expect(await port.previous("cut",signalless(),"f".repeat(64))).toBeUndefined();
 expect(port.held()).toEqual(["a".repeat(64)]);
 stored.splice(0,1);port.held();
 expect(released).toEqual(["t-1"]);
});

test("a worker that cannot promote runs the job of a requester whose implementation it holds, without promoting it first, and offers the digests it holds while it does not serve",async()=>{
 const held="a".repeat(64),worker=movingWorker({previous:async(_cut:string,_signal:AbortSignal,wanted?:string)=>wanted===held?{state:held,serves:true,environment:{SEMIO_SEALED_PARTITION_PIN:"t"}}:undefined,held:()=>[held]},{implementation:held});
 worker.tree(false);
 await worker.tests.refreshProperties!(signalless());
 expect(worker.tests.properties).toContainEqual({name:"semio-serving",value:"recovery"});
 expect(worker.tests.properties).toContainEqual({name:"semio-implementation",value:held});
 expect(await worker.begin()).toMatchObject({kind:"fail",message:"ran"});
 const other=movingWorker({previous:async()=>undefined,held:()=>[held]},{implementation:"b".repeat(64)});
 other.tree(false);
 expect(await pending(other.begin())).toBe("waiting");
});
