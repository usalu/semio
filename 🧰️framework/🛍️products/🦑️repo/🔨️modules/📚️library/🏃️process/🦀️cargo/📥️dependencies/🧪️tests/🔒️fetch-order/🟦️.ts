import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {randomBytes} from "node:crypto";
import {acquireQueuedResourceLease} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {fileURLToPath} from "node:url";
import{loadProductFunctionsSyncV1}from"../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import ts from "typescript";
import {concurrentEditV1,retryOnConcurrentEditV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};
import caseSchema from "./🧬️.json" with {type:"json"};

const source=(relative:string):ts.SourceFile=>{const path=fileURLToPath(new URL(relative,import.meta.url));return ts.createSourceFile(path,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true);};
const fn=(file:ts.SourceFile,name:string):ts.FunctionDeclaration=>{const node=file.statements.find((row):row is ts.FunctionDeclaration=>ts.isFunctionDeclaration(row)&&row.name?.text===name);if(!node)throw Error("missing "+name);return node;};
const calls=(node:ts.Node,name:string):ts.CallExpression[]=>{const out:ts.CallExpression[]=[];const visit=(child:ts.Node):void=>{if(ts.isCallExpression(child)){const callee=child.expression;if(ts.isIdentifier(callee)&&callee.text===name||ts.isPropertyAccessExpression(callee)&&callee.name.text===name)out.push(child);}ts.forEachChild(child,visit);};visit(node);return out;};

test("nested registry selection accepts only retained or issued repository source",async()=>{
 const rows=(await import("./nested-source.json")).default,db=new Database(":memory:");
 try{for(const row of rows){
  const invocation={capabilities:{}},control={signal:new AbortController().signal},scope={invocation,control,workspace:"original",root:"cut",managed:true,live:true,accepting:true,pending:new Set(),failed:false,failure:undefined,recheck:async()=>{}};
  let actual="refused";
  const own=loadProductFunctionsSyncV1(new URL("../../🟢️ready/💾️storage/🟦️.ts",import.meta.url),["withRepositoryCargoRegistryReadyV1"],{
   registrySourcesV1:{getStore:()=>scope},readNativeCallerAuthorityV1:()=>({repositoryRoot:"repository"}),requireNativeCallerCheckoutV1:()=>{},requireIssuedResourceControlInvocationV1:()=>{if(!row.authorized)throw Error("foreign");},requireIssuedResourceControlRefinementV1:()=>{},ownedSource:()=>"Cargo.toml",relative:()=>"",resolve:(value:string)=>value,isAbsolute:()=>false,sep:"/",retryOnConcurrentEditV1:(_profile:unknown,run:()=>Promise<unknown>)=>run(),withRepositoryCargoRegistryReadyOnceV1:async(options:{registrySource?:unknown})=>options.registrySource?"retained":"repository"
  }).withRepositoryCargoRegistryReadyV1 as (...args:unknown[])=>Promise<string>;
  try{actual=await own({invocation,control,workspace:row.workspace,sourceRoot:row.source,requests:[{manifest:"Cargo.toml",cwd:"cut",args:[]}],environment:{}},()=>{},()=>{},()=>{});}catch{}
  const oracle=db.query<{result:string},[string,string,number]>("SELECT CASE WHEN ?2 != 'original' THEN 'refused' WHEN ?1 = 'cut' THEN 'retained' WHEN ?1 = 'repository' AND ?3 THEN 'repository' ELSE 'refused' END AS result").get(row.source,row.workspace,Number(row.authorized))!;
  expect(actual,row.name).toBe(row.expected);expect(actual,row.name).toBe(oracle.result);
 }}finally{db.close();}
});

/** 🧪️ The exclusive registry-fetch lease ranks above the native storage mapping, so no journal-backed recheck may run while it is held. */
test("the exclusive registry fetch lease is held without any native storage recheck, which would request the lower-ranked image mapping",()=>{
 const ready=source("../../🟢️ready/💾️storage/🟦️.ts"),inputs=source("../../🟦️.ts");
 const once=fn(ready,"withRepositoryCargoRegistryReadyOnceV1"),custody=calls(once,"custody");
 expect(custody.length).toBe(1);
 const held={custodyWriter:calls(custody[0]!.arguments[0]!,"recheck").length,publish:calls(fn(ready,"publishReady"),"recheck").length,capture:calls(fn(ready,"captureReady"),"recheck").length};
 const owned=calls(fn(inputs,"withRepositoryCargoInputsOwnedV1"),"withRepositoryCargoRegistryReadyV1");
 expect(owned.length).toBe(1);
 const fetch=owned[0]!.arguments[2]!;
 expect({...held,fetch:calls(fetch,"recheck").length}).toEqual({custodyWriter:0,publish:0,capture:0,fetch:0});
});

