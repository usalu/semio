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
 const names=["requireIssuedResourceControlInvocationV1","readNativeCallerAuthorityV1","sameCallerCheckoutV1","holdRunSourceV1","buildModeEnvironment","componentPassPlanV1","prepareComponentOwnersV1","repositoryCargoPreparationStorageV1","prepareCargoWorkspaceInvocation","scriptInvocationEnvironment","snapshotStepOwnerV1","relative","sep","captureRepositoryComponentSnapshotV1","componentSnapshotLockSettlementV1"];
 const db=new Database(":memory:");
 try{for(const row of rows){const calls:string[]=[],signal=new AbortController().signal,control={signal},invocation={};
  const run=new Function(...names,code+";return captureComponentRunSourceV1")(
   ()=>{},()=>({original:{buildMode:"prototype"},sourceRoot:"/live"}),()=>true,async(root:string)=>{calls.push("hold");return {root,digest:"held"};},()=>({}),()=>{calls.push("plan");return {passes:[{}]};},async()=>{calls.push("guest");},()=>({}),async()=>{calls.push("host");},()=>({}),()=>({}),(_:string,path:string)=>path.replace("/live/",""),"/",async(_r:unknown,_m:unknown,_o:unknown,_e:unknown,settle:unknown)=>{expect(settle).toBeDefined();calls.push("capture");return "/held";},(_r:unknown,plugins:Set<string>,_m:unknown,plan:unknown,extra:string[])=>{expect(Boolean(plan)).toBe(plugins.size>0);expect(extra).toEqual(row.cargo);calls.push("settle");return ()=>{};});
  const result=await run("/live",{invocation,control,pluginIds:new Set(row.plugins),cargo:row.cargo.map(manifest=>({manifest:"/live/"+manifest,arguments:[]}))});
  const expected=db.query("SELECT CASE WHEN ? > 0 THEN 1 ELSE 0 END AS plans, ? AS hosts").get(row.plugins.length,row.cargo.length) as {plans:number;hosts:number};
  expect(row.componentPlans).toBe(expected.plans);expect(row.hostPrepares).toBe(expected.hosts);expect(calls.filter(x=>x==="plan").length).toBe(expected.plans);expect(calls.filter(x=>x==="guest").length).toBe(expected.plans);expect(calls.filter(x=>x==="host").length).toBe(expected.hosts);expect(calls.slice(-3)).toEqual(["settle","capture","hold"]);expect(result.digest).toBe("held");
 }}finally{db.close();}
});

test("host-only capture settles the native manifest through the real workspace resolver",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("function componentSnapshotLockSettlementV1"),end=source.indexOf("\n/** ",start);
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end));
 let admitted:any;
 const make=new Function("cargoWorkspaceForManifest","settleSnapshotCargoLocksV1",code+";return componentSnapshotLockSettlementV1")((stage:string,manifest:string)=>({manifest:stage+"/"+manifest}),async(input:unknown)=>{admitted=input;return [];});
 const signal=new AbortController().signal,ensure=async()=>({}),settle=make("/live",new Set(),"prototype",undefined,["native/Cargo.toml"])(ensure);
 expect(await settle({stage:"/cut",signal})).toEqual([]);expect(admitted.ensure).toBe(ensure);expect(admitted.scope.manifests).toEqual(["native/Cargo.toml"]);expect(admitted.scope.workspaceManifest("/cut","native/Cargo.toml")).toBe("/cut/native/Cargo.toml");
 const controller=new AbortController();controller.abort();await expect(settle({stage:"/cut",signal:controller.signal})).rejects.toThrow();
});
