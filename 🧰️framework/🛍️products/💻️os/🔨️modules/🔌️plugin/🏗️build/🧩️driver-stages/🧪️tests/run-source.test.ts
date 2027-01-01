import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {runSourceComponentPlanV1} from "../📸️plan/🎯️run-source.ts";
import rows from "./🔣️run-source.json" with {type:"json"};
import schema from "./📐️run-source.json" with {type:"json"};

test("run source prepares selected guests and always captures native host",async()=>{
 expect(new Ajv({strict:true}).compile(schema)(rows)).toBe(true);
 const source=readFileSync(new URL("../📸️capture/🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("export async function captureComponentRunSourceV1"),end=source.indexOf("\n/** ",start);
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end)).replace("export async function", "async function");
 const names=["requireIssuedResourceControlInvocationV1","readNativeCallerAuthorityV1","sameCallerCheckoutV1","holdRunSourceV1","buildModeEnvironment","componentPassPlanV1","prepareComponentOwnersV1","snapshotStepOwnerV1","relative","sep","captureRepositoryComponentSnapshotV1","componentSnapshotLockSettlementV1","runSourceComponentPlanV1","holdOwnedRunSourceV1","componentDescriptorCargoOwnersV1"];
 const db=new Database(":memory:");
 try{for(const row of rows){const calls:string[]=[],signal=new AbortController().signal,control={signal},invocation={};
  const run=new Function(...names,code+";return captureComponentRunSourceV1")(
   ()=>{},()=>({original:{buildMode:"prototype"},sourceRoot:"/live"}),()=>true,async(root:string)=>{calls.push("hold");return {root,digest:"held"};},()=>({}),()=>{calls.push("plan");return {passes:[{}]};},async(_root:unknown,plan:unknown,_invocation:unknown,_environment:unknown,_control:unknown,cargo:readonly unknown[])=>{if(plan)calls.push("guest");for(const _host of cargo)calls.push("host");},()=>({}),(_:string,path:string)=>path.replace("/live/",""),"/",async(_r:unknown,_m:unknown,_o:unknown,_e:unknown,settle:unknown)=>{expect(settle).toBeDefined();calls.push("capture");return "/held";},(_r:unknown,plugins:Set<string>,_m:unknown,plan:unknown,extra:string[])=>{expect(Boolean(plan)).toBe(plugins.size>0);expect(extra).toEqual(row.cargo);calls.push("settle");return ()=>{};},runSourceComponentPlanV1,async()=>undefined,(_root:unknown,_mode:unknown,_enabled:unknown,cargo:unknown)=>cargo);
  const result=await run("/live",{invocation,control,pluginIds:new Set(row.plugins),cargo:row.cargo.map(manifest=>({manifest:"/live/"+manifest,arguments:[]}))});
  const expected=db.query("SELECT CASE WHEN ? > 0 THEN 1 ELSE 0 END AS plans, ? AS hosts").get(row.plugins.length,row.cargo.length) as {plans:number;hosts:number};
  expect(row.componentPlans).toBe(expected.plans);expect(row.hostPrepares).toBe(expected.hosts);expect(calls.filter(x=>x==="plan").length).toBe(expected.plans);expect(calls.filter(x=>x==="guest").length).toBe(expected.plans);expect(calls.filter(x=>x==="host").length).toBe(expected.hosts);expect(calls.slice(-3)).toEqual(["settle","capture","hold"]);expect(result.digest).toBe("held");
 }}finally{db.close();}
});

test("a run that owns a snapshot continues on it without preparing or capturing",async()=>{
 const source=readFileSync(new URL("../📸️capture/🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("export async function captureComponentRunSourceV1"),end=source.indexOf("\n/** ",start);
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end)).replace("export async function","async function");
 const touched=()=>{throw Error("the live tree was touched");},held={root:"/owned",origin:"/live",digest:"held"},lines:string[]=[];
 const run=new Function("requireIssuedResourceControlInvocationV1","readNativeCallerAuthorityV1","sameCallerCheckoutV1","buildModeEnvironment","holdOwnedRunSourceV1","componentPassPlanV1","prepareComponentOwnersV1","captureRepositoryComponentSnapshotV1",code+";return captureComponentRunSourceV1")(()=>{},()=>({original:{buildMode:"prototype"},sourceRoot:"/live"}),()=>true,()=>({}),async()=>held,touched,touched,touched);
 expect(await run("/live",{invocation:{},control:{},pluginIds:new Set(["layout"]),log:(line:string)=>lines.push(line)})).toBe(held);
 expect(lines).toEqual(["[snapshot] run source /owned digest held"]);
});

test("every repository capture of a run that owns a snapshot returns it without a new capture",async()=>{
 const source=readFileSync(new URL("../📸️capture/🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("async function captureRepositoryComponentSnapshotV1"),end=source.indexOf("\n/** ",start);
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end));
 const touched=()=>{throw Error("a new snapshot was taken");},asked:unknown[]=[];
 const capture=new Function("holdOwnedRunSourceV1","scriptInvocationEnvironment","withRepositoryCompilerStoreV1",code+";return captureRepositoryComponentSnapshotV1")(async(_environment:unknown,workspace:string)=>{asked.push(workspace);return {root:"/owned"};},touched,touched);
 expect(await capture("/live","prototype",{},{})).toBe("/owned");
 expect(asked).toEqual(["/live"]);
});

test("component and host preparations borrow the issued compiler environment",async()=>{
 const source=readFileSync(new URL("../📸️capture/🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("async function prepareComponentOwnersV1"),end=source.indexOf("\n/** ",start);
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end));
 const invocation={},control={},leaseControl={},store={},environment={RUSTC:"issued-compiler"},calls:string[]=[];
 const names=["repositoryCargoPreparationStorageV1","componentOwnerPreparationArgumentsV1","prepareCargoWorkspaceInvocation","scriptInvocationEnvironment","withRepositoryCargoPreparationV1"];
 const prepare=new Function(...names,code+";return prepareComponentOwnersV1")(()=>store,(pass:readonly string[])=>pass,
   async(used:unknown,_root:string,args:readonly string[],_cwd:string,env:unknown,phase:unknown)=>{expect(used).toBe(store);expect(env).toBe(environment);expect(phase).toBe(leaseControl);calls.push(args[2]!);},
   ()=>({}),async(_workspace:string,_root:string,original:unknown,parent:unknown,_input:unknown,callback:Function)=>{expect(original).toBe(invocation);expect(parent).toBe(control);await callback(environment,{leaseControl});});
 await prepare("/live",{passes:[["build","--manifest-path","guest/Cargo.toml"]]},invocation,{},control,[{manifest:"native/Cargo.toml",arguments:[]}]);
 expect(calls).toEqual(["guest/Cargo.toml","native/Cargo.toml"]);
});

test("host-only capture settles the native manifest through the real workspace resolver",async()=>{
 const source=readFileSync(new URL("../📸️capture/🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("function componentSnapshotLockSettlementV1"),end=source.indexOf("\n/** ",start);
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end));
 let admitted:any;
 const make=new Function("cargoWorkspaceForManifest","settleSnapshotCargoLocksV1","componentSnapshotLockScopeV1",code+";return componentSnapshotLockSettlementV1")((stage:string,manifest:string)=>({manifest:stage+"/"+manifest}),async(input:unknown)=>{admitted=input;return [];},({extraManifests}:any)=>({kind:"scoped",manifests:extraManifests}));
 const signal=new AbortController().signal,ensure=async()=>({}),settle=make("/live",new Set(),"prototype",undefined,["native/Cargo.toml"])(ensure);
 expect(await settle({stage:"/cut",signal})).toEqual([]);expect(admitted.ensure).toBe(ensure);expect(admitted.scope.manifests).toEqual(["native/Cargo.toml"]);expect(admitted.scope.workspaceManifest("/cut","native/Cargo.toml")).toBe("/cut/native/Cargo.toml");
 const controller=new AbortController();controller.abort();await expect(settle({stage:"/cut",signal:controller.signal})).rejects.toThrow();
});

test("native host preparation receives issued compiler authority before source capture",async()=>{
 const source=readFileSync(new URL("../📸️capture/🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("export async function captureComponentRunSourceV1"),end=source.indexOf("\n/** ",start);
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end)).replace("export async function","async function");
 const names=["requireIssuedResourceControlInvocationV1","readNativeCallerAuthorityV1","sameCallerCheckoutV1","holdRunSourceV1","buildModeEnvironment","componentPassPlanV1","prepareComponentOwnersV1","snapshotStepOwnerV1","relative","sep","captureRepositoryComponentSnapshotV1","componentSnapshotLockSettlementV1","runSourceComponentPlanV1","holdOwnedRunSourceV1","componentDescriptorCargoOwnersV1"];
 const events:string[]=[],invocation={},signal=new AbortController().signal,control={signal};let fault=false;
 const run=new Function(...names,code+";return captureComponentRunSourceV1")(()=>{},()=>({original:{buildMode:"prototype"},sourceRoot:"/live"}),()=>true,async()=>({root:"/cut",digest:"held"}),()=>({}),()=>({passes:[{}]}),
  async(_root:unknown,_plan:unknown,_invocation:unknown,_environment:unknown,actual:unknown,cargo:readonly unknown[])=>{expect(actual).toBe(control);expect(cargo).toEqual([{manifest:"/live/native/Cargo.toml",arguments:["-p","native"]}]);events.push("prepare");if(fault)throw Error("cancelled");},
  ()=>({}),(_:string,p:string)=>p.replace("/live/",""),"/",async()=>{events.push("capture");return "/cut";},()=>()=>{},runSourceComponentPlanV1,async()=>undefined,(_root:unknown,_mode:unknown,_enabled:unknown,cargo:unknown)=>cargo);
 const input={invocation,control,pluginIds:new Set(["layout"]),cargo:[{manifest:"/live/native/Cargo.toml",arguments:["-p","native"]}]};
 await run("/live",input);expect(events).toEqual(["prepare","capture"]);
 events.length=0;fault=true;await expect(run("/live",input)).rejects.toThrow("cancelled");expect(events).toEqual(["prepare"]);
});

test("snapshot plan fallback reports bounded causes without changing the roster",async()=>{
 const {componentSnapshotLockScopeV1}=await import("../📸️plan/🧭️closure/🟦️.ts");
 const good={passes:[{manifest:"/live/a/Cargo.toml"}]},empty={passes:[]},dependent={...good,jobs:[{}]};
 for(const [staged,live,expected] of [[good,undefined,"live-plan-missing"],[undefined,good,"stage-plan-missing"],[empty,good,"plan-empty"],[dependent,good,"plan-dependent"]] as const){
  const codes:string[]=[];const result=componentSnapshotLockScopeV1({repoRoot:"/live",pluginIds:new Set(["layout"]),livePlan:live,stagedPlan:staged,extraManifests:[],onFallback:code=>codes.push(code)});
  expect(result).toEqual({kind:"unscoped"});expect(codes).toEqual([expected]);
 }
});