/** 🪪️ Revalidates changed source before the single input handoff and preserves churn observed by or after the consumer. */
test("Cargo registry input is consumed once even when readiness moves afterward",async()=>{
 const db=new Database(":memory:");
 expect(new Ajv().validate(caseSchema,cases)).toBe(true);
 const oracle=db.query<{attempts:number;consumptions:number;settles:number},[string]>("SELECT 1 + (?1 = 'before') attempts, 1 consumptions, (?1 IN ('before', 'none')) settles");
 try{
  for(const row of cases){
   let attempts=0,consumptions=0;
   const churn=concurrentEditV1("generation","cargo-ready-fixture",row.change,"snapshot");
   const once=async(_options:unknown,_custody:unknown,_fetch:unknown,body:()=>Promise<string>)=>{
    attempts++;
    if(row.change==="before"&&attempts===1)throw churn;
    const result=await body();
    if(row.change==="after"&&attempts===1)throw churn;
    return result;
   };
   const retry:typeof retryOnConcurrentEditV1=(profile,body,options)=>retryOnConcurrentEditV1(profile,body,{...options,sleep:async()=>{},onRetry:()=>{}});
   const own=loadProductFunctionsSyncV1(new URL("../../🟢️ready/💾️storage/🟦️.ts",import.meta.url),["withRepositoryCargoRegistryReadyV1"],{retryOnConcurrentEditV1:retry,withRepositoryCargoRegistryReadyOnceV1:once}).withRepositoryCargoRegistryReadyV1;
   const effect=own({control:{signal:new AbortController().signal}},()=>{},()=>{},async()=>{
    consumptions++;
    if(row.change==="during")throw churn;
    return "published";
   });
   if(row.settles)expect(await effect,row.change).toBe("published");else await expect(effect,row.change).rejects.toBe(churn);
   expect<unknown>({attempts,consumptions,settles:Number(row.settles)},row.change).toEqual(oracle.get(row.change));
   expect({attempts,consumptions},row.change).toEqual({attempts:row.attempts,consumptions:row.consumptions});
  }
 }finally{db.close();}
});


/** 🪶️ A lock resolution takes the registry as a shared cohort reader only, offline or online, and enters the compiler writer after it and leaves it before. */
test("the lock resolution holds the registry shared, never exclusive, around the compiler writer",async()=>{
 for(const args of [["fetch","--locked","--offline"],["fetch","--locked"]]){
  const trace:string[]=[],taken:Record<string,unknown>[]=[];
  const own=loadProductFunctionsSyncV1(new URL("../../🟦️.ts",import.meta.url),["withRepositoryCargoResolutionOwnedV1"],{
   admitRepositoryCargoInputsV1:async()=>({requests:[{args}],leaseOptions:{directory:"leases",resource:"cargo:registry:/home"}}),
   acquireQueuedResourceLease:async(options:Record<string,unknown>)=>{taken.push(options);trace.push(String(options.resource)+" "+String(options.mode));return{release:()=>{trace.push(String(options.resource)+" release");}};},
   withCompilerWorkspaceSharedWriteV1:async(_storage:unknown,_directory:string,_control:unknown,run:()=>Promise<unknown>)=>{trace.push("writer");try{return await run();}finally{trace.push("writer release");}},
   randomBytes:(size:number)=>Buffer.alloc(size)
  }).withRepositoryCargoResolutionOwnedV1 as (...values:unknown[])=>Promise<unknown>;
  expect(await own({storage:{recheck:async()=>{}},control:{}},{selections:[]},async()=>{trace.push("body");return"done";}),args.join(" ")).toBe("done");
  expect(trace,args.join(" ")).toEqual(["cargo:registry:/home shared","writer","body","writer release","cargo:registry:/home release"]);
  expect(taken[0]!.sharedCohort,args.join(" ")).toBe(true);
 }
});

/** ⏳️ Regression: a build or test that holds the registry as a reader for its whole run (a 42 minute `cargo test` did) never blocks a concurrent resolution, offline or online,. */
test("a long-running registry reader does not block a concurrent online or offline lock resolution",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"reg-")),resource="cargo:registry:/home",signal=new AbortController().signal;
 const reader=await acquireQueuedResourceLease({directory,resource,mode:"shared",sharedCohort:true,owner:"long-build",signal});
 try{
  for(const args of [["fetch","--locked","--offline"],["fetch","--locked"]]){
   const own=loadProductFunctionsSyncV1(new URL("../../🟦️.ts",import.meta.url),["withRepositoryCargoResolutionOwnedV1"],{
    admitRepositoryCargoInputsV1:async()=>({requests:[{args}],leaseOptions:{directory,resource,signal,control:undefined}}),
    acquireQueuedResourceLease,
    withCompilerWorkspaceSharedWriteV1:async(_storage:unknown,_directory:string,_control:unknown,run:()=>Promise<unknown>)=>run(),
    randomBytes
   }).withRepositoryCargoResolutionOwnedV1 as (...values:unknown[])=>Promise<unknown>;
   const started=Date.now();
   expect(await Promise.race([own({storage:{recheck:async()=>{}},control:{}},{selections:[]},async()=>"resolved"),new Promise(done=>setTimeout(()=>done("blocked"),5000))]),args.join(" ")).toBe("resolved");
   expect(Date.now()-started).toBeLessThan(5000);
  }
 }finally{reader.release();rmSync(directory,{recursive:true,force:true});}
});


