import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { resolve } from "node:path";
import { loadProductFunctionsV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import fixture from "./scheduler-cut.json" with { type: "json" };

test("component scheduler retains separate scheduler and product sources", async () => {
 expect(new Ajv().validate({type:"object",required:["version","cases"],properties:{version:{const:1},cases:{type:"array",minItems:2}}},fixture)).toBe(true);
 const db=new Database(":memory:");
 try { for(const row of fixture.cases){
  const calls:string[]=[];const invocation={},control={},store={};
  const api=await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["prepareComponentSchedulerV1"],{resolve,snapshotOnlyLawV1:(_workspace:string,options:unknown)=>options,retainedCargoSchedulerRootV1:()=>row.schedulerRoot??undefined,requireNativeBuildSchedulerCompatibilityV1:(options:any)=>calls.push(`check:${options.cwd}`),prepareRepositoryCargoSchedulerV1:async(_i:unknown,_c:unknown,_w:unknown,_s:unknown,root:string,law:{sourceRoot:string})=>{expect(law.sourceRoot).toBe(root);calls.push(`prepare:${root}`);return "/scheduler-bin";}});
  const result=await api.prepareComponentSchedulerV1({repoRoot:"/repo",sourceRoot:"/product",toolRoot:"/repo",heldSource:true,mode:"release",invocation,control,store,environment:{}});
  const expected=db.query("select coalesce(?, ?) as root, ? is not null as prepared").get(row.schedulerRoot,"/product",row.schedulerRoot) as {root:string;prepared:number};
  expect(expected.root).toBe(row.expectedRoot);expect(Boolean(expected.prepared)).toBe(row.prepared);
  expect(calls).toEqual(row.prepared?[`check:${row.expectedRoot}`,`prepare:${row.expectedRoot}`]:[`check:${row.expectedRoot}`]);
  expect(result.source.cwd).toBe("/product");expect(result.scheduler).toBe(row.prepared?"/scheduler-bin":undefined);
 }} finally {db.close();}
});

test("a refused scheduler cut cannot fall back to the product cut",async()=>{
 const events:string[]=[];const api=await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["prepareComponentSchedulerV1"],{resolve,snapshotOnlyLawV1:(_workspace:string,options:unknown)=>options,retainedCargoSchedulerRootV1:()=>"/scheduler",requireNativeBuildSchedulerCompatibilityV1:()=>{events.push("check");throw Error("protocol mismatch");},prepareRepositoryCargoSchedulerV1:async()=>{events.push("prepare");return "/bin";}});
 await expect(api.prepareComponentSchedulerV1({repoRoot:"/repo",sourceRoot:"/product",toolRoot:"/repo",heldSource:true,mode:"release",invocation:{},control:{},store:{},environment:{}})).rejects.toThrow("protocol mismatch");expect(events).toEqual(["check"]);
});
