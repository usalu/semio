import {afterEach,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {decodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import type {RemoteExecutionDigestV1} from "../../../🟦️.ts";
import {executeRemoteExecutionActionV1} from "../../../👷️worker/🟦️.ts";
import {selectRemoteExecutionSandboxV1} from "../../../🔒️sandbox/🟦️.ts";
import type {OffloadSessionV1} from "../../🟦️.ts";
import type {executeOffloadV1} from "../../🔌️client/🟦️.ts";
import {createCheckoutTestsV1} from "../../🔬️checkout-test/👷️worker/🟦️.ts";
import type {CheckoutTestReplicaV1} from "../../🔬️checkout-test/🧭️replica/🟦️.ts";
import {adoptRemoteGenerationV1,remoteHeadOfAdoptionV1} from "../🧲️adopt/🟦️.ts";
import {runRemoteOperationV1,selectRemoteWorkersV1} from "../🔌️client/🟦️.ts";
import {cleanRemoteRootsV1} from "../🧼️clean/🟦️.ts";
import {remoteRunArgumentsV1} from "../⌨️command/🟦️.ts";
import {createRemoteProgressV1,REMOTE_OPERATION_POLICY_V1,remoteBudgetV1,remoteFaultOfLineV1,remoteFaultLineV1,remoteFaultV1,remoteOperationProblemV1,remoteOperationTableV1,remoteProgressLineV1,resolveRemoteOperationV1,type RemoteOperationRowV1,type RemoteSpecV1} from "../📐️policy/🟦️.ts";
import {openRemoteRunningV1,readRemoteRunningV1,remoteRunningLineV1} from "../📋️registry/🟦️.ts";
import {createRemoteOperationsV1} from "../👷️worker/🟦️.ts";
import catalogue from "../../../../⚙️operations/🔣️catalog.json" with {type:"json"};
import operationsSchema from "../../../../⚙️operations/🧬️schema/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};

const scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=():string=>{const path=mkdtempSync(join(tmpdir(),"semio-remote-operation-"));scratch.push(path);return path;};
const ajv=new Ajv({strict:false,allowUnionTypes:true}),validator=(name:string)=>ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:`#/definitions/${name}`});
const table=remoteOperationTableV1();
const cut={"g1-m01":{segment:2,bytes:50}};
const replica=(own:Partial<CheckoutTestReplicaV1>&{origin:string}):CheckoutTestReplicaV1=>({cut:async()=>cut,ready:async()=>({ready:true,detail:"ready"}),digest:()=>"d",...own});
const signal=new AbortController().signal;
const request=(extra:object={})=>({version:1 as const,kind:"operation" as const,nonce:"1".repeat(32),operation:{id:"tools setup",arguments:{targets:["all"]}},target:{kind:"worker" as const,name:"g1-m04"},cut,language:"en" as const,budget:{seconds:600,memoryMegabytes:512},...extra});
const workerOf=(own:Partial<Parameters<typeof createRemoteOperationsV1>[0]>={})=>createRemoteOperationsV1({root:"/checkout",replica:replica({origin:"g1-m04"}),repo:"/bin/repo",environment:{PATH:"/bin",DROP:undefined},capabilities:["tools","graph"],available:async()=>20000,waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{},now:(()=>{let at=0;return()=>at+=1;})(),directory:temporary(),...own});

test("the catalogue marks exactly the allowed operations remote, each with a record the schema accepts, and refuses every other one",()=>{
 expect([...table.keys()].sort()).toEqual(["cache gc","doctor","fleet clean","graph","leases status","test-file","tools setup","tools verify","typecheck"]);
 const valid=ajv.compile(operationsSchema as never);
 expect(valid(catalogue),JSON.stringify(valid.errors?.[0])).toBe(true);
 const broken=JSON.parse(JSON.stringify(catalogue)) as {operations:{name:string;remote?:{mode:string}}[]};
 broken.operations.find(row=>row.name==="graph")!.remote!.mode="denied";
 expect(valid(broken)).toBe(false);
 for(const row of table.values()){expect(row.spec.mode).toBe("allowed");expect(REMOTE_OPERATION_POLICY_V1.capabilities).toContain(row.spec.capability);}
 for(const refused of ["run","run-many","exec","land","service host","session","remote-execution","scheduler run","capacity run","cache clear","dependencies","cargo","tools exec","fleet status"])expect(table.has(refused),refused).toBe(false);
 expect(table.get("graph")!.spec.adopts).toBe("graph-generation");
});

