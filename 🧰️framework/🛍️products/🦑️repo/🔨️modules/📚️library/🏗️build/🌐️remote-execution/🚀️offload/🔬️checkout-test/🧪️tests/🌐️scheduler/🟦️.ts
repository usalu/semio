import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import logCustody from "./🔣️log-custody.json" with {type:"json"};
import {createHash} from "node:crypto";
import {existsSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {eventuallyV1,startClusterV1} from "../../../../🧪️tests/🧰️cluster/🟦️.ts";
import {remoteExecutionHostPropertiesV1} from "../../../../🟦️.ts";
import {buildRemoteExecutionLoadReportV1,readRemoteExecutionCountersV1,remoteExecutionPlatformIdentityV1,runRemoteExecutionReporterV1} from "../../../../🌡️load/🟦️.ts";
import type {OffloadSessionV1} from "../../../🟦️.ts";
import {offloadCheckoutTestV1} from "../../🔌️client/🟦️.ts";
import {CHECKOUT_TEST_POLICY_V1,type CheckoutTestCutV1} from "../../📐️policy/🟦️.ts";
import type {CheckoutTestReplicaV1} from "../../🧭️replica/🟦️.ts";
import {createCheckoutTestsV1} from "../../👷️worker/🟦️.ts";

const sha=(text:string):string=>createHash("sha256").update(text).digest("hex"),cut=(bytes:number):CheckoutTestCutV1=>({"g1-m01":{segment:2,bytes}});
const scratch:string[]=[],temporary=():string=>{const path=mkdtempSync(join(tmpdir(),"semio-checkout-scheduler-"));scratch.push(path);return path;};
const replica=(origin:string,overrides:Partial<CheckoutTestReplicaV1>={}):CheckoutTestReplicaV1=>({origin,cut:async()=>cut(500),ready:async()=>({ready:true,detail:"ready"}),digest:()=>sha("file"),...overrides});
const RESULT=(file:string)=>JSON.stringify({version:1,status:"passed",seconds:0.1,bail:false,counts:{passed:1,failed:0,skipped:0,notRun:0},files:[{file,mode:"plain",table:null,suite:"plain",status:"passed",seconds:0.1,pass:1,fail:0}]});
const passing=(_:string,file:string)=>[process.execPath,"-e",`process.stderr.write('ran '+${JSON.stringify(file)}+'\\n');process.stdout.write('bun test v1.4.2\\n');require('fs').writeFileSync(process.env.SEMIO_TEST_FILE_RESULT,${JSON.stringify(RESULT(file))});`] as readonly string[];
const capability=(origin:string,overrides:Partial<CheckoutTestReplicaV1>,argv:(repo:string,file:string)=>readonly string[]=passing)=>createCheckoutTestsV1({root:temporary(),replica:replica(origin,overrides),repo:process.execPath,environment:{...process.env},argv,waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{}});
const properties=[...remoteExecutionHostPropertiesV1(),{name:CHECKOUT_TEST_POLICY_V1.property.format,value:CHECKOUT_TEST_POLICY_V1.property.formatValue}];

test("the real scheduler places a test file only on a worker that offers checkout tests, moves it on from a worker that is not Ready, runs it on the one that is, and stops its process when the request is cancelled",async()=>{
 const cluster=await startClusterV1({workers:0}),session:OffloadSessionV1={endpoint:cluster.server.grpcUrl,content:cluster.content,instance:"main",token:undefined,executionToken:undefined,workspace:undefined};
 let peers:readonly string[]|undefined;
 const stopReports=new AbortController(),reporters:Promise<unknown>[]=[];
 const reportNeed=(origin:string)=>{
  const host={version:1,atMs:Date.now()+86_400_000,platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:9000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0.5,openFiles:1000,openFilesMaximum:200000,attachedImages:null};
  const report=async()=>buildRemoteExecutionLoadReportV1({origin,identity:remoteExecutionPlatformIdentityV1("darwin","arm64","29a34002290ca2fc","aarch64-apple-darwin"),view:{host,grants:[],waiters:[]} as never,worker:{state:"idle",concurrency:2,running:0,sandbox:"darwin-sandbox",confinement:"full",network:"denied"},counters:readRemoteExecutionCountersV1(temporary()),nowMs:Date.now(),need:{admits:true,availableMegabytes:9000,floorMegabytes:2048,swapOutMegabytesPerSecond:0,warden:null,background:[]}});
  reporters.push(runRemoteExecutionReporterV1({scheduler:cluster.server.workerUrl,token:undefined,fetch,intervalSeconds:1,signal:stopReports.signal,report}));
 };
 const ask=(file:string,signal?:AbortSignal,onOutput?:(text:string)=>void)=>offloadCheckoutTestV1({root:temporary(),memoRoot:temporary(),environment:{},file,budgetSeconds:30,language:"en",retryMilliseconds:0,...signal?{signal}:{},...onOutput?{onOutput}:{},ports:{replica:replica("g1-server",peers===undefined?{}:{peers:async()=>peers!}),openSession:async()=>session}});
 try{
  expect(await ask("a/ok.ts"),"no machine at all").toMatchObject({kind:"local",reason:"no-idle-machine"});
  cluster.startWorker({name:"plain",origin:"g1-m04",properties:remoteExecutionHostPropertiesV1()});
  await eventuallyV1(()=>cluster.events.filter(line=>line.startsWith("worker-joined")).length===1);
  expect(await ask("a/ok.ts"),"a worker that offers no checkout tests").toMatchObject({kind:"local",reason:"no-idle-machine"});
  const pidFile=join(temporary(),"pid");
  const stdout=sha(JSON.stringify({version:1,origin:"g1-m06",cut:cut(500),result:JSON.parse(RESULT("a/ok.ts"))}));
  const stderr=sha("ran a/ok.ts\n");
  let refusal:{hash:string;status:number}|undefined,refusedUploads=0;
  const cacheFetch=(async(input,init)=>{
   if(refusal!==undefined&&String(input).endsWith("/cas/"+refusal.hash)){
    if(init?.method==="HEAD")return new Response(null,{status:404});
    if(init?.method==="PUT"){
     refusedUploads++;
     return new Response("test upload refusal",{status:refusal.status});
    }
   }
   return fetch(input,init);
  }) as typeof fetch;
  cluster.startWorker({name:"behind",origin:"g1-m05",properties:[...properties,{name:"semio-pin",value:"g1-m05"}],checkoutTests:capability("g1-m05",{cut:async()=>cut(1)})});
  cluster.startWorker({name:"ready",origin:"g1-m06",cacheFetch,inlineOutputBytes:0,properties:[...properties,{name:"semio-pin",value:"g1-m06"}],checkoutTests:capability("g1-m06",{},(_,file)=>[process.execPath,"-e",`const fs=require('fs');if(${JSON.stringify(file)}.includes('slow')){fs.writeFileSync(${JSON.stringify(pidFile)},String(process.pid));setInterval(()=>{},1000);}else{process.stderr.write('ran '+${JSON.stringify(file)}+'\\n');process.stdout.write('bun test v1.4.2\\n');require('fs').writeFileSync(process.env.SEMIO_TEST_FILE_RESULT,${JSON.stringify(RESULT("a/ok.ts"))});}`])});
  await eventuallyV1(()=>cluster.events.filter(line=>line.startsWith("worker-joined")).length===3);
  reportNeed("g1-m05");reportNeed("g1-m06");
  await eventuallyV1(async()=>{const table=await (await fetch(cluster.server.workerUrl+"/v1/fleet/load")).json() as {machines?:{origin:string}[]};return ["g1-m05","g1-m06"].every(origin=>table.machines?.some(row=>row.origin===origin)===true);},30000,"both machines report their need");
  peers=["g1-m05"];
  const spread=await ask("a/ok.ts");
  expect(spread.kind,"the only machine that is offered is behind, the unpinned action is not tied to it: the scheduler moves on to the one that is ready: "+JSON.stringify(spread)).toBe("done");
  if(spread.kind==="done")expect(spread.origin).toBe("g1-m06");
  peers=["g1-m05","g1-m06"];
  const done=await ask("a/ok.ts");
  expect(done.kind,JSON.stringify(done)+cluster.events.join("\n")).toBe("done");
  if(done.kind==="done"){expect(done.origin).toBe("g1-m06");expect(done.exitCode).toBe(0);expect(done.stderr).toContain("ran a/ok.ts");expect(done.result).toMatchObject({status:"passed"});}
  const live:string[]=[],streamed=await ask("a/ok.ts",undefined,text=>{live.push(text);});
  expect(streamed.kind).toBe("done");
  if(streamed.kind==="done"){expect(streamed.streamed,"the pieces of the output went through the real cache server").toBe(true);expect(live.join("")).toContain("ran a/ok.ts");expect(streamed.stderr).toBe("");}
  expect(cluster.events.some(line=>line.startsWith("refused")&&line.includes("replica-behind")),"the worker that is behind refused the file and the scheduler moved it on: "+cluster.events.join(" | ")).toBe(true);
  using reference=new Database(":memory:");
  const verdict=reference.query("select case when ? = 'stderr' and ? in (413, 507) then 'done' else 'local' end as kind");
  for(const row of logCustody.cases){
   refusal={hash:row.stream==="stderr"?stderr:stdout,status:row.status};
   refusedUploads=0;
   const chunks:string[]=[];
   const reply=await ask("a/ok.ts",undefined,row.streamLive?text=>chunks.push(text):undefined);
   expect<string>(reply.kind,JSON.stringify(row)+JSON.stringify(reply)).toBe(row.verdict);
   expect<string>(reply.kind).toBe((verdict.get(row.stream,row.status) as {kind:string}).kind);
   expect(refusedUploads).toBe(1);
   if(reply.kind==="done"){
    expect(reply.result).toMatchObject({status:"passed",files:[{pass:1,fail:0}]});
    expect(reply.stderr).toContain(`HTTP ${row.status}`);
    expect(reply.streamed).toBe(row.streamLive);
    if(row.streamLive)expect(chunks.join("")).toContain("ran a/ok.ts");
   }
  }
  refusal=undefined;
  const mislabeled=await cluster.action({arguments:[process.execPath,"-e","process.exit(0)"],platform:[...properties,{name:"semio-pin",value:"g1-m06"}]});
  const denied=await cluster.execute(mislabeled);
  expect(denied.response.status).toMatchObject({code:9,message:expect.stringContaining("request not allowed: program")});
  const controller=new AbortController(),pending=ask("a/slow.ts",controller.signal);
  await eventuallyV1(()=>existsSync(pidFile),30000,"the test process did not start on the worker");
  const pid=Number(readFileSync(pidFile,"utf8"));
  controller.abort();
  expect(await pending).toEqual({kind:"local",reason:"cancelled",detail:"",submitted:true});
  await eventuallyV1(()=>{try{process.kill(pid,0);return false;}catch{return true;}},30000,"the test process of the worker is still running after the cancel");
 }finally{
  stopReports.abort();await Promise.all(reporters.map(row=>row.catch(()=>undefined)));
  await cluster.stop();
  for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});
 }
},120000);
