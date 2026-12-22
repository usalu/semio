import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {Database} from "bun:sqlite";
import cases from "./factory.json" with {type:"json"};

test("retained factory roster requires selected live source and exact physical plan",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8");
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(source.indexOf("declare const retainedBrowserSourceBrand"))).replaceAll("export function","function").replaceAll("export async function","async function");
 const db=new Database(":memory:");try{for(const row of cases){
  const invocation={capabilities:{}},other={capabilities:{}},control={},cut={sourceRoot:"/held",sourceDigest:"a".repeat(64)},overlay={};let count=0,rechecks=0;
  const roster={plugin:"pdf",owner:{name:"catalog",manifest:"catalog/Cargo.toml"},shards:[{package:"pdf-editor",manifest:"editor/Cargo.toml",component:"editor",apps:["editor"]}]};
  const ports={join,resolve,runtimeParseTomlV1:()=>({}),requireRetainedPlaygroundPreparationOverlayV1:()=>{if(row.mutation==="expired")throw Error("expired");return {workspace:"/workspace",sourceRoot:"/held",sourceDigest:cut.sourceDigest};},recheckRetainedPlaygroundPreparationOverlayV1:async()=>{if(++rechecks>2&&row.mutation==="lost-after-read")throw Error("lost");},readNativeCallerAuthorityV1:()=>({original:{buildMode:"prototype"}}),sameCallerCheckoutV1:()=>true,componentSnapshotPlanV1:()=>({passes:[{packages:row.mutation==="missing-plan"?[]:[{name:"pdf-editor",manifest:"/workspace/editor/Cargo.toml"}]}]}),componentSnapshotFactoryRostersV1:()=>{count++;const copy=structuredClone(roster);if(row.mutation==="changed-roster"&&count>1)copy.shards[0]!.apps.push("other");return [copy];},verifyFactoryShardManifestsV1:async()=>{if(row.mutation==="invalid-manifest")throw Error("invalid");},componentStageTargetV1:(_root:string,path:string)=>path.includes("catalog")?{pluginId:row.mutation==="wrong-owner"?"other":"pdf",packageName:"catalog",packageId:"pkg",role:"plugin"}:{pluginId:"pdf",packageName:row.mutation==="wrong-shard"?"wrong":"pdf-editor",packageId:"pkg",role:"plugin"}};
  const api=new Function(...Object.keys(ports),code+";return {withRetainedBrowserSourceV1,requireRetainedBrowserFactoryRostersV1};")(...Object.values(ports));let accepted=true;
  try{await api.withRetainedBrowserSourceV1("/workspace",invocation,control,cut,overlay,row.mutation==="multiple"?["stdio","pdf"]:["pdf"],async(token:any)=>api.requireRetainedBrowserFactoryRostersV1(token,row.mutation==="caller"?other:invocation,control,new Set(row.mutation==="multiple"?["stdio","pdf"]:[row.mutation==="unselected"?"other":"pdf"])));}catch{accepted=false;}
  expect(accepted,row.mutation).toBe(row.allowed);expect(Number(accepted)).toBe((db.query("select ? in (?, ?) as ok").get(row.mutation,"none","multiple") as {ok:number}).ok);
 }}finally{db.close();}
});