test("the wire records satisfy their closed schemas under Ajv, the in-repo validator and an independent Python oracle (jsonschema when installed), and every invalid record is rejected by all three",()=>{
 for(const [name,values] of Object.entries(vectors.valid))for(const value of values){expect(validator(name)(value),name).toBe(true);expect(remoteOperationProblemV1(name as never,value),name).toBeUndefined();}
 for(const row of vectors.invalid){expect(validator(row.definition)(row.value),row.name+" ajv").toBe(false);expect(remoteOperationProblemV1(row.definition as never,row.value),row.name+" in-repo").toBeDefined();}
 expect(remoteOperationProblemV1("Policy",REMOTE_OPERATION_POLICY_V1)).toBeUndefined();
 const result=spawnSync(testPythonV1()??"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify({schema,catalogue,valid:vectors.valid,invalid:vectors.invalid,resolve:vectors.resolve}),encoding:"utf8",maxBuffer:1<<26});
 expect(result.status,result.stderr).toBe(0);
 const oracle=JSON.parse(result.stdout) as {valid:[string,boolean][];invalid:boolean[];resolve:{ok:boolean;argv?:string[];code?:string}[];validator:string};
 expect(oracle.valid.every(row=>row[1])).toBe(true);
 expect(oracle.invalid.every(row=>!row)).toBe(true);
 vectors.resolve.forEach((row,index)=>{
  const mine=resolveRemoteOperationV1(table,row.id,row.arguments as never),expected=oracle.resolve[index]!;
  expect(mine.ok,row.name).toBe(row.ok);expect(expected.ok,row.name+" python").toBe(row.ok);
  if(mine.ok){expect([...mine.argv],row.name).toEqual(row.argv!);expect(expected.argv,row.name+" python").toEqual(row.argv!);}
  else{expect(mine.fault.code,row.name).toBe(row.code!);expect(expected.code,row.name+" python").toBe(row.code!);}
 });
});

test("a worker refuses an operation the catalogue does not allow, an undeclared or mistyped argument and a shell string, with typed bilingual faults, and never builds a command line from the request",async()=>{
 for(const [id,args,code] of [["run",{},"refused-operation"],["tools exec",{},"refused-operation"],["tools setup",{shell:"x"},"refused-argument"],["tools setup",{targets:["a;b"]},"refused-argument"],["graph",{policy:"x"},"refused-argument"]] as const){
  const begun=await workerOf().begin(request({operation:{id,arguments:args}}) as never,signal);
  expect(begun.kind,id).toBe("fail");
  const fault=remoteFaultOfLineV1((begun as {message:string}).message)!;
  expect(fault.code).toBe(code);expect(fault.en).not.toBe(fault.de);
 }
 const bad=await workerOf().begin({...request(),extra:1} as never,signal);
 expect(bad.kind).toBe("fail");
});

test("a worker answers capability, headroom, readiness, revision and base problems by refusing so the next machine is tried, and runs the catalogue command line when it can",async()=>{
 const ok=await workerOf().begin(request() as never,signal);
 expect(ok.kind).toBe("run");
 if(ok.kind==="run"){expect(ok.argv).toEqual(["/bin/repo","tools","setup","all"]);expect(ok.cwd).toBe("/checkout");expect(ok.env).toMatchObject({PATH:"/bin",SEMIO_TEST_FILE_OFFLOAD:"never",SEMIO_LANGUAGE:"en"});expect("DROP" in ok.env).toBe(false);}
 const fault=async(begun:ReturnType<ReturnType<typeof workerOf>["begin"]>)=>{const row=await begun;expect(row.kind).toBe("refuse");return remoteFaultOfLineV1((row as {message:string}).message)!;};
 expect((await fault(workerOf({capabilities:["tools"]}).begin(request({operation:{id:"graph",arguments:{}},target:{kind:"any",capability:"graph",headroomMegabytes:1}}) as never,signal))).code).toBe("no-capability");
 const low=await fault(workerOf({available:async()=>1500}).begin(request() as never,signal));
 expect(low.code).toBe("no-headroom");expect(low.en).toContain("1500");expect(low.de).toContain("1500");
 expect((await fault(workerOf({replica:replica({origin:"g1-m04",ready:async()=>({ready:false,detail:"working"})})}).begin(request() as never,signal))).code).toBe("not-ready");
 expect((await fault(workerOf({replica:replica({origin:"g1-m04",cut:async()=>({"g1-m01":{segment:1,bytes:1}})})}).begin(request() as never,signal))).code).toBe("behind");
 expect((await fault(workerOf().begin(request({target:{kind:"worker",name:"g1-m05"}}) as never,signal))).code).toBe("not-ready");
 const based=await fault(workerOf({replica:replica({origin:"g1-m04",digest:()=>"other"}),overlay:async()=>({directory:"/o",dispose(){}})}).begin(request({overlay:[{path:"a.ts",op:"write",base:"a".repeat(64),after:"b".repeat(64)}]}) as never,signal,async()=>new Uint8Array()));
 expect(based.code).toBe("base");
 const withOverlay=await workerOf({overlay:async()=>({directory:"/overlay",dispose(){}}),replica:replica({origin:"g1-m04",digest:()=>"a".repeat(64)})}).begin(request({overlay:[{path:"a.ts",op:"write",base:"a".repeat(64),after:"b".repeat(64)}]}) as never,signal,async()=>new Uint8Array([1]));
 expect(withOverlay.kind==="run"?withOverlay.cwd:"").toBe("/overlay");
 expect(createCheckoutTestsV1({root:"/c",replica:replica({origin:"g1-m04"}),repo:"/r",environment:{},operations:workerOf()}).properties).toContainEqual({name:"semio-operation",value:"graph"});
});

test("targets are chosen by name, or by capability and headroom, most headroom first, never a claimed worker",()=>{
 const ready=[{origin:"m1",capabilities:["tools"],headroomMegabytes:20000},{origin:"m2",capabilities:["graph","tools"],headroomMegabytes:14000},{origin:"m3",capabilities:["graph"],headroomMegabytes:9000},{origin:"m4",capabilities:["graph"],headroomMegabytes:30000},{origin:"m5"}];
 expect(selectRemoteWorkersV1({kind:"any",capability:"graph",headroomMegabytes:12000},ready)).toEqual(["m4","m2","m5"]);
 expect(selectRemoteWorkersV1({kind:"any",capability:"graph",headroomMegabytes:12000},ready,new Set(["m4"]))).toEqual(["m2","m5"]);
 expect(selectRemoteWorkersV1({kind:"any",capability:"tools",headroomMegabytes:0},ready)).toEqual(["m1","m2","m5"]);
 expect(selectRemoteWorkersV1({kind:"worker",name:"m3"},ready)).toEqual(["m3"]);
 expect(selectRemoteWorkersV1({kind:"worker",name:"zz"},ready)).toEqual([]);
 expect(selectRemoteWorkersV1({kind:"worker",name:"m3"},ready,new Set(["m3"]))).toEqual([]);
});

test("every fault has an English and a German text with the same placeholders, travels as one line and is read back, and the budget is clamped",()=>{
 const keys=Object.keys(schema.messages.en);
 expect(Object.keys(schema.messages.de).sort()).toEqual([...keys].sort());
 for(const key of keys){const holes=(text:string)=>[...text.matchAll(/\{(\w+)\}/gu)].map(match=>match[1]).sort();expect(holes((schema.messages.de as Record<string,string>)[key]!),key).toEqual(holes((schema.messages.en as Record<string,string>)[key]!));}
 for(const code of REMOTE_OPERATION_POLICY_V1.faults){expect(keys,code).toContain(`fault.${code}`);const fault=remoteFaultV1(code,{operation:"graph",detail:"d",capability:"c",available:1,needed:2,code:3,tail:"t",seconds:4,maximum:5});expect(remoteFaultOfLineV1(remoteFaultLineV1(fault))).toEqual(fault);expect(remoteOperationProblemV1("Fault",fault)).toBeUndefined();}
 expect(remoteFaultOfLineV1("something else")).toBeUndefined();
 const row=table.get("tools verify")!;
 expect(remoteBudgetV1(row,{seconds:999999,memoryMegabytes:1})).toEqual({seconds:row.spec.seconds,memoryMegabytes:row.spec.memoryMegabytes});
 expect(remoteBudgetV1(row,{seconds:60,memoryMegabytes:9999999}).memoryMegabytes).toBe(REMOTE_OPERATION_POLICY_V1.budget.maximumMemoryMegabytes);
});

test("progress takes the last count, derives rate and eta from the injected clock, and is printed in both languages; the command line is parsed against the catalogue",()=>{
 let clock=0;const follower=createRemoteProgressV1(()=>clock);
 expect(follower.push("starting")).toBeUndefined();
 expect(follower.push("owners 100 of 5054")).toEqual({done:100,total:5054,ratePerMinute:null,etaSeconds:null});
 clock=60000;
 const latest=follower.push("a 200 of 5054\nowners 400 von 5054")!;
 expect(latest.ratePerMinute).toBe(300);expect(latest.etaSeconds).toBe(Math.ceil(4654/300*60));
 expect(follower.push("400 of 100")).toEqual(latest);
 expect(remoteProgressLineV1("en","graph","m1",latest)).toContain("400 of 5054, 300 per minute, about 16 min left");
 expect(remoteProgressLineV1("de","graph","m1",latest)).toContain("400 von 5054, 300 pro Minute, noch etwa 16 min");
 expect(remoteRunArgumentsV1(["run","--on","g1-m04","tools","setup","all"])).toMatchObject({id:"tools setup",target:{kind:"worker",name:"g1-m04"},arguments:{targets:["all"]}});
 expect(remoteRunArgumentsV1(["run","--on=any","graph","--graph-policy=fresh","--json","--seconds","60"])).toMatchObject({id:"graph",target:{kind:"any",capability:"graph",headroomMegabytes:12288},arguments:{policy:"fresh",json:true},seconds:60});
 expect(remoteRunArgumentsV1(["run","--on","m1","typecheck","a/b.ts","--no-importers"]).arguments).toEqual({paths:["a/b.ts"],noImporters:true});
 for(const bad of [["run","tools","setup"],["run","--on","m1","run"],["run","--on","m1","graph","--bogus"],["run","--on","m1","graph","x"]])expect(()=>remoteRunArgumentsV1(bad),bad.join(" ")).toThrow();
});

test("a sealed generation is adopted by its digest: exactly the reported head is requested, restored or already held is success, anything else is a typed bilingual fault",async()=>{
 const adoption=vectors.valid.Adoption[0]!;
 const head=remoteHeadOfAdoptionV1(adoption);
 expect(head).toEqual({manifest:adoption.manifest,origin:"g1-m06",generation:7,scope:"all",identity:"i",platform:"darwin-arm64",implementation:"x"});
 const seen:unknown[]=[];
 for(const status of ["restored","current","local"]){
  const done=await adoptRemoteGenerationV1({adoption,signal,port:async asked=>{seen.push(asked);return{status,generation:9};}});
  expect(done).toEqual({ok:true,generation:9,digest:adoption.manifest});
 }
 expect(seen).toEqual([head,head,head]);
 for(const status of ["changed","absent","busy","incomplete"]){
  const failed=await adoptRemoteGenerationV1({adoption,signal,port:async()=>({status,reason:"r"})});
  expect(failed.ok).toBe(false);
  if(!failed.ok){expect(failed.fault.code).toBe("adoption");expect(failed.fault.en).toContain(status);expect(failed.fault.de).toContain(status);}
 }
 const thrown=await adoptRemoteGenerationV1({adoption,signal,port:async()=>{throw Error("store down");}});
 expect(thrown.ok).toBe(false);
});

test("the store-safe cleanup removes only plain folders directly below its base and keeps links, files, absent folders, bad names and every folder that holds the checkout or a machine store",()=>{
 const state=new Map<string,{directory:boolean;symbolicLink:boolean}>([["/b/hpilot",{directory:true,symbolicLink:false}],["/b/hheap",{directory:true,symbolicLink:false}],["/b/link",{directory:true,symbolicLink:true}],["/b/file",{directory:false,symbolicLink:false}],["/b/home",{directory:true,symbolicLink:false}],["/b/s",{directory:true,symbolicLink:false}]]),removed:string[]=[];
 const done=cleanRemoteRootsV1({base:"/b",checkout:"/b/home/semio",stores:["/b/s/store"],names:["hpilot","hheap","link","file","gone","../etc","home","s","hpilot"],files:{status:path=>state.get(path),remove:path=>{removed.push(path);}}});
 expect(done.removed).toEqual(["hpilot","hheap"]);expect(removed).toEqual(["/b/hpilot","/b/hheap"]);
 expect(done.kept).toEqual([{name:"link",reason:"protected"},{name:"file",reason:"protected"},{name:"gone",reason:"absent"},{name:"../etc",reason:"name"},{name:"home",reason:"protected"},{name:"s",reason:"protected"}]);
 const real=temporary();mkdirSync(join(real,"a"));writeFileSync(join(real,"a","x"),"1");symlinkSync(join(real,"a"),join(real,"l"));
 expect(cleanRemoteRootsV1({base:real,checkout:"/elsewhere",stores:[],names:["a","l"]}).removed).toEqual(["a"]);
 expect(readdirSync(real)).toEqual(["l"]);
});

test("running operations are recorded for the fleet status with their progress and dropped when the requester is gone or the record is old",()=>{
 const directory=temporary(),open=openRemoteRunningV1({directory,nonce:"2".repeat(32),operation:"graph",worker:"any",pid:4242,now:()=>1000});
 open.worker("g1-m06");open.progress({done:5,total:10,ratePerMinute:1,etaSeconds:300});
 const rows=readRemoteRunningV1(directory,{now:61000,alive:pid=>pid===4242});
 expect(rows).toHaveLength(1);expect(rows[0]).toMatchObject({worker:"g1-m06",operation:"graph",progress:{done:5,total:10}});
 expect(remoteRunningLineV1("en",rows[0]!,61000)).toBe("g1-m06  graph  1 min 5/10, eta 5 min");
 expect(remoteRunningLineV1("de",rows[0]!,61000)).toContain("Rest 5 min");
 expect(readRemoteRunningV1(directory,{now:61000,alive:()=>false})).toHaveLength(0);
 expect(readRemoteRunningV1(directory,{now:1000+REMOTE_OPERATION_POLICY_V1.registry.maximumAgeSeconds*1000+1,alive:()=>true,prune:true})).toHaveLength(0);
 expect(readdirSync(directory)).toEqual([]);
 open.end();
});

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

const demoRow=(script:string,adopts?:true):RemoteOperationRowV1=>({id:"demo",prefix:["-e",script],spec:{mode:"allowed",execution:"command",capability:"tools",memoryMegabytes:64,seconds:30,...adopts?{adopts:"graph-generation"}:{},arguments:[]} as RemoteSpecV1});
function fleet(script:string,input:Readonly<{capabilities?:string[];adopts?:true;publish?:()=>Promise<never|undefined>}>={}){
 const memory=new Memory(),directory=temporary(),root=temporary(),registry=join(temporary(),"ops"),demo=new Map([["demo",demoRow(script,input.adopts)]]);
 const requester=replica({origin:"g1-server",peers:async()=>["g1-m04"]}),worker=replica({origin:"g1-m04"});
 const operations=createRemoteOperationsV1({root,replica:worker,repo:process.execPath,environment:{...process.env},capabilities:input.capabilities??["tools"],available:async()=>1e6,table:demo,directory:registry,waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{},...input.publish?{publish:input.publish as never}:{}});
 const tests=createCheckoutTestsV1({root,replica:worker,repo:process.execPath,environment:{...process.env},operations,waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{}});
 const log={pins:[] as (string|undefined)[],properties:[] as {name:string;value:string}[],stage:[] as string[]};
 const execute=(async(call:Parameters<typeof executeOffloadV1>[0])=>{
  const action=decodeProtobufV1(REAPI_V1.action,memory.blobs.get(call.action.hash)!) as {platform:{properties:{name:string;value:string}[]}};
  log.properties=action.platform.properties;log.pins.push(action.platform.properties.find(row=>row.name==="semio-pin")?.value);
  call.onStage?.("EXECUTING");log.stage.push("EXECUTING");
  const result=await executeRemoteExecutionActionV1({instance:call.instance,action:{hash:call.action.hash,size:call.action.size_bytes},timeoutSeconds:60,content:memory,directory,workerName:"host-1",sandbox:selectRemoteExecutionSandboxV1("isolated-root"),materialize:"copy",inlineOutputBytes:1<<20,signal:call.signal??new AbortController().signal,actions:"any",checkoutTests:tests});
  if(result.outcome==="refused")return{kind:"declined",reason:"no-idle-machine",detail:result.status.message} as const;
  if(result.outcome==="cancelled")return{kind:"declined",reason:"cancelled",detail:""} as const;
  if(result.outcome!=="completed")return{kind:"declined",reason:"worker-policy",detail:result.status.message} as const;
  return{kind:"done",actionResult:decodeProtobufV1(REAPI_V1.actionResult,result.actionResult!),cached:false,origin:"host-1"} as const;
 }) as typeof executeOffloadV1;
 const session:OffloadSessionV1={endpoint:"http://x",content:memory,instance:"main",token:undefined,executionToken:undefined,workspace:undefined};
 const ask=(extra:Partial<Parameters<typeof runRemoteOperationV1>[0]>={},ports:object={})=>runRemoteOperationV1({root,memoRoot:temporary(),environment:{},id:"demo",arguments:{},target:{kind:"any",capability:"tools",headroomMegabytes:0},budget:{seconds:30,memoryMegabytes:64},language:"en",...extra,ports:{replica:requester,openSession:async()=>session,execute,table:demo,sleep:async()=>{},...ports}});
 return{ask,log,registry,memory};
}

test("an operation goes through the scheduler to a worker, runs its catalogue command, returns the structured result with bounded tails, and a failing command is a typed fault with the worker's exit status",async()=>{
 const {ask,log,registry}=fleet("process.stderr.write('3 of 10\\n');process.stdout.write(JSON.stringify({owners:7}));"),pieces:string[]=[];
 const done=await ask({onOutput:text=>{pieces.push(text);}});
 expect(done.kind).toBe("done");
 if(done.kind==="done"){expect(done.worker).toBe("g1-m04");expect(done.result.status).toBe("done");expect(done.result.result).toEqual({owners:7});expect(done.result.tail.stderr).toContain("3 of 10");expect(done.result.exitCode).toBe(0);}
 expect(log.pins).toEqual(["g1-m04"]);
 expect(log.properties).toContainEqual({name:"semio-operation",value:"tools"});
 expect(existsSync(registry)?readdirSync(registry).filter(name=>name.endsWith(".json")):[]).toEqual([]);
 const failing=fleet("process.stderr.write('boom');process.exit(3);"),failed=await failing.ask();
 expect(failed.kind).toBe("fault");
 if(failed.kind==="fault"){expect(failed.fault.code).toBe("failed");expect(failed.fault.en).toContain("status 3");expect(failed.fault.de).toContain("Status 3");expect(failed.fault.en).toContain("boom");}
 const refused=await fleet("1").ask({id:"run"});
 expect(refused).toMatchObject({kind:"fault",fault:{code:"refused-operation"}});
 const nobody=await fleet("1").ask({target:{kind:"worker",name:"g1-m99"}});
 expect(nobody).toMatchObject({kind:"fault",fault:{code:"unavailable"}});
});

test("a worker that cannot take the operation refuses with a typed fault and the requester reports it; capability lacking is tried elsewhere and finally reported",async()=>{
 const lacking=await fleet("1",{capabilities:["graph"]}).ask();
 expect(lacking).toMatchObject({kind:"fault",fault:{code:"no-capability"}});
});

test("cancel stops the whole process tree of the operation by its recorded pids and removes its record",async()=>{
 const script="const {spawn}=require('node:child_process');const child=spawn(process.execPath,['-e','setInterval(()=>{},1000)'],{stdio:'ignore'});require('node:fs').writeFileSync(process.env.PIDFILE,String(process.pid)+' '+child.pid);process.stderr.write('1 of 100\\n');setInterval(()=>{},1000);";
 const pidfile=join(temporary(),"pids");process.env.PIDFILE=pidfile;
 const {ask,registry}=fleet(script),controller=new AbortController(),running=ask({signal:controller.signal});
 const deadline=Date.now()+30000;
 while((!existsSync(pidfile)||readFileSync(pidfile,"utf8").split(" ").length<2||!existsSync(registry)||readdirSync(registry).filter(name=>name.endsWith(".json")).length===0)&&Date.now()<deadline)await new Promise(done=>setTimeout(done,20));
 const [parent,child]=readFileSync(pidfile,"utf8").split(" ").map(Number) as [number,number];
 const recorded=JSON.parse(readFileSync(join(registry,readdirSync(registry).find(name=>name.endsWith(".json"))!),"utf8")) as {pid:number;operation:string};
 expect(recorded).toMatchObject({operation:"demo"});expect(recorded.pid).toBeGreaterThan(0);
 controller.abort();
 const outcome=await running;
 expect(outcome).toMatchObject({kind:"fault",fault:{code:"cancelled"}});
 const dead=async(pid:number)=>{for(let at=0;at<500;at++){try{process.kill(pid,0);}catch{return true;}await new Promise(done=>setTimeout(done,20));}return false;};
 expect(await dead(parent),"operation process").toBe(true);
 expect(await dead(child),"its child").toBe(true);
 expect(readdirSync(registry).filter(name=>name.endsWith(".json"))).toEqual([]);
 delete process.env.PIDFILE;
},60000);

test("a sealed generation the worker published is adopted by its digest on the requester, and an adoption that does not match is a typed fault",async()=>{
 const head={manifest:"c".repeat(64),origin:"g1-m04",generation:3,scope:"all",identity:"i",platform:"darwin-arm64",implementation:"x"};
 const adopted:unknown[]=[],{ask}=fleet("process.stdout.write('{}');",{adopts:true,publish:async()=>({...head,owners:5054}) as never});
 const done=await ask({},{adopt:async(asked:unknown)=>{adopted.push(asked);return{status:"restored",generation:11};}});
 expect(done.kind).toBe("done");
 if(done.kind==="done")expect(done.adopted).toEqual({generation:11,digest:head.manifest});
 expect(adopted).toEqual([head]);
 const changed=await fleet("process.stdout.write('{}');",{adopts:true,publish:async()=>({...head}) as never}).ask({},{adopt:async()=>({status:"changed"})});
 expect(changed).toMatchObject({kind:"fault",fault:{code:"adoption"}});
 const unpublished=await fleet("process.stdout.write('{}');",{adopts:true,publish:async()=>undefined}).ask({},{adopt:async()=>({status:"restored"})});
 expect(unpublished).toMatchObject({kind:"fault",fault:{code:"adoption"}});
});
