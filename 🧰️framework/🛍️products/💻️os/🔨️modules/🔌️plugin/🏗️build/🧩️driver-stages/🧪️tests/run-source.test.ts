import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import rows from "./🔣️run-source.json" with {type:"json"};
import schema from "./📐️run-source.json" with {type:"json"};

test("run source prepares selected guests and always captures native host",async()=>{
 expect(new Ajv({strict:true}).compile(schema)(rows)).toBe(true);
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("export async function captureComponentRunSourceV1"),end=source.indexOf("\n/** ",start);
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end)).replace("export async function", "async function");
 const names=["requireIssuedResourceControlInvocationV1","readNativeCallerAuthorityV1","sameCallerCheckoutV1","holdRunSourceV1","buildModeEnvironment","componentPassPlanV1","prepareComponentOwnersV1","repositoryCargoPreparationStorageV1","prepareCargoWorkspaceInvocation","scriptInvocationEnvironment","snapshotStepOwnerV1","relative","sep","captureRepositoryComponentSnapshotV1","componentSnapshotLockSettlementV1","withRepositoryCargoPreparationV1"];
 const db=new Database(":memory:");
 try{for(const row of rows){const calls:string[]=[],signal=new AbortController().signal,control={signal},invocation={};
  const run=new Function(...names,code+";return captureComponentRunSourceV1")(
   ()=>{},()=>({original:{buildMode:"prototype"},sourceRoot:"/live"}),()=>true,async(root:string)=>{calls.push("hold");return {root,digest:"held"};},()=>({}),()=>{calls.push("plan");return {passes:row.plugins.length?[{}]:[]};},async()=>{if(row.plugins.length)calls.push("guest");},()=>({}),async()=>{calls.push("host");},()=>({}),()=>({}),(_:string,path:string)=>path.replace("/live/",""),"/",async(_r:unknown,_m:unknown,_o:unknown,_e:unknown,settle:unknown)=>{expect(settle).toBeDefined();calls.push("capture");return "/held";},(_r:unknown,plugins:Set<string>,_m:unknown,plan:unknown,extra:string[])=>{expect(Boolean(plan)).toBe(true);expect(extra).toEqual(row.cargo);calls.push("settle");return ()=>{};},async(_w:unknown,_r:unknown,_i:unknown,_c:unknown,_e:unknown,body:any)=>body({}, {leaseControl:control}));
  const result=await run("/live",{invocation,control,pluginIds:new Set(row.plugins),cargo:row.cargo.map(manifest=>({manifest:"/live/"+manifest,arguments:[]}))});
  const expected=db.query("SELECT CASE WHEN ? > 0 THEN 1 ELSE 0 END AS plans, ? AS hosts").get(row.plugins.length,row.cargo.length) as {plans:number;hosts:number};
  expect(row.componentPlans).toBe(expected.plans);expect(row.hostPrepares).toBe(expected.hosts);expect(calls.filter(x=>x==="plan").length).toBe(1);expect(calls.filter(x=>x==="guest").length).toBe(expected.plans);expect(calls.filter(x=>x==="host").length).toBe(expected.hosts);expect(calls.slice(-3)).toEqual(["settle","capture","hold"]);expect(result.digest).toBe("held");
 }}finally{db.close();}
});

test("host-only capture settles the native manifest through the real workspace resolver",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("function componentSnapshotLockSettlementV1"),end=source.indexOf("\n/** ",start);
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end));
 let admitted:any;
 const make=new Function("cargoWorkspaceForManifest","settleSnapshotCargoLocksV1","componentSnapshotLockScopeV1",code+";return componentSnapshotLockSettlementV1")((stage:string,manifest:string)=>({manifest:stage+"/"+manifest}),async(input:unknown)=>{admitted=input;return [];},({extraManifests}:any)=>({kind:"scoped",manifests:extraManifests}));
 const signal=new AbortController().signal,ensure=async()=>({}),settle=make("/live",new Set(),"prototype",undefined,["native/Cargo.toml"])(ensure);
 expect(await settle({stage:"/cut",signal})).toEqual([]);expect(admitted.ensure).toBe(ensure);expect(admitted.scope.manifests).toEqual(["native/Cargo.toml"]);expect(admitted.scope.workspaceManifest("/cut","native/Cargo.toml")).toBe("/cut/native/Cargo.toml");
 const controller=new AbortController();controller.abort();await expect(settle({stage:"/cut",signal:controller.signal})).rejects.toThrow();
});

