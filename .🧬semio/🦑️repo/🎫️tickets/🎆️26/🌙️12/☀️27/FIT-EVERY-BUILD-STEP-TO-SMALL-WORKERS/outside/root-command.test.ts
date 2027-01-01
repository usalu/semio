/** 🚪️ Contract: a root command (`repo ./📜️script.ts dev playground ...`) holds a grant of the machine-wide gate, labelled with the command, for its whole life and gives it back when the body ends or fails, so the cargo and tool children below it are not a tree without a grant; a command that already runs under a grant, or a host with the gate off, asks for nothing.
 * @see ../../🟦️.ts `withRootCommandCapacityV1` */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readHostCapacityPolicyV1,readHostEstimateStoreV1,type HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import buildPolicy from "../../../🔣️policy.json" with {type:"json"};
import {createGrantGrowthPortV1,withLazyRootCommandCapacityV1,withRootCommandCapacityV1} from "../../🟦️.ts";
import "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🔼️upgrade/🟦️.ts";
import {manualHostScheduleV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⏱️manual-schedule/🟦️.ts";
import {residentBuildReservationV1,residentRootPhaseLearningV1} from "../../🛰️resident-servers/🟦️.ts";
import admissionCases from "./🦺️admission.json" with {type:"json"};
import phaseLearning from "./🔣️phase-learning.json" with {type:"json"};
import {Database} from "bun:sqlite";

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"rootcmd-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
/** 🏠️ What every environment of this file carries: a registry of agent sessions of its own, so no case writes into the one of the person who runs it. */
const own=Object.freeze({SEMIO_AGENT_SESSION_DIRECTORY:join(fresh(),"sessions"),LANG:"en_US.UTF-8"});
const policy=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
const host=(availableMegabytes:number):HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:100,openFilesMaximum:245760,attachedImages:null});
const grants=(directory:string)=>{try{return readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json")).map(name=>JSON.parse(readFileSync(join(directory,"grants",name),"utf8")));}catch{return[];}};

const manual=manualHostScheduleV1;
const drive=async<T>(promise:Promise<T>,step:()=>void,steps=5000):Promise<T>=>{
 let done=false,value:T|undefined,failure:unknown;
 promise.then(result=>{done=true;value=result;},error=>{done=true;failure=error;});
 for(let turn=0;turn<steps&&!done;turn++){step();await new Promise<void>(next=>setImmediate(next));}
 if(!done)throw Error(`not settled after ${steps} steps`);
 if(failure!==undefined)throw failure;
 return value as T;
};

test("build resident roots authenticate growth and release all bookings",async()=>{
 for(const args of [["dev","playground","gis3d"],["dev","hub"]]){
  const directory=fresh(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,...own},sample=async()=>({host:host(9000),swappedOutMegabytes:0}),clock=manual();let started=false;
  await withRootCommandCapacityV1("root:"+args.join(" "),async(_initial,pending)=>{
   started=true;const admitted=await pending,child:NodeJS.ProcessEnv={...environment,...admitted,SEMIO_HOST_CAPACITY_PHASE_MARKS:"off"},parent=grants(directory)[0];
   expect(parent).toMatchObject({id:child.SEMIO_HOST_CAPACITY_GRANT,retainReservation:true});expect(parent.rebuildScope).toBeTruthy();
   const ask={unit:"compiler",extraMegabytes:256,signal:new AbortController().signal,waitMilliseconds:5000,write:()=>{}};
   const forged=createGrantGrowthPortV1({environment:{...child,SEMIO_HOST_CAPACITY_PLAN:undefined},directory,policy,sample,schedule:clock.schedule});expect((await drive(forged.acquire(ask),clock.step)).granted).toBe(false);
   const answer=await drive(createGrantGrowthPortV1({environment:child,directory,policy,sample,schedule:clock.schedule}).acquire(ask),clock.step);expect(answer.granted).toBe(true);
   try{expect(grants(directory)).toHaveLength(2);expect(grants(directory).find(row=>row.id===parent.id).rebuildBookedAtMs).toBeNumber();}finally{if(answer.granted)answer.release();}
   for(let turn=0;turn<5000&&grants(directory).length!==1;turn++){clock.step();await new Promise<void>(next=>setImmediate(next));}
   expect(grants(directory)).toHaveLength(1);
  },{environment,directory,policy,sample,schedule:clock.schedule,write:()=>undefined,background:true,retainReservation:residentBuildReservationV1(args)});
  expect(started).toBe(true);expect(grants(directory)).toEqual([]);
 }
 for(const args of [["dev","mcp","stdio"],["dev","storybook"],["os","run","--watch"],["dev","hubris"]])expect(residentBuildReservationV1(args)).toBe(false);
},20000);

test("the command holds a labelled grant of this process while its body runs and releases it after, also when the body fails",async()=>{
 const directory=fresh(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,...own} as NodeJS.ProcessEnv,sample=async()=>({host:host(9000),swappedOutMegabytes:0});
 let inside:{label?:string;pid:number;operation:string}[]=[];
 await withRootCommandCapacityV1("root:dev playground gis3d",async()=>{inside=grants(directory).map(row=>({label:row.label,pid:row.pid,operation:row.operation}));},{environment,directory,policy,write:()=>undefined,sample});
 expect(inside.length).toBe(1);expect(inside[0]!.pid).toBe(process.pid);expect(inside[0]!.operation).toBe("command");
 expect(grants(directory).length).toBe(0);
 await expect(withRootCommandCapacityV1("root:dev x",async()=>{throw new Error("body failed");},{environment,directory,policy,write:()=>undefined,sample})).rejects.toThrow("body failed");
 expect(grants(directory).length).toBe(0);
});

test("a command under a grant of its own and a host with the gate off ask for nothing",async()=>{
 const directory=fresh(),sample=async()=>({host:host(9000),swappedOutMegabytes:0});
 for(const environment of [{SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_HOST_CAPACITY_GRANT:"AbCdEfGh12345678",...own},{SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_HOST_CAPACITY:"off",...own}] as NodeJS.ProcessEnv[]){
  let inside=-1;
  await withRootCommandCapacityV1("root:dev playground",async()=>{inside=grants(directory).length;},{environment,directory,policy,write:()=>undefined,sample});
  expect(inside).toBe(0);
 }
});

for(const row of admissionCases)test(`foreground admission ${row.admission}`,async()=>{
 const scratch=fresh(),directory=join(scratch,"capacity");
 if(row.admission==="store-unavailable")writeFileSync(directory,"");
 const environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,...own};
 const controller=new AbortController(),queued=row.admission==="queued-cancelled";
 if(row.admission==="cancelled")controller.abort();
 const sample=async()=>({host:host(queued?buildPolicy.hostCapacity.lightLane.maximumRequestMegabytes:9000),swappedOutMegabytes:0});
 let began=false,waited=false;
 const write=(line:string)=>{if(queued&&line.includes("waiting")){waited=true;controller.abort();}};
 const run=withRootCommandCapacityV1("root:foreground",async()=>{began=true;},{environment,directory,policy,signal:controller.signal,write,sample,...queued?{megabytes:buildPolicy.hostCapacity.lightLane.maximumRequestMegabytes+1}:{}});
 if(row.runs)await run;
 else if(controller.signal.aborted||queued)await expect(run).rejects.toMatchObject({code:"cancelled",key:"capacity.root-wait-cancelled"});
 else await expect(run).rejects.toBeInstanceOf(Error);
 expect(began).toBe(row.runs);
 expect(waited).toBe(queued);
 expect(grants(directory)).toEqual([]);
});

test("the admitted root grant reaches invocation descendants and retires with its ledger row",async()=>{
 const directory=fresh(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,...own},sample=async()=>({host:host(9000),swappedOutMegabytes:0});
 let id="";
 await withRootCommandCapacityV1("root:dev playground",async admitted=>{
  const {createScriptProcessEnvelope,readScriptPolicy,withScriptProcessEnvelope,withScriptInvocationCapacityV1,scriptInvocationEnvironment}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
  await withScriptProcessEnvelope(createScriptProcessEnvelope(readScriptPolicy({version:1,owner:"root-capacity-test",maximumElapsedMilliseconds:0}),{},Date.now()),invocation=>withScriptInvocationCapacityV1(invocation,admitted,async()=>{
   const child=scriptInvocationEnvironment(invocation,{...environment,SEMIO_HOST_CAPACITY_GRANT:"stale",SEMIO_HOST_CAPACITY_PLAN:undefined});id=child.SEMIO_HOST_CAPACITY_GRANT!;
   expect(id).toBe(admitted.SEMIO_HOST_CAPACITY_GRANT);expect(child.SEMIO_HOST_CAPACITY_PLAN).toBe(admitted.SEMIO_HOST_CAPACITY_PLAN);
   expect(id).toBeTruthy();expect(child.SEMIO_HOST_CAPACITY_DIRECTORY).toBe(directory);expect(grants(directory).map(row=>row.id)).toContain(id);
   const {parentCompilerMemoryAllowanceBytesV1}=await import("../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts");expect(parentCompilerMemoryAllowanceBytesV1(child)).toBe(grants(directory).find(row=>row.id===id).reservedMegabytes*1048576);
  }));
 },{environment,directory,policy,write:()=>undefined,sample});
 expect(id).toBeTruthy();expect(grants(directory)).toEqual([]);
});

test("capacity projection stays within the issued invocation lineage",async()=>{
 const {createScriptProcessEnvelope,readScriptPolicy,withScriptProcessEnvelope,withScriptInvocationCapacityV1,withScriptInvocationSignalV1,scriptInvocationEnvironment}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 const envelope=(owner:string)=>createScriptProcessEnvelope(readScriptPolicy({version:1,owner,maximumElapsedMilliseconds:0}),{},Date.now());
 let release!:()=>void,ready!:(invocation:any)=>void;const held=new Promise<void>(resolve=>{release=resolve;}),started=new Promise<any>(resolve=>{ready=resolve;});
 const other=withScriptProcessEnvelope(envelope("capacity-other"),async invocation=>{ready(invocation);await held;});
 const unrelated=await started;
 try{await withScriptProcessEnvelope(envelope("capacity-owner"),invocation=>withScriptInvocationCapacityV1(invocation,{SEMIO_HOST_CAPACITY_GRANT:"issued-grant",SEMIO_HOST_CAPACITY_PLAN:"issued-plan"},async()=>{
  expect(scriptInvocationEnvironment(unrelated,{}).SEMIO_HOST_CAPACITY_GRANT).toBeUndefined();
  expect(scriptInvocationEnvironment(invocation,{SEMIO_HOST_CAPACITY_GRANT:"stale"}).SEMIO_HOST_CAPACITY_GRANT).toBe("issued-grant");
  await withScriptInvocationSignalV1(invocation,new AbortController().signal,async child=>{expect(scriptInvocationEnvironment(child,{}).SEMIO_HOST_CAPACITY_GRANT).toBe("issued-grant");});
 }));}finally{release();await other;}
});

test("background work waits for its root grant without delaying dispatch",async()=>{
 const directory=fresh(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,...own};let release!:()=>void,started=false,entered=false;const gate=new Promise<void>(resolve=>{release=resolve;});
 const sample=async()=>{await gate;return {host:host(9000),swappedOutMegabytes:0};};
 const {createScriptProcessEnvelope,readScriptPolicy,withScriptProcessEnvelope,withScriptInvocationCapacityV1,withScriptInvocationCapacityReadyV1,scriptInvocationEnvironment}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 const run=withRootCommandCapacityV1("root:dev playground",async(admitted,pending)=>{started=true;await withScriptProcessEnvelope(createScriptProcessEnvelope(readScriptPolicy({version:1,owner:"background-capacity",maximumElapsedMilliseconds:0}),{},Date.now()),invocation=>withScriptInvocationCapacityV1(invocation,admitted,()=>withScriptInvocationCapacityReadyV1(invocation,async()=>{entered=true;const child=scriptInvocationEnvironment(invocation,environment);expect(grants(directory).map(row=>row.id)).toContain(child.SEMIO_HOST_CAPACITY_GRANT);}),pending));},{environment,directory,policy,write:()=>undefined,sample,background:true});
 await Promise.resolve();expect(started).toBe(true);expect(entered).toBe(false);release();await run;expect(entered).toBe(true);expect(grants(directory)).toEqual([]);
});

test("lazy playground root admits an independently funded stage before requesting its own grant",async()=>{
 const directory=fresh(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,...own},sample=async()=>({host:host(9000),swappedOutMegabytes:0});let samples=0;
 const {createScriptProcessEnvelope,readScriptPolicy,withScriptProcessEnvelope,withScriptInvocationCapacityV1,withScriptInvocationCapacityReadyV1,scriptInvocationEnvironment}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 await withLazyRootCommandCapacityV1("root:dev playground",(admitted,pending)=>withScriptProcessEnvelope(createScriptProcessEnvelope(readScriptPolicy({version:1,owner:"lazy-capacity",maximumElapsedMilliseconds:0}),{},Date.now()),invocation=>withScriptInvocationCapacityV1(invocation,admitted,async()=>{
  expect(samples).toBe(0);expect(grants(directory)).toEqual([]);
  await withRootCommandCapacityV1("stage:generated",async()=>{expect(grants(directory).map(row=>row.label)).toEqual(["stage:generated"]);},{environment,directory,policy,megabytes:512,write:()=>undefined,sample});
  expect(samples).toBe(0);expect(grants(directory)).toEqual([]);
  await Promise.all([withScriptInvocationCapacityReadyV1(invocation,async()=>{expect(scriptInvocationEnvironment(invocation,environment).SEMIO_HOST_CAPACITY_GRANT).toBeTruthy();}),withScriptInvocationCapacityReadyV1(invocation,async()=>undefined)]);
  expect(grants(directory).map(row=>row.label)).toEqual(["root:dev playground"]);
 },pending)),{environment,directory,policy,megabytes:1024,write:()=>undefined,sample:async()=>{samples++;return sample();}});
 expect(samples).toBeGreaterThan(0);expect(grants(directory)).toEqual([]);
});

test("an unused lazy root never reserves capacity",async()=>{
 let samples=0;await withLazyRootCommandCapacityV1("root:dev playground",async()=>undefined,{sample:async()=>{samples++;return {host:host(9000),swappedOutMegabytes:0};}});expect(samples).toBe(0);
});

test("completed admitted playground phase records its observed peak separately; failure teaches nothing",async()=>{
 const directory=fresh(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,...own},learn=residentRootPhaseLearningV1(["dev","playground","layout","react","prototype"],policy,1024,environment),peak=phaseLearning.observedMegabytes,options={environment,directory,policy,megabytes:1024,write:()=>undefined,sample:async()=>({host:host(9000),swappedOutMegabytes:0}),observe:async()=>peak,learn};
 const run=async(fail:boolean)=>withLazyRootCommandCapacityV1("root:dev playground",async(_environment,pending)=>{await pending();for(let i=0;i<200&&grants(directory)[0]?.observedMegabytes!==peak;i++)await Bun.sleep(10);expect(grants(directory)[0]?.observedMegabytes).toBe(peak);if(fail)throw Error("cancelled phase");},options);
 const db=new Database(":memory:"),key="dev-playground-layout:post-admission-v1";try{for(const [index,row] of phaseLearning.outcomes.entries()){if(row.completed)await run(false);else await expect(run(true)).rejects.toThrow("cancelled phase");const store=readHostEstimateStoreV1(directory);expect(store.classes[key]?.samples.map(sample=>sample.peakMegabytes)).toEqual(Array(row.samples).fill(peak));expect(store.classes["dev-playground-layout"]).toBeUndefined();const oracle=db.query<{n:number},[string,number]>("select count(*) n from json_each(?1) where key<=?2 and json_extract(value,'$.completed')=1").get(JSON.stringify(phaseLearning.outcomes),index);expect(oracle?.n).toBe(row.samples);}}finally{db.close();}
});

test("background dispatch retains an inherited admitted grant",async()=>{
 const environment={SEMIO_HOST_CAPACITY_GRANT:"AbCdEfGh12345678",SEMIO_HOST_CAPACITY_PLAN:"inherited",...own};
 await withRootCommandCapacityV1("root:dev playground",async(_initial,pending)=>{expect((await pending).SEMIO_HOST_CAPACITY_GRANT).toBe(environment.SEMIO_HOST_CAPACITY_GRANT);},{environment,policy,background:true,write:()=>undefined});
});

test("resident admission wait observes invocation cancellation",async()=>{
 const {createScriptProcessEnvelope,readScriptPolicy,withScriptProcessEnvelope,withScriptInvocationCapacityV1,withScriptInvocationCapacityReadyV1,withHandledScriptInvocationSignalV1}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 const controller=new AbortController(),reason=Error("cancel admission"),pending=new Promise<Readonly<Record<string,string>>>(()=>{});let began=false;
 await withScriptProcessEnvelope(createScriptProcessEnvelope(readScriptPolicy({version:1,owner:"capacity-cancel",maximumElapsedMilliseconds:0}),{},Date.now()),invocation=>withHandledScriptInvocationSignalV1(invocation,controller.signal,async child=>{
  const work=withScriptInvocationCapacityV1(child,{},()=>withScriptInvocationCapacityReadyV1(child,async()=>{began=true;}),pending);controller.abort(reason);await expect(work).rejects.toBe(reason);
 }));expect(began).toBe(false);
});

test("background work proceeds when the gate is disabled",async()=>{
 const environment={SEMIO_HOST_CAPACITY:"off",...own};let began=false;
 await withRootCommandCapacityV1("root:dev playground",async(_initial,pending)=>{expect(await pending).toEqual({});began=true;},{environment,policy,background:true,write:()=>undefined});expect(began).toBe(true);
});

test("managed artifact producer captures the live resident grant after admission",async()=>{
 const ts=(await import("typescript")).default,source=readFileSync(new URL("../../../../⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts",import.meta.url),"utf8"),syntax=ts.createSourceFile("artifact.ts",source,ts.ScriptTarget.Latest,true),declaration=syntax.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="buildRepositoryCargoArtifacts");if(!declaration)throw Error("Actual artifact producer required");
 const {createScriptProcessEnvelope,readScriptPolicy,withScriptProcessEnvelope,withScriptInvocationCapacityV1,withScriptInvocationCapacityReadyV1,scriptInvocationEnvironment}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 const directory=fresh(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,...own};let release!:()=>void,started=false,captured:Record<string,string|undefined>|undefined,produced=false;const gate=new Promise<void>(resolve=>{release=resolve;});
 const bindings={withScriptInvocationCapacityReadyV1,readNativeCallerAuthorityV1:()=>({original:{buildMode:"prototype"}}),scriptInvocationEnvironment,resolveLanguageV1:(_languages:unknown,_args:unknown,env:Record<string,string|undefined>)=>{captured=env;expect(grants(directory).map(row=>row.id)).toContain(env.SEMIO_HOST_CAPACITY_GRANT);return{language:"en"};},CATALOG_LANGUAGES_V1:["en"],retryArtifactCompilerFullV1:(run:()=>Promise<void>)=>run(),withRepositoryCargoArtifactPlanV1:async(_manifest:unknown,_args:unknown,_root:unknown,_options:unknown,_purpose:unknown,body:(plan:{produce:()=>Promise<void>})=>Promise<void>)=>body({produce:async()=>{produced=true;}})};
 const code=ts.transpileModule(declaration.getText(syntax).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,build=new Function(...Object.keys(bindings),code+";return buildRepositoryCargoArtifacts;")(...Object.values(bindings));
 const run=withRootCommandCapacityV1("root:dev playground",async(admitted,pending)=>{started=true;await withScriptProcessEnvelope(createScriptProcessEnvelope(readScriptPolicy({version:1,owner:"artifact-capacity",maximumElapsedMilliseconds:0}),{},Date.now()),invocation=>withScriptInvocationCapacityV1(invocation,admitted,()=>build("manifest",[],"root",{invocation,environment,control:{}}),pending));},{environment,directory,policy,background:true,write:()=>undefined,sample:async()=>{await gate;return {host:host(9000),swappedOutMegabytes:0};}});
 await Promise.resolve();expect(started).toBe(true);expect(captured).toBeUndefined();expect(produced).toBe(false);release();await run;expect(produced).toBe(true);expect(captured?.SEMIO_HOST_CAPACITY_GRANT).toBeTruthy();expect(grants(directory)).toEqual([]);
});


test("root owner observations use the real tree unless explicitly injected",async()=>{
 const cases=JSON.parse(readFileSync(new URL("./🔣️observation.json",import.meta.url),"utf8")) as {mode:string;minimumMegabytes?:number;megabytes?:number}[];
 for(const row of cases){
  const directory=fresh(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,...own},sample=async()=>({host:host(9000),swappedOutMegabytes:0});
  await withRootCommandCapacityV1("root:dev hub",async()=>{
   let observed:number|null=null;
   for(let i=0;i<200;i++){observed=grants(directory)[0]?.observedMegabytes??null;if(observed!==null)break;await Bun.sleep(10);}
   if(row.mode==="default")expect(observed).toBeGreaterThanOrEqual(row.minimumMegabytes!);
   else expect(observed).toBe(row.megabytes!);
  },{environment,directory,policy,sample,retainReservation:true,write:()=>undefined,...row.mode==="injected"?{observe:async()=>row.megabytes!}:{}});
 }
},15000);


test("the root reservation delegates its default observer to the gate",async()=>{
 const ts=(await import("typescript")).default,source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),syntax=ts.createSourceFile("capacity.ts",source,ts.ScriptTarget.Latest,true),declaration=syntax.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="reserveRootCommandCapacityV1");
 if(!declaration)throw Error("Root reservation required");
 let call:import("typescript").CallExpression|undefined;
 const visit=(node:import("typescript").Node)=>{if(ts.isCallExpression(node)&&node.expression.getText(syntax)==="withHostCapacityV1")call=node;ts.forEachChild(node,visit);};visit(declaration);
 const options=call?.arguments[0];if(!options||!ts.isObjectLiteralExpression(options))throw Error("Gate options required");
 expect(options.properties.some(node=>ts.isPropertyAssignment(node)&&node.name.getText(syntax)==="observe")).toBe(false);
 expect(options.properties.some(node=>ts.isSpreadAssignment(node)&&node.expression.getText(syntax)==="input")).toBe(true);
});