test("fetch recovery re-enters released custody only for the authenticated child",async()=>{
 const {withCargoFetchWardenRecoveryV1,offlineCargoFetchFailureV1}=await import("../../🛡️warden/🟦️.ts"),fixture=(await import("./🛡️warden.json")).default,fixtureSchema=(await import("./🛡️warden.schema.json")).default,db=new Database(":memory:");expect(new Ajv().validate(fixtureSchema,fixture)).toBe(true);
 try{for(const row of fixture){const controller=new AbortController(),failure=Error("cargo output"),source=Error("source changed"),cancel=Error("cancelled");let attempts=0,reads=0,held=false,error:unknown;
 try{await withCargoFetchWardenRecoveryV1(async capture=>{expect(held).toBe(false);attempts++;held=true;try{if(row.kind==="danger"&&attempts>1)return;capture(failure,42,row.kind==="exit"?null:"SIGTERM");if(row.kind==="source")throw source;if(row.kind==="cancel"){controller.abort(cancel);throw failure;}throw failure;}finally{held=false;}},{signal:controller.signal,report:()=>{},directory:".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/warden-test-absent",read:(pid,now)=>{reads++;return row.kind==="sigterm"?null:{version:1,pid:row.kind==="unrelated"?pid+1:pid,start:"test",kind:"cargo",owner:"",command:"cargo fetch",megabytes:1,atMs:row.kind==="stale"?0:now,reason:row.kind==="cap"?"cap":"danger",ancestors:[]};}});}catch(e){error=e;}
 const oracle=db.query("SELECT 1+(?=\x27danger\x27) attempts").get(row.kind) as {attempts:number};expect(attempts).toBe(row.attempts);expect(attempts).toBe(oracle.attempts);expect(reads).toBe(row.reads);expect(held).toBe(false);if(row.kind==="cap"){expect((error as Error).cause).toBe(failure);expect((error as Error).message).toContain(failure.message);expect(offlineCargoFetchFailureV1(error,failure,true)).toBe(error);expect((error as Error).cause).toBe(failure);expect((error as Error).message).toContain("Original offline");}else expect(error).toBe(row.kind==="danger"?undefined:row.kind==="source"?source:row.kind==="cancel"?cancel:failure);
 }}finally{db.close();}
});


test("owned capture reports the spawned child and actual failed terminal without losing diagnostics",async()=>{
 const {captureOwnedCommandV1}=await import("../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts");let pid:number|undefined,terminal:Readonly<{status:number|null;signal:string|null}>|undefined,failed:unknown;
 try{await captureOwnedCommandV1(process.execPath,["-e","process.stderr.write(\"owned detail\");process.exit(7)"],process.cwd(),{onSpawn:child=>{pid=child;},onOutcome:value=>{terminal=value;}});}catch(error){failed=error;}
 expect(pid).toBeGreaterThan(0);expect(terminal).toMatchObject({status:7,signal:null});expect((failed as Error).message).toContain("owned detail");
});


test("offline fetch diagnostics are applied after recovery only to the same failed child",async()=>{
 const {offlineCargoFetchFailureV1}=await import("../../🛡️warden/🟦️.ts"),failure=Error("original fetch"),other=Error("source drift");
 expect(offlineCargoFetchFailureV1(failure,failure,false)).toBe(failure);expect(offlineCargoFetchFailureV1(other,failure,true)).toBe(other);const wrapped=offlineCargoFetchFailureV1(failure,failure,true) as Error;expect(wrapped.cause).toBe(failure);expect(wrapped.message).toContain("Original offline Cargo dependency acquisition refused: original fetch");
});

