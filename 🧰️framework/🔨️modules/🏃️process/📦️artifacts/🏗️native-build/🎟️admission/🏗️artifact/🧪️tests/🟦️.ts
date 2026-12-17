import {declareBuildTestEnvelopeV1,withBuildTestInvocationV1} from "../../../../../🧪️testing/📥️invocation/🟦️.ts";
import {createIssuedResourceControlV1} from "../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {fileURLToPath} from "node:url";
import {spawn} from "node:child_process";
import {createConnection} from "node:net";
import {createInterface} from "node:readline";
import {existsSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import historyFixture from "./🔣️history.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./📋️schema.json" with {type:"json"};
import requests from "../../🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import {startAdmissionBrokerV1,readUnitHistoryV1,unitHistoryPathV1,type AdmitRequestV1} from "../../🟦️.ts";
import rows from "./🔣️.json" with {type:"json"};
import finalHeadroom from "./physical-headroom.json" with {type:"json"};
import {artifactCompilerEnvironmentV1,withArtifactCompilerAdmissionV1} from "../🟦️.ts";
import {hermeticRustV1} from "../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {builtSchedulerV1} from "../../🧪️tests/🏗️scheduler-binary/🟦️.ts";
import {stretchedBudgetMillisecondsV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";

const builtScheduler=await builtSchedulerV1("cargo"),rust=hermeticRustV1(),schedulerBinary=():string=>{expect(builtScheduler,"the scheduler is built on this platform").toBeDefined();return builtScheduler!;};

declareBuildTestEnvelopeV1({owner:"artifact-admission",maximumElapsedMilliseconds:30000,capabilities:{}});

test("artifact broker journals only completed real compiler measurements",async()=>withBuildTestInvocationV1(async original=>{
 const root=mkdtempSync(join(tmpdir(),"artifact-history-")),cache=join(root,"units"),control=createIssuedResourceControlV1(original,"artifact:history",10000,AbortSignal.timeout(10000));
 const request={...requests.requests.valid[0],pass:"artifact",pid:process.pid,target:"host",crate:"witness",package:"witness",crateTypes:["lib"],outDir:root,extraFilename:"-1",source:join(root,"source.rs"),manifestDir:root,primary:false,emitsLink:false,externs:[]};
 writeFileSync(join(root,"libwitness-1.rlib"),"1234567");
 const send=async(endpoint:string,messages:object[])=>await new Promise<void>((resolve,reject)=>{const socket=createConnection(endpoint);let sent=false;socket.once("error",reject);socket.once("connect",()=>socket.write(JSON.stringify(messages[0])+"\n"));socket.on("data",()=>{if(!sent){sent=true;for(const message of messages.slice(1))socket.write(JSON.stringify(message)+"\n");if(messages.length===1)socket.destroy();}});socket.once("close",()=>resolve());});
 try{
  await withArtifactCompilerAdmissionV1({scheduler:"scheduler",environment:{SEMIO_UNIT_CACHE_ROOT:cache},parallelism:1,profile:"release",target:"host",leaseDirectory:root,control},async environment=>{
   const endpoint=environment.SEMIO_BUILD_BROKER!;
   await send(endpoint,[request,historyFixture.sample,historyFixture.done]);
   await send(endpoint,[{...request,crate:"cached",package:"cached",op:"cached",cacheKey:"a".repeat(64),provenance:{peakRssBytes:9999999,userMs:0,sysMs:0,wallMs:1,rmetaOffsetMs:null}}]);
   await send(endpoint,[{...request,crate:"failed",package:"failed"},{...historyFixture.done,exit:1}]);
   await send(endpoint,[{...request,crate:"ceiling",package:"ceiling"},{...historyFixture.done,...historyFixture.ceiling}]);
   await send(endpoint,[{...request,crate:"unfinished",package:"unfinished"}]);
  });
  const history=await readUnitHistoryV1(unitHistoryPathV1(join(root,"components"))),record=[...history.values()].flat();
  using oracle=new Database(":memory:");const expected=oracle.query("select max(?1,?2) as peak").get(historyFixture.done.peakRssBytes,historyFixture.sample.chargedBytes) as {peak:number};
  expect(record).toHaveLength(2);expect(record.find(row=>row.key.startsWith("witness@"))).toMatchObject({key:"witness@witness|host|release+lto-false|lib",peakRssBytes:historyFixture.done.peakRssBytes,peakChargedBytes:expected.peak,pressured:false,outputBytes:historyFixture.outputBytes,wallMs:900,cpuMs:45,atMs:1900});expect(record.find(row=>row.key.startsWith("ceiling@"))?.peakRssBytes).toBe(historyFixture.ceiling.peakRssBytes);
 }finally{rmSync(root,{recursive:true,force:true});}
}));

test("artifact compiler chain uses the broker and preserves cache lane",()=>{
 expect(validateJsonSchemaSubset(schema,rows)).toEqual([]);
 expect(new Ajv().validate(schema,rows)).toBe(true);
 for(const row of rows){const actual=artifactCompilerEnvironmentV1(row.environment,"scheduler","broker","artifact");for(const [key,value] of Object.entries(row.expected))expect(actual[key]).toBe(value);}
});

test("artifact broker remains live for the child and closes after failure",async()=>withBuildTestInvocationV1(async original=>{
 let endpoint="";
 await expect(withArtifactCompilerAdmissionV1({scheduler:"scheduler",environment:{},parallelism:1,profile:"release",target:"host",leaseDirectory:tmpdir(),control:createIssuedResourceControlV1(original,"artifact:test",10000,AbortSignal.timeout(10000))},async environment=>{
  endpoint=environment.SEMIO_BUILD_BROKER!;
  await new Promise<void>((resolve,reject)=>{const socket=createConnection(endpoint);socket.once("connect",()=>{socket.destroy();resolve();});socket.once("error",reject);});
  throw Error("child failure");
 })).rejects.toThrow("child failure");
 if(process.platform!=="win32")expect(existsSync(endpoint)).toBe(false);
}));

test("artifact admission preserves owner cancellation",async()=>withBuildTestInvocationV1(async original=>{
 const owner=new AbortController(),control=createIssuedResourceControlV1(original,"artifact:cancel",10000,owner.signal);
 await expect(withArtifactCompilerAdmissionV1({scheduler:"scheduler",environment:{},parallelism:1,profile:"release",target:"host",leaseDirectory:tmpdir(),control},async()=>{owner.abort(Error("owner cancelled"));})).rejects.toThrow("owner cancelled");
}));

for(const row of finalHeadroom)test("strict native final "+row.name,async()=>{
 const miB=1024**2,toBytes=(value:number|null)=>value===null?undefined:value*miB;
 const warden=row.warden==="guard"||row.warden==="danger"?row.warden:"calm";
 const broker=await startAdmissionBrokerV1({
  physicalBytes:8192*miB,totalBytes:8192*miB,history:new Map(),strictFinals:true,
  parentMemoryAllowanceBytes:toBytes(row.parentMiB),available:()=>toBytes(row.availableMiB),
  warden:()=>warden,wardenTrigger:()=>row.trigger,wardenShedding:()=>false,cancels:()=>[],
 });
 broker.registerPass({id:"artifact",profile:"release",target:"host"});
 broker.observe({nonRustcBytes:0,swapOutBytesPerSecond:null});
 const request={...requests.requests.valid[0],pass:"artifact",target:"host",crateTypes:["bin"],primary:true,emitsLink:true} as AdmitRequestV1;
 const socket=createConnection(broker.endpoint),lines=createInterface({input:socket});
 try{
  const verdict=await new Promise<Record<string,unknown>>((resolve,reject)=>{
   socket.setTimeout(3000,()=>socket.destroy(Error("compiler verdict timed out")));
   socket.once("error",reject);
   socket.once("connect",()=>socket.write(JSON.stringify(request)+"\n"));
   lines.once("line",line=>{try{resolve(JSON.parse(line));}catch(error){reject(error);}});
   lines.once("close",()=>reject(Error("compiler verdict missing")));
  });
  const admitted=row.expected==="admit",refused=row.expected==="refuse";
  if(refused)expect(verdict).toMatchObject({op:"refused",reason:"parent-memory",predictedBytes:4096*miB,allowanceBytes:toBytes(row.parentMiB)});
  else expect(verdict).toMatchObject({op:"verdict",admitted});
  expect(broker.stats()).toMatchObject({running:Number(admitted),waiting:Number(!admitted&&!refused)});
 }finally{lines.close();socket.destroy();await broker.close();}
});

test("a native final with physical room is admitted by the same scheduler broker",async()=>{
 const broker=await startAdmissionBrokerV1({physicalBytes:15*1024**3,totalBytes:16*1024**3,history:new Map(),strictFinals:true,available:()=>16*1024**3,warden:()=>"calm",cancels:()=>[]});broker.registerPass({id:"artifact",profile:"release",target:"host"});
 const request={...requests.requests.valid[0],pass:"artifact",target:"host",crateTypes:["bin"],primary:true,emitsLink:true} as AdmitRequestV1,socket=createConnection(broker.endpoint);
 try{const verdict=await new Promise<Record<string,unknown>>((resolve,reject)=>{let text="";socket.once("error",reject);socket.once("connect",()=>socket.write(JSON.stringify(request)+"\n"));socket.on("data",chunk=>{text+=chunk;const end=text.indexOf("\n");if(end>=0)resolve(JSON.parse(text.slice(0,end)));});});expect(verdict).toMatchObject({op:"verdict",admitted:true});expect(broker.stats().running).toBe(1);}
 finally{socket.destroy();await broker.close();}
});

test.skipIf(process.platform==="win32")("sealed native scheduler requests broker admission before the compiler",async()=>{
 const key="@artifact_witness|host|release|bin",history=new Map([[key,[{v:1 as const,key,peakRssBytes:64*1024**2,outputBytes:0,wallMs:1,cpuMs:1,remainingMs:0,atMs:1}]]]);
 const broker=await startAdmissionBrokerV1({physicalBytes:63*1024**3,totalBytes:64*1024**3,history,strictFinals:true,available:()=>64*1024**3,warden:()=>"calm",cancels:()=>[],log:line=>process.stderr.write(line+"\n")});broker.registerPass({id:"artifact",profile:"release",target:"host"});
 const output=mkdtempSync(join(tmpdir(),"semio-admission-"));
 try{const env=artifactCompilerEnvironmentV1({...rust.environment,CARGO_PRIMARY_PACKAGE:"1",CARGO_PKG_NAME:"",CARGO_PKG_VERSION:""},schedulerBinary(),broker.endpoint,"artifact"),child=spawn(env.RUSTC_WRAPPER!,[rust.rustc,"--crate-name","artifact_witness","--crate-type","bin","--emit","link","--out-dir",output,fileURLToPath(new URL("./🦀️.rs",import.meta.url))],{env,stdio:["ignore","ignore","inherit"]});const status=await new Promise<number|null>((resolve,reject)=>{const timeout=setTimeout(()=>{child.kill();reject(Error("scheduler witness timed out"));},stretchedBudgetMillisecondsV1(3000));child.once("error",error=>{clearTimeout(timeout);reject(error);});child.once("close",code=>{clearTimeout(timeout);resolve(code);});});expect(status).toBe(0);expect(existsSync(join(output,process.platform==="win32"?"artifact_witness.exe":"artifact_witness"))).toBe(true);expect(broker.units().some(unit=>unit.key.includes("artifact_witness"))).toBe(true);}
 finally{await broker.close();rmSync(output,{recursive:true,force:true});}
},stretchedBudgetMillisecondsV1(15000));

test.skipIf(process.platform==="win32")("sealed native scheduler refuses a final beyond a parent grant that cannot grow with the final status (EX_CONFIG) before starting the compiler",async()=>{
 const broker=await startAdmissionBrokerV1({physicalBytes:15*1024**3,totalBytes:16*1024**3,history:new Map(),strictFinals:true,parentMemoryAllowanceBytes:0,bounds:{predictMilliseconds:100},available:()=>0,warden:()=>"calm",cancels:()=>[]});broker.registerPass({id:"artifact",profile:"release",target:"host"});
 const output=mkdtempSync(join(tmpdir(),"semio-admission-"));
 try{const env=artifactCompilerEnvironmentV1({...rust.environment,CARGO_PRIMARY_PACKAGE:"1"},schedulerBinary(),broker.endpoint,"artifact"),child=spawn(env.RUSTC_WRAPPER!,[rust.rustc,"--crate-name","artifact_refusal","--crate-type","bin","--emit","link","--out-dir",output,fileURLToPath(new URL("./🦀️.rs",import.meta.url))],{env,stdio:"ignore"});const status=await new Promise<number|null>((resolve,reject)=>{const timeout=setTimeout(()=>{child.kill();reject(Error("scheduler refusal timed out"));},stretchedBudgetMillisecondsV1(3000));child.once("error",error=>{clearTimeout(timeout);reject(error);});child.once("close",code=>{clearTimeout(timeout);resolve(code);});});expect(status).toBe(78);expect(existsSync(join(output,process.platform==="win32"?"artifact_refusal.exe":"artifact_refusal"))).toBe(false);expect(broker.units()).toEqual([]);}
 finally{await broker.close();rmSync(output,{recursive:true,force:true});}
},stretchedBudgetMillisecondsV1(5000));