test("native host preparation receives issued compiler authority before source capture",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("export async function captureComponentRunSourceV1"),end=source.indexOf("\n/** ",start);
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end)).replace("export async function","async function");
 const names=["requireIssuedResourceControlInvocationV1","readNativeCallerAuthorityV1","sameCallerCheckoutV1","holdRunSourceV1","buildModeEnvironment","componentPassPlanV1","prepareComponentOwnersV1","repositoryCargoPreparationStorageV1","prepareCargoWorkspaceInvocation","scriptInvocationEnvironment","snapshotStepOwnerV1","relative","sep","captureRepositoryComponentSnapshotV1","componentSnapshotLockSettlementV1","withRepositoryCargoPreparationV1"];
 const events:string[]=[],invocation={},signal=new AbortController().signal,control={signal},issued={signal},bounded={issued:"compiler-store"};let active=false,fault=false;
 const run=new Function(...names,code+";return captureComponentRunSourceV1")(()=>{},()=>({original:{buildMode:"prototype"},sourceRoot:"/live"}),()=>true,async()=>({root:"/cut",digest:"held"}),()=>({}),()=>({passes:[{}]}),async(_r:unknown,_p:unknown,_i:unknown,env:unknown,actual:unknown)=>{expect(active).toBe(true);expect(env).toBe(bounded);expect(actual).toBe(issued);events.push("guest");if(fault)throw Error("cancelled");},()=>({}),async(_s:unknown,_r:unknown,args:string[],_cwd:unknown,env:unknown,actual:unknown)=>{expect(active).toBe(true);expect(env).toBe(bounded);expect(actual).toBe(issued);expect(args).toEqual(["build","--manifest-path","/live/native/Cargo.toml","-p","native"]);events.push("prepare");},()=>({}),()=>({}),(_:string,p:string)=>p.replace("/live/",""),"/",async()=>{expect(active).toBe(false);events.push("capture");return "/cut";},()=>()=>{},async(_w:unknown,_r:unknown,_i:unknown,_c:unknown,_e:unknown,body:any)=>{events.push("issue");active=true;try{return await body(bounded,{leaseControl:issued});}finally{active=false;events.push("release");}});
 await run("/live",{invocation,control,pluginIds:new Set(["layout"]),cargo:[{manifest:"/live/native/Cargo.toml",arguments:["-p","native"]}]});expect(events).toEqual(["issue","guest","prepare","release","capture"]);events.length=0;fault=true;await expect(run("/live",{invocation,control,pluginIds:new Set(["layout"]),cargo:[{manifest:"/live/native/Cargo.toml",arguments:["-p","native"]}]})).rejects.toThrow("cancelled");expect(events).toEqual(["issue","guest","release"]);
});

test("snapshot plan fallback reports bounded causes without changing the roster",async()=>{
 const {componentSnapshotLockScopeV1}=await import("../📸️plan/🧭️closure/🟦️.ts");
 const good={passes:[{manifest:"/live/a/Cargo.toml"}]},empty={passes:[]},dependent={...good,jobs:[{}]};
 for(const [staged,live,expected] of [[undefined,good,"stage-plan-missing"],[empty,good,"plan-empty"],[dependent,good,"plan-dependent"]] as const){
  const codes:string[]=[];const result=componentSnapshotLockScopeV1({repoRoot:"/live",pluginIds:new Set(["layout"]),livePlan:live,stagedPlan:staged,extraManifests:[],onFallback:code=>codes.push(code)});
  expect(result).toEqual({kind:"unscoped"});expect(codes).toEqual([expected]);
 }
});