test("admitted offline lock resolutions use the existing bounded publication writer", async () => {
  const cases = (await import("./writer-headroom.json")).default;
  const schema = (await import("./writer-headroom.schema.json")).default;
  const {cargoOfflineLockCommandV1} = await import("../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts");
  expect(new Ajv().validate(schema, cases)).toBe(true);
  for (const row of cases) {
    const trace: string[] = [];
    const resolution = loadProductFunctionsSyncV1(new URL("../../🟦️.ts", import.meta.url), ["withRepositoryCargoResolutionOwnedV1"], {
      admitRepositoryCargoInputsV1: async () => ({leaseOptions: {directory: "leases"}}),
      acquireQueuedResourceLease: async () => ({release: () => { trace.push("registry released"); }}),
      withCompilerWorkspaceSharedWriteV1: async (_storage: unknown, _directory: string, _control: unknown, run: () => Promise<unknown>, writer = "compiler") => {
        trace.push(writer);
        return run();
      },
      cargoOfflineLockCommandV1,
      randomBytes
    }).withRepositoryCargoResolutionOwnedV1 as (...values: unknown[]) => Promise<unknown>;
    const selections = row.commands.map(arguments_ => ({arguments: arguments_}));
    await resolution({storage: {recheck: async () => {}}, control: {}}, {selections}, async () => { trace.push("resolution"); });
    expect(trace, row.name).toEqual([row.writer, "resolution", "registry released"]);
  }
});

/** 🌐️ Regression (`no matching package named parry3d`): only the network grant decides whether the registry may be fetched; the `--offline` of the child merely makes the registry ensure run before it, so a missing locked crate is fetched online instead of being refused. */
test("the registry is ensured before an offline child and its network grant is the grant alone",async()=>{
 const rows=[
  {name:"offline child without grant",network:false,args:["test","--offline"],ensured:true},
  {name:"frozen child without grant",network:false,args:["build","--frozen"],ensured:true},
  {name:"online child without grant",network:false,args:["build"],ensured:false},
  {name:"granted offline",network:true,args:["build"],ensured:true}
 ];
 for(const row of rows){
  const trace:string[]=[],environments:unknown[]=[];
  const ensure=loadProductFunctionsSyncV1(new URL("../../🟦️.ts",import.meta.url),["ensureRepositoryCargoLocksV1"],{
   snapshotSourceV1:()=>false,
   ensureRepositoryCargoLockV1:async(request:{environment:unknown;force:boolean})=>{trace.push("lock "+request.force);environments.push(request.environment);return"current";},
   ensureRepositoryCargoRegistryV1:async(request:{environment:{CARGO_NET_OFFLINE:string}})=>{trace.push("registry offline="+request.environment.CARGO_NET_OFFLINE);return 0;},
   profilePhaseV1:(_name:string,run:()=>Promise<unknown>)=>run()
  }).ensureRepositoryCargoLocksV1 as (...values:unknown[])=>Promise<void>;
  const environment={CARGO_HOME:"/home",CARGO_NET_OFFLINE:String(row.network)};
  await ensure({workspace:"/w",control:{},args:row.args,network:{offline:row.network}},{requests:[{manifest:"/w/Cargo.toml",cwd:"/w",args:["fetch","--locked"]}],environment});
  expect(trace,row.name).toEqual(["lock false",...row.ensured?["registry offline="+row.network]:[]]);
 }
});

test("registry receipt recheck refuses a lapsed, foreign, uncovered or unproved reader",async()=>{
 const cases=(await import("./registry-recheck.json")).default,schema=(await import("./registry-recheck.schema.json")).default,db=new Database(":memory:");
 expect(new Ajv().validate(schema,cases)).toBe(true);
 try{for(const row of cases){
  const control={},storage={recheck:async()=>{}},options={workspace:"/w",storage,home:"/home",control,requests:[{manifest:"/w/Cargo.toml",cwd:"/w",args:[]}]};
  const scope={options,selections:new Set(["covered"]),live:row.live,accepting:true,pending:new Set(),failed:false,failure:undefined,proof:row.receipt==="none"?undefined:async()=>row.holds};
  const own=loadProductFunctionsSyncV1(new URL("../../🟢️ready/💾️storage/🟦️.ts",import.meta.url),["registryReadOperationV1","recheckRepositoryCargoRegistryReadyV1"],{
   registryReadersV1:{getStore:()=>scope},requireIssuedResourceControlRefinementV1:()=>{if(!row.authorized)throw Error("foreign");},registryRefusalV1:()=>!row.live?"ended":!row.covered?"uncovered":undefined,withIssuedResourceOperationV1:async(_control:unknown,run:()=>Promise<unknown>)=>run(),checkResourceLeaseControl:()=>{},cargoInputsMovedV1:()=>Error("changed")
  }).recheckRepositoryCargoRegistryReadyV1 as (options:unknown)=>Promise<void>;
  let accepted=true;try{await own(options);}catch{accepted=false;}
  const oracle=db.query<{accept:number},[number,number,number,string,number]>("SELECT ?1 AND ?2 AND ?3 AND ?4 != 'none' AND ?5 AS accept").get(Number(row.live),Number(row.authorized),Number(row.covered),row.receipt,Number(row.holds))!;
  expect(accepted).toBe(row.accept);expect(Number(accepted)).toBe(oracle.accept);
 }}finally{db.close();}
});
