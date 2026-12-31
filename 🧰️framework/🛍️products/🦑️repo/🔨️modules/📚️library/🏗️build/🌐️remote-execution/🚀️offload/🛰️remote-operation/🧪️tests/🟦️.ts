import {Database} from "bun:sqlite";
import offloadSchema from "../../🧬️schema/🔣️.json" with {type:"json"};
import acceptanceStages from "./acceptance-stages.json" with {type:"json"};
import {jest,afterEach,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {decodeProtobufV1,encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import type {RemoteExecutionDigestV1} from "../../../🟦️.ts";
import {executeRemoteExecutionActionV1,type RemoteExecutionReservationV1} from "../../../👷️worker/🟦️.ts";
import {selectRemoteExecutionSandboxV1} from "../../../🔒️sandbox/🟦️.ts";
import {openOffloadSessionV1,type OffloadSessionV1} from "../../🟦️.ts";
import {fleetCacheLocalPathV1} from "../../../../🌐️remote-cache/🛰️fleet/🟦️.ts";
import type {executeOffloadV1} from "../../🔌️client/🟦️.ts";
import {createCheckoutTestsV1} from "../../🔬️checkout-test/👷️worker/🟦️.ts";
import {offloadCheckoutTestV1} from "../../🔬️checkout-test/🔌️client/🟦️.ts";
import {CHECKOUT_TEST_POLICY_V1,encodeCheckoutTestChunkV1} from "../../🔬️checkout-test/📐️policy/🟦️.ts";
import {shipOffloadActionV1} from "../../📜️action/🟦️.ts";
import {repoProfileV1} from "../../../../⏱️profile/🟨️.mjs";
import type {CheckoutTestReplicaV1} from "../../🔬️checkout-test/🧭️replica/🟦️.ts";
import {adoptRemoteGenerationV1,remoteHeadOfAdoptionV1} from "../🧲️adopt/🟦️.ts";
import {runRemoteOperationV1,selectRemoteWorkersV1} from "../🔌️client/🟦️.ts";
import {cleanRemoteRootsV1} from "../🧼️clean/🟦️.ts";
import {planBuildDoorV1} from "../../../../🚪️door/🟦️.ts";
import {remoteRunArgumentsV1,runFleetRunCliV1} from "../⌨️command/🟦️.ts";
import {createRemoteProgressV1,REMOTE_OPERATION_POLICY_V1,remoteBudgetV1,remoteFaultOfLineV1,remoteFaultLineV1,remoteFaultV1,remoteOperationProblemV1,remoteOperationTableV1,remoteProgressLineV1,resolveRemoteOperationV1,type RemoteOperationRowV1,type RemoteSpecV1} from "../📐️policy/🟦️.ts";
import {openRemoteRunningV1,readRemoteRunningV1,remoteRunningLineV1} from "../📋️registry/🟦️.ts";
import {createRemoteOperationsV1} from "../👷️worker/🟦️.ts";
import {BUILD_HOLDS_PROTOCOL_V1 as holdsProtocol} from "../../../../✋️holds/🟦️.ts";
import {machineStateDirectoryV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import holdVectors from "../../../../✋️holds/🧪️tests/🔣️.json" with {type:"json"};
import catalogue from "../../../../⚙️operations/🔣️catalog.json" with {type:"json"};
import operationsSchema from "../../../../⚙️operations/🧬️schema/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import preparationGrants from "./snapshot-preparation-grants.json" with {type:"json"};
import cargoWorkerReservation from "./cargo-worker-reservation.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};
import progressFixture from "./📈️progress.json" with {type:"json"};
import {nativeBuildDiagnosticLinesV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📣️diagnostics/🟦️.ts";
import nativeSourceVectors from "./native-source-vectors.json" with {type:"json"};
import nativeSourceLinkVectors from "./native-source-link-vectors.json" with {type:"json"};
import {admitNativeSourceEvidenceV1,verifyNativeSourceOutcomeV1} from "../🧾️native-source/🟦️.ts";
import {selectedNativeSourceV1} from "../🧾️native-source/🎯️selection/🟦️.ts";
import {beginHeldNativeV1} from "../🧾️native-source/📸️held/🟦️.ts";

const scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=():string=>{const path=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-remote-operation-"));scratch.push(path);return path;};
const ajv=new Ajv({strict:false,allowUnionTypes:true}),validator=(name:string)=>ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:`#/definitions/${name}`});
const table=remoteOperationTableV1();
const cut={"g1-m01":{segment:2,bytes:50}};
const replica=(own:Partial<CheckoutTestReplicaV1>&{origin:string}):CheckoutTestReplicaV1=>({cut:async()=>cut,ready:async()=>({ready:true,detail:"ready"}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>"d",...own});
const signal=new AbortController().signal;
const request=(extra:object={})=>({version:1 as const,kind:"operation" as const,nonce:"1".repeat(32),operation:{id:"tools setup",arguments:{targets:["all"]}},target:{kind:"worker" as const,name:"g1-m04"},cut,language:"en" as const,budget:{seconds:600,memoryMegabytes:512},...extra});
const workerOf=(own:Partial<Parameters<typeof createRemoteOperationsV1>[0]>={})=>createRemoteOperationsV1({root:"/checkout",replica:replica({origin:"g1-m04"}),repo:"/bin/repo",environment:{PATH:"/bin",DROP:undefined},capabilities:["tools","graph"],available:async()=>20000,waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{},now:(()=>{let at=0;return()=>at+=1;})(),directory:temporary(),...own});

test("the catalogue marks exactly the allowed operations remote, each with a record the schema accepts, and refuses every other one",()=>{
 expect([...table.keys()].sort()).toEqual(["cache gc","cargo build","cargo carried","cargo check","dev process-matrix","doctor","fleet clean","graph","leases status","run","test-file","tools setup","tools verify","typecheck"]);
 const valid=ajv.compile(operationsSchema as never);
 expect(valid(catalogue),JSON.stringify(valid.errors?.[0])).toBe(true);
 const broken=JSON.parse(JSON.stringify(catalogue)) as {operations:{name:string;remote?:{mode:string}}[]};
 broken.operations.find(row=>row.name==="graph")!.remote!.mode="denied";
 expect(valid(broken)).toBe(false);
 for(const row of table.values()){expect(row.spec.mode).toBe("allowed");expect(REMOTE_OPERATION_POLICY_V1.capabilities).toContain(row.spec.capability);}
 for(const refused of ["run-many","exec","land","service host","session","remote-execution","scheduler run","capacity run","cache clear","dependencies","cargo","tools exec","fleet status"])expect(table.has(refused),refused).toBe(false);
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
 for(const [id,args,code] of [["run-many",{},"refused-operation"],["tools exec",{},"refused-operation"],["tools setup",{shell:"x"},"refused-argument"],["tools setup",{targets:["a;b"]},"refused-argument"],["graph",{policy:"x"},"refused-argument"]] as const){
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
 expect((await fault(workerOf({withheld:()=>["tools"]}).begin(request() as never,signal))).code,"a degraded worker withholds the capability of its failed stage").toBe("no-capability");
 expect((await workerOf({withheld:()=>["cargo"]}).begin(request() as never,signal)).kind,"and keeps the others").toBe("run");
 const low=await fault(workerOf({available:async()=>1500}).begin(request() as never,signal));
 expect(await workerOf({available:async()=>1500}).begin(request() as never,signal),"missing headroom is a memory refusal").toMatchObject({kind:"refuse",reason:"memory"});
 expect(low.code).toBe("no-headroom");expect(low.en).toContain("1500");expect(low.de).toContain("1500");
 expect((await fault(workerOf({replica:replica({origin:"g1-m04",namedSetup:async({origin,capability},caller)=>{expect({origin,capability,caller}).toEqual({origin:"g1-m04",capability:"tools",caller:signal});return{ready:false,detail:"working"};}})}).begin(request() as never,signal))).code).toBe("not-ready");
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

test("remote progress keeps byte diagnostics out of item counts across chunks",()=>{
 const validator=new Ajv({strict:false});expect(validator.validate({definitions:schema.definitions,$ref:"#/definitions/ProgressFixture"},progressFixture),JSON.stringify(validator.errors)).toBe(true);
 const produced=nativeBuildDiagnosticLinesV1("provenanceReading",{work:2,bytes:2,totalBytes:4845540},{SEMIO_LANGUAGE:"en"})[0]!;
 expect(progressFixture.samples[2]!.chunk+progressFixture.samples[3]!.chunk).toBe(produced+"\n");
 let clock=0,carry="",expected:{done:number;total:number}|undefined;const progress=createRemoteProgressV1(()=>clock),db=new Database(":memory:");
 try{
  const oracle=db.query<{done:number|null;total:number|null},[string]>(`select case when ?1 like 'Checking (%' then cast(substr(?1,11,instr(?1,'/')-11) as integer) when ?1 like 'owners %' then cast(substr(?1,8,instr(?1,' of ')-8) as integer) end done, case when ?1 like 'Checking (%' then cast(substr(?1,instr(?1,'/')+1) as integer) when ?1 like 'owners %' then cast(substr(?1,instr(?1,' of ')+4) as integer) end total`);
  for(const row of progressFixture.samples){clock=row.at;carry+=row.chunk;if(carry.endsWith("\n")){const found=oracle.get(carry)!;if(found.done!==null&&found.total!==null)expected={done:found.done,total:found.total};carry="";}const observed=progress.push(row.chunk);expect(observed).toMatchObject(expected!);expect(expected).toEqual({done:row.done,total:row.total});expect(observed?.ratePerMinute!==null).toBe(row.rateKnown);}
 }finally{db.close();}
});

test("progress takes the last count, derives rate and eta from the injected clock, and is printed in both languages; the command line is parsed against the catalogue",()=>{
 let clock=0;const follower=createRemoteProgressV1(()=>clock);
 expect(follower.push("starting\n")).toBeUndefined();
 expect(follower.push("owners 100 of 5054\n")).toEqual({done:100,total:5054,ratePerMinute:null,etaSeconds:null});
 clock=60000;
 const latest=follower.push("a 200 of 5054\nowners 400 von 5054\n")!;
 expect(latest.ratePerMinute).toBe(300);expect(latest.etaSeconds).toBe(Math.ceil(4654/300*60));
 expect(follower.push("400 of 100\n")).toEqual(latest);
 expect(remoteProgressLineV1("en","graph","m1",latest)).toContain("400 of 5054, 300 per minute, about 16 min left");
 expect(remoteProgressLineV1("de","graph","m1",latest)).toContain("400 von 5054, 300 pro Minute, noch etwa 16 min");
 expect(remoteRunArgumentsV1(["run","--on","g1-m04","tools","setup","all"])).toMatchObject({id:"tools setup",target:{kind:"worker",name:"g1-m04"},arguments:{targets:["all"]}});
 expect(remoteRunArgumentsV1(["run","--on=any","graph","--graph-policy=fresh","--json","--seconds","60"])).toMatchObject({id:"graph",target:{kind:"any",capability:"graph"},arguments:{policy:"fresh",json:true},seconds:60});
 expect(remoteRunArgumentsV1(["run","--on","m1","typecheck","a/b.ts","--no-importers"]).arguments).toEqual({paths:["a/b.ts"],noImporters:true});
 expect(remoteRunArgumentsV1(["run","--on=worker-a","test-file","--","--on=worker-b test/ß feature.rs"])).toMatchObject({id:"test-file",target:{kind:"worker",name:"worker-a"},arguments:{paths:["--on=worker-b test/ß feature.rs"]}});
 for(const bad of [["run","tools","setup"],["run","--on","m1","graph","--bogus"],["run","--on","m1","graph","x"]])expect(()=>remoteRunArgumentsV1(bad),bad.join(" ")).toThrow();
 const taskless=remoteRunArgumentsV1(["run","--on","m1","run"]);
 expect(resolveRemoteOperationV1(remoteOperationTableV1(),taskless.id,taskless.arguments)).toMatchObject({ok:false,fault:{code:"refused-argument"}});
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

test("the store-safe cleanup removes only plain folders directly below its base and keeps links, files, absent folders, bad names and every folder that holds the checkout or a machine store",async()=>{
 const state=new Map<string,{directory:boolean;symbolicLink:boolean}>([["/b/hpilot",{directory:true,symbolicLink:false}],["/b/hheap",{directory:true,symbolicLink:false}],["/b/link",{directory:true,symbolicLink:true}],["/b/file",{directory:false,symbolicLink:false}],["/b/home",{directory:true,symbolicLink:false}],["/b/s",{directory:true,symbolicLink:false}]]),removed:string[]=[];
 const preview=await cleanRemoteRootsV1({base:"/b",checkout:"/b/home/semio",stores:["/b/s/store"],names:["hpilot","hheap","link","file","gone","../etc","home","s","hpilot"],dryRun:true,files:{status:path=>state.get(path),refusal:async()=>undefined,remove:path=>{removed.push(path);}}});expect(preview.removed).toEqual(["hpilot","hheap"]);expect(preview.kept.map(row=>row.name)).toEqual(["link","file","gone","../etc","home","s"]);expect(removed).toEqual([]);
 const done=await cleanRemoteRootsV1({base:"/b",checkout:"/b/home/semio",stores:["/b/s/store"],names:["hpilot","hheap","link","file","gone","../etc","home","s","hpilot"],files:{status:path=>state.get(path),refusal:async()=>undefined,remove:path=>{removed.push(path);}}});
 expect(done.removed).toEqual(["hpilot","hheap"]);expect(removed).toEqual(["/b/hpilot","/b/hheap"]);
 expect(done.kept).toEqual([{name:"link",reason:"protected"},{name:"file",reason:"protected"},{name:"gone",reason:"absent"},{name:"../etc",reason:"name"},{name:"home",reason:"protected"},{name:"s",reason:"protected"}]);
 const real=temporary();mkdirSync(join(real,"a"));writeFileSync(join(real,"a","x"),"1");symlinkSync(join(real,"a"),join(real,"l"));
 expect((await cleanRemoteRootsV1({base:real,checkout:"/elsewhere",stores:[],names:["a","l"]})).removed).toEqual(["a"]);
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
function fleet(script:string,input:Readonly<{capabilities?:string[];adopts?:true;publish?:()=>Promise<never|undefined>;operation?:string;environment?:NodeJS.ProcessEnv;reservation?:RemoteExecutionReservationV1;root?:string}>={}){
 const memory=new Memory(),directory=temporary(),root=input.root??temporary(),registry=join(temporary(),"ops"),operation=input.operation??"demo",demo=new Map([[operation,{...demoRow(script,input.adopts),id:operation}]]);
 const requester=replica({origin:"g1-server",peers:async()=>["g1-m04"],namedSetup:async({origin})=>({ready:origin==="g1-m04",detail:"ready"})}),worker=replica({origin:"g1-m04"});
 const operations=createRemoteOperationsV1({root,replica:worker,repo:process.execPath,environment:{...process.env,...input.environment},capabilities:input.capabilities??["tools"],available:async()=>1e6,table:demo,directory:registry,waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{},...input.publish?{publish:input.publish as never}:{}});
 const tests=createCheckoutTestsV1({root,replica:worker,repo:process.execPath,environment:{...process.env},operations,waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{}});
 const log={pins:[] as (string|undefined)[],properties:[] as {name:string;value:string}[],stage:[] as string[]};
 const execute=(async(call:Parameters<typeof executeOffloadV1>[0])=>{
  const action=decodeProtobufV1(REAPI_V1.action,memory.blobs.get(call.action.hash)!) as {platform:{properties:{name:string;value:string}[]}};
  log.properties=action.platform.properties;log.pins.push(action.platform.properties.find(row=>row.name==="semio-pin")?.value);
  call.onStage?.("EXECUTING");log.stage.push("EXECUTING");
  const result=await executeRemoteExecutionActionV1({instance:call.instance,action:{hash:call.action.hash,size:call.action.size_bytes},timeoutSeconds:60,content:memory,directory,workerName:"host-1",sandbox:selectRemoteExecutionSandboxV1("isolated-root"),materialize:"copy",inlineOutputBytes:1<<20,signal:call.signal??new AbortController().signal,actions:"any",checkoutTests:tests,reservation:input.reservation});
  if(result.outcome==="refused")return{kind:"declined",reason:"no-idle-machine",detail:result.status.message} as const;
  if(result.outcome==="cancelled")return{kind:"declined",reason:"cancelled",detail:""} as const;
  if(result.outcome!=="completed")return{kind:"declined",reason:"worker-policy",detail:result.status.message} as const;
  return{kind:"done",actionResult:decodeProtobufV1(REAPI_V1.actionResult,result.actionResult!),cached:false,origin:"host-1"} as const;
 }) as typeof executeOffloadV1;
 const session:OffloadSessionV1={endpoint:"http://x",content:memory,instance:"main",token:undefined,executionToken:undefined,workspace:undefined};
 const ask=(extra:Partial<Parameters<typeof runRemoteOperationV1>[0]>={},ports:object={})=>runRemoteOperationV1({root,memoRoot:temporary(),environment:{},id:operation,arguments:{},target:{kind:"any",capability:"tools",headroomMegabytes:0},budget:{seconds:30,memoryMegabytes:64},language:"en",...extra,ports:{replica:requester,openSession:async()=>session,execute,table:demo,sleep:async()=>{},...ports}});
 return{ask,log,registry,memory};
}

test("replayed execution stages acknowledge one worker once and never after cancellation",async()=>{
 const sql=new Database(":memory:");
 try{
  for(const row of acceptanceStages){
   const {ask}=fleet(""),accepted:string[]=[],controller=new AbortController();
   const execute=async(call:Parameters<typeof executeOffloadV1>[0])=>{
    for(const stage of row.events){
     if(stage==="cancel"){controller.abort();continue;}
     if(stage==="EXECUTING"||stage==="QUEUED")call.onStage?.(stage);
    }
    return {kind:"declined",reason:"cancelled",detail:""} as const;
   };
   await ask({signal:controller.signal,onAccepted:worker=>accepted.push(worker)},{execute});
   const independent=sql.query("select exists(select 1 from json_each(?1) where value='EXECUTING' and key < coalesce((select min(key) from json_each(?1) where value='cancel'),9999)) as accepted").get(JSON.stringify(row.events)) as {accepted:number};
   expect(independent.accepted).toBe(row.accepted.length);
   expect(accepted).toEqual(row.accepted);
  }
 }finally{sql.close();}
});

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
 const nobody=await fleet("1").ask({target:{kind:"worker",name:"g1-m99"},platform:"linux-x64"});
 expect(nobody).toMatchObject({kind:"fault",fault:{code:"worker-checkout-unavailable"}});
});

const fleetOutputRepo=process.env.SEMIO_TEST_FLEET_OUTPUT_REPO;

test.skipIf(!fleetOutputRepo)("the named requester follows the bounded native output child through the scheduler and returns its terminal receipt",async()=>{
 const {ask,log}=fleet("process.stderr.write(Buffer.from([0x61,0xe2]));setTimeout(()=>{process.stderr.write(Buffer.from([0x82,0xac,0x62,0x0a]));process.stdout.write('{}');},550);");
 const displayed:{text:string;origin:string}[]=[],accepted:string[]=[];
 const marks=()=>repoProfileV1().summary().rows.filter((row:{phase:string})=>row.phase==="tool.fleet.output.stream.native").length;
 const originalMarks=marks();
 const done=await ask({target:{kind:"worker",name:"g1-m04"},platform:"linux-x64",
  environment:{SEMIO_FLEET_NATIVE_READER:fleetOutputRepo,SEMIO_TOOL_REPO:fleetOutputRepo},
  onAccepted:worker=>accepted.push(worker),onOutput:(text,origin)=>displayed.push({text,origin})});
 expect(accepted).toEqual(["g1-m04"]);
 expect(log.pins).toEqual(["g1-m04"]);
 if(repoProfileV1().enabled)expect(marks()).toBe(originalMarks+1);
 expect(displayed.map(piece=>piece.text).join("")).toBe("a€b\n");
 expect(new Set(displayed.map(piece=>piece.origin))).toEqual(new Set(["g1-m04"]));
 expect(done).toMatchObject({kind:"done",worker:"g1-m04",result:{status:"done",result:{}}});
});

test.skipIf(!fleetOutputRepo)("a timed-out named live-log drain preserves success and ignores the late piece",async()=>{
 const {ask}=fleet("process.stdout.write('{}');");
 const displayed:string[]=[],waiting:((value:Uint8Array)=>void)[]=[];
 let nonce="",cancelled=0;
 const result=await ask({target:{kind:"worker",name:"g1-m04"},platform:"linux-x64",
  environment:{SEMIO_FLEET_NATIVE_READER:fleetOutputRepo,SEMIO_TOOL_REPO:fleetOutputRepo},
  onOutput:text=>displayed.push(text)},{
  ship:async(input:Parameters<typeof shipOffloadActionV1>[0])=>{
   const request=input.spec.files.get(CHECKOUT_TEST_POLICY_V1.request.path)!;
   nonce=JSON.parse(readFileSync(request,"utf8")).nonce as string;
   return shipOffloadActionV1(input);
  },
  readChunk:(_key:string,signal:AbortSignal)=>new Promise<Uint8Array>(resolve=>{
   waiting.push(resolve);
   if(signal.aborted)cancelled++;
   else signal.addEventListener("abort",()=>{cancelled++;},{once:true});
  }),
 });
 expect(result).toMatchObject({kind:"done",worker:"g1-m04",result:{status:"done",result:{}}});
 expect(nonce).toMatch(/^[a-f0-9]{32}$/u);
 expect(waiting.length).toBeGreaterThan(0);
 expect(cancelled).toBe(waiting.length);
 const late=encodeCheckoutTestChunkV1({version:1,nonce,index:0,offset:0,origin:"g1-m04",data:"bGF0ZQ==",last:true});
 const framed=encodeProtobufV1(REAPI_V1.actionResult,{stderr_raw:late});
 for(const resolve of waiting)resolve(framed);
 await new Promise(resolve=>setTimeout(resolve,30));
 expect(displayed).toEqual([]);
},10000);

test("the terminal receipt belongs to the selected worker and requested operation",async()=>{
 for(const row of vectors.resultCorrelation){
  const {ask}=fleet("process.stdout.write('{}')");
  const result=await ask({}, {read:async()=>({directory:new Map(),files:new Map(),exitCode:0,stderr:Buffer.alloc(0),stdout:Buffer.from(JSON.stringify({version:1,kind:"operation",origin:row.worker,operation:row.operation,status:"done",exitCode:0,seconds:1,tail:{stdout:"",stderr:""},result:{}}))})});
  if(row.ok)expect(result).toMatchObject({kind:"done",worker:row.worker});
  else expect(result).toMatchObject({kind:"fault",fault:{code:"result-identity"}});
 }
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


test("the public build door retains the graph policy of a remote operation",()=>{
 const args=["fleet","run","graph","--on=any","--graph-policy=fresh"];
 const {route}=planBuildDoorV1(["repo",...args],{SEMIO_LANGUAGE:"en"});
 expect(route.kind).toBe("light");
 if(route.kind!=="light")return;
 expect(route.args).toEqual(args);
 expect(remoteRunArgumentsV1(route.args.slice(1)).arguments).toEqual({policy:"fresh"});
});

test("the named dashboard worker refuses an unavailable target without offering to the filename's worker",async()=>{
 const vector=JSON.parse(readFileSync(new URL("../../../../../../🎛️dashboard/🧪️tests/🧫️fixtures/🧭️journeys/🔣️.json",import.meta.url),"utf8")).workerTest;
 const root=temporary(),output:string[]=[],progress:string[]=[];let opened=0;
 const {route}=planBuildDoorV1(["repo",...vector.argv],{SEMIO_LANGUAGE:"en"});
 expect(route.kind).toBe("light");
 if(route.kind!=="light")return;
 for(const language of ["en","de"]){
  const registry=join(root,language);
  const code=await runFleetRunCliV1(root,route.args.slice(1),{SEMIO_LANGUAGE:language,SEMIO_FLEET_RUN_WIRE:"1"},line=>output.push(line),{
   registry,scratch:root,progress:line=>progress.push(line),
   ports:{fleetWorkers:async()=>({own:"requester",workers:[{origin:vector.origin,properties:[{name:"Arch",value:"amd64"},{name:"OSFamily",value:"linux"}],running:0,concurrency:1,draining:false}]}),replica:replica({origin:"requester",peers:async()=>[vector.decoy],namedSetup:async({origin})=>({ready:origin===vector.decoy,detail:"setup "+origin})}),
    openSession:async()=>{opened++;throw Error("the selected worker is absent");},
    execute:async()=>{throw Error("an unavailable named operation must never start elsewhere");}}
  });
  expect(code).toBe(2);
  expect(JSON.parse(output.pop()!)).toMatchObject({operation:"test-file",kind:"fault",fault:{code:"worker-checkout-unavailable"}});
  expect(readdirSync(registry)).toEqual([]);
 }
 expect(opened).toBe(0);
 expect(progress).toEqual([]);
});

test("the MCP wire reports a bilingual fault and propagates an already stopped call",async()=>{
 const root=temporary(),env={SEMIO_LANGUAGE:"en",SEMIO_FLEET_RUN_WIRE:"1"},args=["run","leases","status","--on=fixture"],stdout:string[]=[],progress:string[]=[];
 const ports={registry:join(root,"request"),scratch:root,progress:(text:string)=>progress.push(text),ports:{fleetWorkers:async()=>undefined,replica:replica({origin:"requester",peers:async()=>[]})}};
 const code=await runFleetRunCliV1(root,args,env,text=>stdout.push(text),ports);
 expect(code).toBe(2);expect(stdout).toHaveLength(1);
 expect(JSON.parse(stdout.pop()!)).toMatchObject({version:1,operation:"leases status",kind:"fault",fault:{code:"worker-observation-missing"}});
 expect(progress).toEqual([]);
 const stop=new AbortController();stop.abort();
 expect(await runFleetRunCliV1(root,args,env,text=>stdout.push(text),{...ports,signal:stop.signal})).toBe(2);
 const cancelled=JSON.parse(stdout.pop()!);
 expect(cancelled.fault.code).toBe("cancelled");expect(cancelled.fault.en).not.toBe(cancelled.fault.de);
 expect(readdirSync(ports.registry)).toEqual([]);
});


test("remote operation resolves its checkout fleet facts independently of its memo directory",async()=>{
 const root=temporary(),memoRoot=temporary(),path=fleetCacheLocalPathV1(root),endpoint="http://10.0.0.5:8980",now=Date.now();
 mkdirSync(join(root,".cache","f"),{recursive:true});
 writeFileSync(path,JSON.stringify({version:1,fetchedAtMs:now,checkedAtMs:now,selectedEndpoint:null,candidates:[],selectedExecution:endpoint,facts:{version:1,group:"g1",generation:7,publishedAtMs:1,publisher:{origin:"g1-server",directory:"/store",port:6090},cache:{instance:"semio",access:"read-write",protocols:["bazel-http","nx-self-hosted"],protocolVersion:1},auth:{scheme:"semio-fleet-v1",roles:["cache-read","cache-write","submit","worker","admin"]},execution:{origin:"g1-server",port:8980,protocolVersion:1}}}));
 let found:unknown;
 const outcome=await runRemoteOperationV1({root,memoRoot,environment:{},id:"leases status",arguments:{},target:{kind:"worker",name:"g1-m04"},platform:"linux-x64",budget:{seconds:30,memoryMegabytes:64},language:"en",ports:{replica:replica({origin:"requester",peers:async()=>["g1-m04"]}),openSession:async input=>{found=await openOffloadSessionV1({...input,ports:{content:{} as RemoteExecutionContentV1,token:"fixture",instance:"semio"}});return{decline:"cancelled",detail:""};}}});
 expect(outcome).toMatchObject({kind:"fault",fault:{code:"cancelled"}});
 expect(found).toMatchObject({endpoint,workspace:root});
 const checkout=await offloadCheckoutTestV1({root,memoRoot,environment:{},file:"fixture.ts",budgetSeconds:30,language:"en",ports:{replica:replica({origin:"requester",peers:async()=>["g1-m04"]}),openSession:async input=>{found=await openOffloadSessionV1({...input,ports:{content:{} as RemoteExecutionContentV1,token:"fixture",instance:"semio"}});return{decline:"cancelled",detail:""};}}});
 expect(checkout).toMatchObject({kind:"local",reason:"cancelled"});
 expect(found).toMatchObject({endpoint,workspace:root});
 const override=await openOffloadSessionV1({root:memoRoot,workspace:root,environment:{SEMIO_WORKSPACE_ROOT:memoRoot,SEMIO_REMOTE_EXECUTION_ENDPOINT:"http://explicit:1"},ports:{content:{} as RemoteExecutionContentV1,token:"fixture",instance:"semio"}});
 expect(override).toMatchObject({endpoint:"http://explicit:1",workspace:memoRoot});
});


test("candidate declines preserve safe categories and leave wire output unchanged",async()=>{
 const fixture=JSON.parse(readFileSync(new URL("./declines.json",import.meta.url),"utf8")) as {codes:string[];causes:Record<string,string>;expected:string[]};
 const root=temporary(),stdout:string[]=[],progress:string[]=[],memory=new Memory();let at=0;
 const ports={registry:join(root,"request"),scratch:root,progress:(line:string)=>progress.push(line),ports:{replica:replica({origin:"requester"}),candidates:async()=>fixture.codes.map((_,i)=>({origin:"worker-"+i})),openSession:async()=>({endpoint:"http://x",content:memory,instance:"main",token:undefined,executionToken:undefined,workspace:undefined}),ship:async()=>({digest:{hash:"a",size_bytes:1},repair:async()=>{},release:async()=>{}}),execute:async()=>{const worker="worker-"+at,code=fixture.codes[at++]!;return {kind:"declined" as const,reason:"no-idle-machine" as const,refusal:{stage:"refused" as const,predicate:fixture.causes[code]!,momentary:fixture.causes[code]==="memory"||fixture.causes[code]==="replica-behind",worker},detail:code==="private"?"secret worker detail":remoteFaultLineV1(remoteFaultV1(code,{detail:"secret worker detail"}))};}}};
 const code=await runFleetRunCliV1(root,["run","leases","status","--on=any"],{SEMIO_LANGUAGE:"en",SEMIO_FLEET_RUN_WIRE:"1"},line=>stdout.push(line),ports as never);
 expect(code).toBe(2);expect(at).toBe(fixture.codes.length);expect(progress).toEqual(fixture.expected);expect(progress.join(" ")).not.toContain("secret");expect(stdout).toHaveLength(1);expect(JSON.parse(stdout[0]!)).toEqual({version:1,operation:"leases status",kind:"fault",fault:remoteFaultV1("unavailable",{detail:"secret worker detail"})});
});


test("unsafe candidate names and upload refusals never enter diagnostics",async()=>{
 const root=temporary(),stdout:string[]=[],progress:string[]=[],memory=new Memory();
 const ports={registry:join(root,"request"),scratch:root,progress:(line:string)=>progress.push(line),ports:{replica:replica({origin:"requester"}),candidates:async()=>[{origin:"unsafe\nsecret"}],openSession:async()=>({endpoint:"http://x",content:memory,instance:"main",token:undefined,executionToken:undefined,workspace:undefined}),ship:async()=>({declined:"unavailable",detail:"private upload detail"})}};
 expect(await runFleetRunCliV1(root,["run","leases","status","--on=any"],{SEMIO_LANGUAGE:"de",SEMIO_FLEET_RUN_WIRE:"1"},line=>stdout.push(line),ports as never)).toBe(2);
 expect(progress).toEqual(["worker: abgelehnt (refused)"]);expect(stdout).toHaveLength(1);
});


test("explicit native source requests are closed and fail before execution without a producer witness",async()=>{
 const oracle=spawnSync(testPythonV1()??"python3",["-I","-c",`import json,re,sys
v=json.load(sys.stdin)
def valid(x):
 s=x.get("source",{})
 return set(x)=={"version","source","platform","arch"} and x["version"]==1 and x["platform"] in ("linux","win32","darwin") and x["arch"] in ("x64","arm64") and set(s)=={"version","algorithm","digest","files"} and s["version"]==1 and s["algorithm"]=="sha256-path-content-v1" and re.fullmatch("[a-f0-9]{64}",s["digest"]) is not None and type(s["files"]) is int and s["files"]>0
print(json.dumps([valid(c["value"]) for c in v["cases"]]))`],{input:JSON.stringify(nativeSourceVectors),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);const expected=JSON.parse(oracle.stdout),validate=validator("NativeSourceRequest");
 nativeSourceVectors.cases.forEach((row,index)=>{expect(validate(row.value),row.name).toBe(row.valid);expect(expected[index],row.name).toBe(row.valid);});
 const begun=await workerOf().begin(request({nativeSource:nativeSourceVectors.cases[0]!.value}) as never,signal);
 expect(begun.kind).toBe("fail");expect(remoteFaultOfLineV1((begun as {message:string}).message)?.code).toBe("refused-argument");
});


test("held native source evidence joins issuer, before and after identities and the successful exact terminal result",async()=>{
 const oracle=spawnSync(testPythonV1()??"python3",["-I","-c",`import json,sys
v=json.load(sys.stdin)
print(json.dumps([r["before"]==r["after"]==r["expected"] and r["platform"]==r["expectedPlatform"] and r["arch"]==r["expectedArch"] and r["status"]==0 for r in v["cases"]]))`],{input:JSON.stringify(nativeSourceLinkVectors),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);const expected=JSON.parse(oracle.stdout),crypto=await import("node:crypto"),{snapshotReceiptSetV1}=await import("../../../../📸️snapshot/🧾️terminal/🟦️.ts"),token="1".repeat(32),hash="2".repeat(64),result=JSON.stringify({status:"passed",files:[{file:"a.rs",mode:"cargo",status:"passed",pass:1,fail:0,provisionalCargoReceipt:{version:1,token,sha256:hash,name:`cargo-provisional-${token}-${hash.slice(0,12)}.json`}}]}),set=snapshotReceiptSetV1({version:1,token},result),terminal={version:1 as const,token,snapshotDigest:"sha256:"+"3".repeat(64),resultSha256:crypto.createHash("sha256").update(result).digest("hex"),...set};
 const heldResult=JSON.stringify({status:"passed",files:[{file:"a.rs",mode:"cargo",status:"passed",pass:1,fail:0}]}),heldTerminal={version:1,token,snapshotDigest:terminal.snapshotDigest,resultSha256:crypto.createHash("sha256").update(heldResult).digest("hex")};
 expect(admitNativeSourceEvidenceV1({request:{version:1,source:{version:1,algorithm:"sha256-path-content-v1",digest:"a".repeat(64),files:1},platform:"linux",arch:"x64"},nonce:token,file:"a.rs",before:{version:1,algorithm:"sha256-path-content-v1",digest:"a".repeat(64),files:1},after:{version:1,algorithm:"sha256-path-content-v1",digest:"a".repeat(64),files:1},actual:{platform:"linux",arch:"x64"},terminal:heldTerminal as never,result:heldResult,status:0})).toBeDefined();
 const source=(letter:string)=>({version:1 as const,algorithm:"sha256-path-content-v1" as const,digest:letter.repeat(64),files:1});
 for(const [index,row] of nativeSourceLinkVectors.cases.entries()){
  const request={version:1 as const,source:source(row.expected),platform:row.expectedPlatform as "linux",arch:row.expectedArch as "x64"};
  const input={request,nonce:token,file:"a.rs",before:source(row.before),after:source(row.after),actual:{platform:row.platform,arch:row.arch},terminal,result,status:row.status};
  let value:unknown;try{value=admitNativeSourceEvidenceV1(input);}catch{}
  expect(Boolean(value),row.id).toBe(row.valid);expect(expected[index],row.id).toBe(row.valid);if(value)expect(validator("NativeSourceEvidence")(value)).toBe(true);
 }
});


test("held selected source uses only the exact original native Cargo route",()=>{
 const calls:unknown[]=[],identity={version:1 as const,algorithm:"sha256-path-content-v1" as const,digest:"a".repeat(64),files:2},base={root:"/held",cwd:"/held",file:"a.rs",receipt:{} as never,manifest:7},route={file:"a.rs",mode:"cargo",runsOnHost:true,selection:{program:"repo",arguments:["cargo","--","test","-p","a"]}};
 const ports={route:()=>[route] as never,identity:(input:unknown)=>{calls.push(input);return identity;}};
 expect(selectedNativeSourceV1(base,ports)).toEqual(identity);expect(calls).toHaveLength(1);expect(calls[0]).toMatchObject({root:"/held",cwd:"/held",manifest:7,args:route.selection.arguments});
 for(const row of [{...route,mode:"suite"},{...route,runsOnHost:false},{...route,file:"other.rs"},{...route,selection:{...route.selection,program:"go"}}])expect(()=>selectedNativeSourceV1(base,{...ports,route:()=>[row] as never})).toThrow();
});


test("held source guard requires the same issued identity before and after the actual test",async()=>{
 const source={version:1 as const,algorithm:"sha256-path-content-v1" as const,digest:"a".repeat(64),files:1},request={version:1 as const,source,platform:"linux" as const,arch:"x64" as const};let calls=0;
 const guard=await beginHeldNativeV1({request,actual:{platform:"linux",arch:"x64"},measure:async()=>{calls++;return source;}});expect(calls).toBe(1);expect(await guard.finish()).toEqual(source);expect(calls).toBe(2);
 const drift=await beginHeldNativeV1({request,actual:{platform:"linux",arch:"x64"},measure:(()=>{let n=0;return async()=>({...source,digest:(++n===1?"a":"b").repeat(64)});})()});await expect(drift.finish()).rejects.toThrow();
 await expect(beginHeldNativeV1({request,actual:{platform:"win32",arch:"x64"},measure:async()=>source})).rejects.toThrow();
});


test("remote native worker carries only its own successful matching held terminal result",async()=>{
 const crypto=await import("node:crypto"),source={version:1 as const,algorithm:"sha256-path-content-v1" as const,digest:"a".repeat(64),files:1},nativeSource={version:1 as const,source,platform:process.platform,arch:process.arch},token="1".repeat(32),operation={id:"test-file",arguments:{json:true,paths:["a.rs"]}},begun=await workerOf({capabilities:["test"],environment:{SEMIO_SOURCE_SNAPSHOT:"stale",SEMIO_SOURCE_SNAPSHOT_RECEIPT:"stale",SEMIO_SCRIPT_PROCESS_INVOCATION:"stale",SEMIO_HOST_CAPACITY_GRANT:"keep"},nativeSign:()=>({origin:"g1-m04",signature:"A".repeat(86)})}).begin(request({operation,nativeSource}) as never,signal);
 expect(begun.kind).toBe("run");if(begun.kind!=="run")return;
 const {snapshotDueV1}=await import("../../../../📸️snapshot/🟦️.ts");expect(snapshotDueV1(["test-file"],begun.env)).toBe("root");expect(begun.env.SEMIO_SOURCE_SNAPSHOT).toBeUndefined();expect(begun.env.SEMIO_SCRIPT_PROCESS_INVOCATION).toBeUndefined();expect(begun.env.SEMIO_HOST_CAPACITY_GRANT).toBe("keep");
 const directory=begun.env.SEMIO_TEST_ARTIFACT_DIR!,result=JSON.stringify({status:"passed",files:[{file:"a.rs",mode:"cargo",status:"passed",pass:1,fail:0}]},null,2),terminal={version:1,token,snapshotDigest:"sha256:"+"b".repeat(64),resultSha256:crypto.createHash("sha256").update(result).digest("hex")},evidence={version:1,source,platform:process.platform,arch:process.arch,terminal};
 writeFileSync(begun.env.SEMIO_TEST_FILE_RESULT!,result);writeFileSync(join(directory,"snapshot-terminal-"+token+".json"),JSON.stringify(terminal));writeFileSync(join(directory,"snapshot-native-"+token+".json"),JSON.stringify(evidence));
 const streams=await begun.finish!({exitCode:0,stdout:new Uint8Array(),stderr:new Uint8Array()} as never),answer=JSON.parse(new TextDecoder().decode(streams.stdout));expect(answer.status).toBe("done");expect(answer.nativeSource).toEqual(evidence);expect(answer.result).toEqual(JSON.parse(result));expect(existsSync(directory)).toBe(false);
});


test("remote native worker fails closed and retires its directory when a terminal is absent",async()=>{
 const source={version:1,algorithm:"sha256-path-content-v1",digest:"a".repeat(64),files:1},nativeSource={version:1,source,platform:process.platform,arch:process.arch},operation={id:"test-file",arguments:{json:true,paths:["a.rs"]}},begun=await workerOf({capabilities:["test"],nativeSign:()=>({origin:"g1-m04",signature:"A".repeat(86)})}).begin(request({operation,nativeSource}) as never,signal);
 expect(begun.kind).toBe("run");if(begun.kind!=="run")return;const directory=begun.env.SEMIO_TEST_ARTIFACT_DIR!;
 const streams=await begun.finish!({exitCode:0,stdout:new Uint8Array(),stderr:new Uint8Array()} as never),answer=JSON.parse(new TextDecoder().decode(streams.stdout));expect(answer.status).toBe("failed");expect(answer.nativeSource).toBeUndefined();expect(existsSync(directory)).toBe(false);
});


test("issuer rejects absent or mismatched native evidence on a successful-looking remote result",async()=>{
 const crypto=await import("node:crypto"),source={version:1 as const,algorithm:"sha256-path-content-v1" as const,digest:"a".repeat(64),files:1},request={version:1 as const,source,platform:"linux" as const,arch:"x64" as const},token="1".repeat(32),result={status:"passed",files:[{file:"a.rs",mode:"cargo",status:"passed",pass:1,fail:0}]},terminal={version:1 as const,token,snapshotDigest:"sha256:"+"b".repeat(64),resultSha256:crypto.createHash("sha256").update(JSON.stringify(result,null,2)).digest("hex")},nativeSource={version:1 as const,source,platform:"linux" as const,arch:"x64" as const,terminal},outcome={version:1 as const,kind:"operation" as const,origin:"g1-m04",operation:"test-file",status:"done" as const,exitCode:0,seconds:1,tail:{stdout:"",stderr:""},result,nativeSource};
 expect(verifyNativeSourceOutcomeV1(request,token,"a.rs",outcome)).toEqual(nativeSource);
 for(const row of [{...outcome,nativeSource:undefined},{...outcome,exitCode:1},{...outcome,nativeSource:{...nativeSource,terminal:{...terminal,token:"2".repeat(32)}}},{...outcome,nativeSource:{...nativeSource,arch:"arm64"}},{...outcome,result:{...result,files:[{...result.files[0],file:"b.rs"}]}}])expect(()=>verifyNativeSourceOutcomeV1(request,token,"a.rs",row as never)).toThrow();
});


test("remote client checks the original action token and held native source evidence",async()=>{
 const crypto=await import("node:crypto"),{ask,memory}=fleet("1"),source={version:1 as const,algorithm:"sha256-path-content-v1" as const,digest:"a".repeat(64),files:1},nativeSource={version:1 as const,source,platform:process.platform as "linux",arch:process.arch as "x64"},result={status:"passed",files:[{file:"a.rs",mode:"cargo",status:"passed",pass:1,fail:0}]};
 let wrong=false,wrongSignature=false;
 const read=async()=>{let sent:any;for(const bytes of memory.blobs.values())try{const v=JSON.parse(new TextDecoder().decode(bytes));if(v.kind==="operation"&&v.nativeSource)sent=v;}catch{}if(!sent)throw Error("native action absent");const terminal={version:1,token:wrong?"f".repeat(32):sent.nonce,snapshotDigest:"sha256:"+"b".repeat(64),resultSha256:crypto.createHash("sha256").update(JSON.stringify(result,null,2)).digest("hex")},answer={version:1,kind:"operation",origin:"g1-m04",operation:"test-file",status:"done",exitCode:0,seconds:1,tail:{stdout:"",stderr:""},result,nativeSource:{...nativeSource,terminal},nativeSignature:"A".repeat(86)};return{directory:new Map(),files:new Map(),exitCode:0,stderr:Buffer.alloc(0),stdout:Buffer.from(JSON.stringify(answer))};};
 const input={id:"test-file",arguments:{json:true,paths:["a.rs"]},target:{kind:"worker" as const,name:"g1-m04"},platform:`${process.platform}-${process.arch}` as never,nativeSource},ports={table:new Map([["test-file",table.get("test-file")!]]),execute:async()=>({kind:"done",actionResult:{},cached:false,origin:"host-1"}),read,nativeVerify:async()=>!wrongSignature};
 expect((await ask(input,ports)).kind).toBe("done");wrong=true;expect(await ask(input,ports)).toMatchObject({kind:"fault",fault:{code:"result-identity"}});wrong=false;wrongSignature=true;expect(await ask(input,ports)).toMatchObject({kind:"fault",fault:{code:"result-identity"}});
});


test("remote client verifies the real registered worker document signature",async()=>{
 const crypto=await import("node:crypto"),identity=await import("../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"),signature=await import("../🧾️native-source/🔏️signature/🟦️.ts"),{ask,memory}=fleet("1"),issuer=temporary(),worker=temporary(),store=temporary();
 const {registration}=await identity.ensureFleetIdentityV1({root:worker,originId:"g1-m04",group:"g1"}),registrationPath=identity.fleetRegistrationPathV1(store,"g1-m04");mkdirSync(join(store,"v1","origins","g1-m04"),{recursive:true});writeFileSync(registrationPath,JSON.stringify(registration));mkdirSync(join(issuer,".cache","f"),{recursive:true});writeFileSync(join(issuer,".cache","f","machine.json"),JSON.stringify({originId:"g1-m13",groupId:"g1",storeRoot:store}));
 const source={version:1 as const,algorithm:"sha256-path-content-v1" as const,digest:"a".repeat(64),files:1},nativeSource={version:1 as const,source,platform:process.platform as "linux",arch:process.arch as "x64"},result={status:"passed",files:[{file:"a.rs",mode:"cargo",status:"passed",pass:1,fail:0}]};let corrupt=false;
 const read=async()=>{let sent:any;for(const bytes of memory.blobs.values())try{const v=JSON.parse(new TextDecoder().decode(bytes));if(v.kind==="operation"&&v.nativeSource)sent=v;}catch{}if(!sent)throw Error("native action absent");const terminal={version:1 as const,token:sent.nonce,snapshotDigest:"sha256:"+"b".repeat(64),resultSha256:crypto.createHash("sha256").update(JSON.stringify(result,null,2)).digest("hex")},evidence={...nativeSource,terminal},text=signature.nativeSourceSignatureTextV1("g1-m04","test-file",evidence),signed=identity.signFleetDocumentV1(worker,"worker",signature.NATIVE_SOURCE_SIGNATURE_LABEL_V1,text)!,answer={version:1,kind:"operation",origin:"g1-m04",operation:"test-file",status:"done",exitCode:0,seconds:1,tail:{stdout:"",stderr:""},result,nativeSource:evidence,nativeSignature:corrupt?"A".repeat(86):signed.signature};return{directory:new Map(),files:new Map(),exitCode:0,stderr:Buffer.alloc(0),stdout:Buffer.from(JSON.stringify(answer))};};
 const input={root:issuer,environment:{SEMIO_FLEET_STORE_ROOT:store},id:"test-file",arguments:{json:true,paths:["a.rs"]},target:{kind:"worker" as const,name:"g1-m04"},platform:`${process.platform}-${process.arch}` as never,nativeSource},ports={table:new Map([["test-file",table.get("test-file")!]]),execute:async()=>({kind:"done",actionResult:{},cached:false,origin:"host-1"}),read};
 expect((await ask(input,ports)).kind).toBe("done");corrupt=true;expect(await ask(input,ports)).toMatchObject({kind:"fault",fault:{code:"result-identity"}});
});

for(const language of ["en","de"] as const)test(`an action upload timeout reports the pre-execution fault in ${language}`,async()=>{
 const vector=JSON.parse(readFileSync(new URL("./upload-timeout.json",import.meta.url),"utf8"));
 const root=temporary(),output:string[]=[],progress:string[]=[],memory=new Memory();
 let started!:()=>void,executions=0,uploads=0;
 const entered=new Promise<void>(resolve=>{started=resolve;});
 const ports={registry:join(root,"request"),scratch:root,progress:(line:string)=>progress.push(line),ports:{
  replica:replica({origin:"requester"}),candidates:async()=>[{origin:vector.worker},{origin:vector.otherWorker}],
  openSession:async()=>({endpoint:"http://x",content:memory,instance:"main",token:undefined,executionToken:undefined,workspace:undefined}),
  ship:async({signal}:{signal:AbortSignal})=>{uploads++;if(uploads>1)return {declined:"unavailable",detail:"second upload"};started();return new Promise<never>((_,reject)=>signal.addEventListener("abort",()=>reject(Error("timeout")),{once:true}));},
  execute:async()=>{executions++;throw Error("unexpected execution");}
 }};
 jest.useFakeTimers();
 try{
  const result=runFleetRunCliV1(root,["run","leases","status","--on=any"],{SEMIO_LANGUAGE:language,SEMIO_FLEET_RUN_WIRE:"1"},line=>output.push(line),ports as never);
  await entered;
  jest.advanceTimersByTime(CHECKOUT_TEST_POLICY_V1.timeouts.uploadMilliseconds+1);
  expect(await result).toBe(2);
  expect(executions).toBe(0);
  expect(uploads).toBe(1);
  expect(progress).toEqual([vector.worker+": "+vector.progress[language]]);
  expect(JSON.parse(output[0]!)).toEqual({version:1,operation:vector.operation,kind:"fault",fault:vector.fault});
 }finally{jest.useRealTimers();}
});

for(const vector of JSON.parse(readFileSync(new URL("./upload-timeout.json",import.meta.url),"utf8")).stages)for(const language of ["en","de"] as const)test(`upload timeout identifies ${vector.stage} in ${language}`,async()=>{
 const root=temporary(),output:string[]=[],progress:string[]=[],memory=new Memory();let entered!:()=>void,executions=0;
 const started=new Promise<void>(resolve=>{entered=resolve;});
 const block=()=>{entered();return new Promise<never>(()=>{});};
 const content=new Proxy(memory,{get(target,key){if(key===vector.stage)return block;const value=Reflect.get(target,key);return typeof value==="function"?value.bind(target):value;}});
 const ports={registry:join(root,"request"),scratch:root,progress:(line:string)=>progress.push(line),ports:{replica:replica({origin:"requester"}),candidates:async()=>[{origin:"worker-0"}],openSession:async()=>({endpoint:"http://x",content,instance:"main",token:undefined,executionToken:undefined,workspace:undefined}),execute:async()=>{executions++;throw Error("unexpected execution");}}};
 jest.useFakeTimers();try{const result=runFleetRunCliV1(root,["run","leases","status","--on=any"],{SEMIO_LANGUAGE:language,SEMIO_FLEET_RUN_WIRE:"1"},line=>output.push(line),ports as never);await started;jest.advanceTimersByTime(CHECKOUT_TEST_POLICY_V1.timeouts.uploadMilliseconds+1);expect(await result).toBe(2);expect(executions).toBe(0);expect(progress).toEqual(["worker-0: "+vector[language]]);expect(JSON.parse(output[0]!).fault.code).toBe("upload-timeout");}finally{jest.useRealTimers();}
});

test("upload stage vectors satisfy the authored closed schema",()=>{
 const validate=new Ajv().compile(offloadSchema.definitions.UploadStage);
 const vectors=JSON.parse(readFileSync(new URL("./upload-timeout.json",import.meta.url),"utf8"));
 expect(vectors.stages.every((row:{stage:string})=>validate(row.stage))).toBe(true);
 expect(validate("other")).toBe(false);
});

test("named remote operations decline before opening a session when setup authority declines or is absent",async()=>{
 const controller=new AbortController(),named=request().target;
 const basis={root:"/checkout",memoRoot:"/checkout",environment:{},id:"tools setup",arguments:{targets:["all"]},platform:"win32-x64",target:named,budget:{seconds:60,memoryMegabytes:512},language:"en",signal:controller.signal} as const;
 let checked=0;
 const source=replica({origin:"requester",peers:async()=>{throw Error("checkout polling must not grant named authority");},namedSetup:async(identity,caller)=>{
  expect(identity).toEqual({origin:named.name,capability:"tools",platform:"win32-x64"});expect(caller).toBe(controller.signal);
  checked++;return {ready:false,detail:"fixture setup refused"};
 }});
 const openSession=async()=>{throw Error("an unready named worker must not reach submission");};
 expect(await runRemoteOperationV1({...basis,ports:{replica:source,openSession}})).toMatchObject({kind:"fault",fault:{code:"worker-checkout-unavailable"}});
 expect(checked).toBe(1);
 expect(await runRemoteOperationV1({...basis,ports:{replica:{...source,namedSetup:undefined},openSession}})).toMatchObject({kind:"fault",fault:{code:"worker-checkout-unavailable"}});
 const missing=await workerOf({replica:replica({origin:named.name,namedSetup:undefined})}).begin(request() as never,controller.signal);
 expect(missing.kind).toBe("refuse");
});

test("Cargo build, Cargo check and the type check inherit the worker's own reservation",async()=>{
 const {checkoutRunEnvironmentV1}=await import("../../🔬️checkout-test/👷️worker/🟦️.ts");
 const localReservation={SEMIO_HOST_CAPACITY_GRANT:"local-fleet-reservation",SEMIO_HOST_CAPACITY_PLAN:"local-fleet-plan"};
 const sql=new Database(":memory:");
 try{
  for(const row of cargoWorkerReservation){
   const begun=await workerOf({capabilities:["tools","cargo","typecheck"]}).begin(request({operation:{id:row.operation,arguments:row.arguments}}) as never,signal);
   expect(begun.kind,JSON.stringify(begun)).toBe("run");
   if(begun.kind!=="run")throw Error(JSON.stringify(begun));
   try{
    const independent=sql.query("select ?1 in ('cargo build', 'cargo check', 'typecheck') as inherits").get(row.operation);
    expect(independent).toEqual({inherits:Number(row.inherits)});
    expect(checkoutRunEnvironmentV1(begun,localReservation).SEMIO_HOST_CAPACITY_GRANT).toBe(row.inherits?localReservation.SEMIO_HOST_CAPACITY_GRANT:undefined);
    expect(checkoutRunEnvironmentV1(begun,undefined).SEMIO_HOST_CAPACITY_GRANT).toBeUndefined();
   }finally{begun.dispose();}
  }
 }finally{sql.close();}
});

test("the worker carries its authenticated task reservation only into light root preparation",async()=>{
 const {BUILD_HOST_CAPACITY_POLICY_V1:policy}=await import("../../../../🌡️host-capacity/🟦️.ts"),{withHostCapacityV1,newHostCapacityIdV1}=await import("../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts");
 const preparation=new URL("../../../../📸️snapshot/🪶️preparation/🟦️.ts",import.meta.url).href,capacity=new URL("../../../../🌡️host-capacity/🟦️.ts",import.meta.url).href;
 const sql=new Database(":memory:");
 try{
  for(const row of preparationGrants.cases){
   const directory=temporary(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_HOST_CAPACITY:"on",SEMIO_LANGUAGE:"en"},signal=AbortSignal.timeout(6000),
    control={signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>{}};
   const sample=async()=>({host:{version:1 as const,atMs:Date.now(),platform:process.platform as "darwin"|"linux"|"win32",cores:8,totalMegabytes:32768,availableMegabytes:29000,pressure:"normal" as const,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:20,openFilesMaximum:100000,attachedImages:null},swappedOutMegabytes:0});
   await withHostCapacityV1({directory,environment,policy,control,sample,observe:async()=>80,write:()=>{},request:{
    id:newHostCapacityIdV1(),operation:"remote-execution",label:"test worker task",priority:"lent",minimumJobs:1,preferredJobs:1,fixedMegabytes:row.megabytes,perJobMegabytes:0,cpuPerJob:1,retainReservation:true,
   }},async held=>{
    const ref=row.forged?newHostCapacityIdV1():held.id;
    const grantEnvironment=row.forged?{SEMIO_HOST_CAPACITY_GRANT:ref,SEMIO_HOST_CAPACITY_PLAN:JSON.stringify({...held.plan,id:ref})}:held.environment;
    const script=`import {snapshotPreparationGrantOfV1,snapshotPreparationChildEnvironmentV1,snapshotPreparationMegabytesV1} from ${JSON.stringify(preparation)};
import {withCommandPreparationCapacityV1} from ${JSON.stringify(capacity)};
const env=snapshotPreparationGrantOfV1(process.env);
const id=env&&await withCommandPreparationCapacityV1({label:"snapshot preparation",megabytes:snapshotPreparationMegabytesV1,environment:env,requireInherited:true,write:()=>{}},async(_signal,grant)=>grant.SEMIO_HOST_CAPACITY_GRANT);
console.log(JSON.stringify({carried:env!==undefined,reused:id===${JSON.stringify(held.id)},childClean:snapshotPreparationGrantOfV1(snapshotPreparationChildEnvironmentV1(process.env))===undefined}));`;
    const {ask}=fleet(script,{operation:row.operation,environment,reservation:{id:held.id,environment:grantEnvironment}});
    const run=await ask();
    expect(run.kind).toBe("done");
    if(run.kind!=="done")throw Error(JSON.stringify(run));
    expect(run.result.exitCode).toBe(0);
    expect(run.result.result).toEqual({carried:row.carried,reused:row.reused,childClean:true});
    const independent=sql.query("select (?1 = 'test-file') as carried, (?1 = 'test-file' and ?2 >= ?3 and not ?4) as reused").get(row.operation,row.megabytes,preparationGrants.preparationMegabytes,Number(row.forged));
    expect(independent).toEqual({carried:Number(row.carried),reused:Number(row.reused)});
    expect(readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json"))).toEqual([held.id+".json"]);
   });
  }
 }finally{sql.close();}
},15000);

/** ⛔️ The `installers` cases of the holds through a whole operation: the command of a held worker finds the refusal in its environment, and the answer is the typed fault naming the hold. */
test.skipIf(machineStateDirectoryV1()!==undefined)("an operation that reaches a held installer answers installer-held in both languages, a released worker and an unrelated failure do not",async()=>{
 const script='const held=JSON.parse(process.env.SEMIO_REMOTE_HELD_INSTALLERS??"{}").repo;console.error(process.env.UNRELATED==="1"||held===undefined?"error: unrelated failure":held);process.exit(1)';
 const [held,released]=[holdVectors.installers[0]!,holdVectors.installers[3]!];
 for(const row of [{holds:held.holds,unrelated:"0",code:"installer-held"},{holds:released.holds,unrelated:"0",code:"failed"},{holds:held.holds,unrelated:"1",code:"failed"}]){
  const root=temporary();
  mkdirSync(join(root,...holdsProtocol.file.split("/").slice(0,-1)),{recursive:true});writeFileSync(join(root,holdsProtocol.file),row.holds);
  mkdirSync(join(root,...holdsProtocol.machineFile.slice(0,-1)),{recursive:true});writeFileSync(join(root,...holdsProtocol.machineFile),holdVectors.machines.m05);
  const {ask}=fleet(script,{root,environment:{UNRELATED:row.unrelated}}),run=await ask();
  const fault=run.kind==="fault"?run.fault:run.kind==="done"?run.result.fault:undefined;
  expect(fault?.code,JSON.stringify(run)).toBe(row.code);
  if(row.code==="installer-held"){expect(fault!.en).toContain("would install repo, which the hold native forbids");expect(fault!.de).toContain("die Sperre native");}
 }
},60000);