test("a service root command books its build, marks itself serving, takes the build memory back for a rebuild and gives it all back at the end",async()=>{
 const directory=fresh(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,...own},sample=async()=>({host:host(9000),swappedOutMegabytes:0});
 await withRootCommandCapacityV1("graph-service",async(_initial,pending,service)=>{
  await pending;const row=()=>{const base=grants(directory)[0];let ladder={};try{ladder=JSON.parse(readFileSync(join(directory,"grants",base.id+".ladder"),"utf8"));}catch{}return{...base,...ladder};};
  expect(row()).toMatchObject({operation:"interactive-service",retainReservation:true});expect(row().servingSinceMs).toBeUndefined();
  expect(await service.serve()).toBe(true);expect(row().servingSinceMs).toBeNumber();
  expect(await service.serve()).toBe(false);
  expect(await service.rebuild()).toBe(true);expect(row().servingSinceMs).toBeUndefined();
  expect(await service.rebuild()).toBe(false);
  expect(await service.serve()).toBe(true);
 },{environment:environment as NodeJS.ProcessEnv,directory,policy,sample,service:true,megabytes:1500});
 expect(grants(directory)).toHaveLength(0);
},60000);





test("resident service owns its root capacity request instead of its retired launcher", async () => {
 const {default: cases} = await import("./🔣️service-requester.json"), db = new Database(":memory:");
 try {
  for (const row of cases) {
   const directory = fresh(), environment = {SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_HOST_CAPACITY_REQUESTER:"99999999:1",...own};
   const expected = db.query("SELECT (?1 OR NOT ?2) AS admitted").get(Number(row.service),Number(row.staleRequester)) as {admitted:number};
   expect(Boolean(expected.admitted)).toBe(row.admitted);
   let admitted = false;
   try { await withRootCommandCapacityV1("graph-service",async()=>{admitted=true;},{environment,directory,policy,sample:async()=>({host:host(9000),swappedOutMegabytes:0}),write:()=>{},service:row.service}); } catch (error) { if (row.admitted) throw error; expect(error).toMatchObject({refusal:"abandoned"}); }
   expect(admitted).toBe(row.admitted);
  }
 } finally { db.close(); }
});
