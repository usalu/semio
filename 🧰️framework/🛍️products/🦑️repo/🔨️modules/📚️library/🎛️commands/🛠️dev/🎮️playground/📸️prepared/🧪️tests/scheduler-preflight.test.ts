import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";
import fixture from "./scheduler-preflight.json" with {type:"json"};
import schema from "../🧬️schema/scheduler-preflight.json" with {type:"json"};

test("scoped XLSX completes its selected boot before renderer and activation",async()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const previous=process.env.SEMIO_PLUGIN_CATALOG;process.env.SEMIO_PLUGIN_CATALOG=resolve("✏️s/🧑‍💻dev/🧩️catalog/🤖️generated");
 try{
  const {scopedPlaygroundComponentClosureV1,playgroundComponentClosureV1}=await import("../../../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts");
  const {runtimeCatalogBuildInventoryV1}=await import("../../../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts");
  const selected=scopedPlaygroundComponentClosureV1("s","stdio-office"),boot=playgroundComponentClosureV1("s","boot"),inventory=runtimeCatalogBuildInventoryV1(),db=new Database(":memory:");
  try{
   const rows=db.query("with recursive closure(id) as (select ?1 union select dep.value from closure join json_each(?2) node on json_extract(node.value,'$.pluginId')=closure.id join json_each(node.value,'$.dependsOn') dep) select id from closure").all("stdio-office",JSON.stringify([...inventory.plugins,...inventory.extensions])) as {id:string}[];
   expect([...selected].sort()).toEqual([...new Set([...boot,...rows.map(row=>row.id)])].sort());expect(selected.has("stdio-office")).toBe(true);
   const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),file=ts.createSourceFile("prepared.ts",source,ts.ScriptTarget.Latest,true);let launch:ts.VariableDeclaration|undefined;
   const visit=(node:ts.Node)=>{if(ts.isVariableDeclaration(node)&&node.name.getText(file)==="launch")launch=node;ts.forEachChild(node,visit);};visit(file);if(!launch?.initializer)throw Error("Prepared launcher required");
   const text=launch.initializer.getText(file).replace(/await import\("[^"]*engines\/📸️prepared\/🟦️.ts"\)/gu,"await Promise.resolve(rendererPorts)"),code=ts.transpileModule("return ("+text+");",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
   for(const row of fixture.cases){
    const events:string[]=[],stop=Error("stop"),cut={sourceRoot:"/cut"},invocation={},control={},proof={};
    const bindings={workspace:"/live",invocation,rendererEngines:{},request:{profile:"prototype",variant:"s",sourceCutComponent:"xlsx"},process:{env:{}},withPreparedPlaygroundProductsV1:async(_w:unknown,_i:unknown,_c:unknown,body:()=>Promise<void>)=>body(),requirePreparedComponentCutV1:()=>events.push("proof"),preflightOwnedPlaygroundSourceOverlayV1:async()=>events.push("overlay"),emitterPin:undefined,verifyRetainedEmitter:false,emitterSelection:undefined,wgpu:undefined,join,SupportScript:class{async runWithPreparedComponentCutV1(){events.push("support");}},playgroundComponentClosureV1:()=>boot,preparedSerialCompilerGrowthV1:()=>false,preparedIndependentSerialGrowthV1:()=>false,preparedBootSelectionsV1:async(_p:unknown,_i:unknown,_c:unknown,ids:ReadonlySet<string>)=>({grouped:false,selections:[ids]}),requirePreparedFactoryBootOutcomeV1:()=>{},repositoryCargoNetworkV1:()=>({}),buildComponentClosureV1:async(_w:unknown,ids:ReadonlySet<string>)=>{events.push("components");expect([...ids].sort()).toEqual([...selected].sort());if(row.result==="refused")throw stop;return {failed:row.result==="failed"?["stdio-office"]:[]};},preparedBootCompleteV1:(_v:string,failed:number)=>failed===0,rendererPorts:{buildPreparedRendererEnginesV1:async()=>{events.push("renderer");throw stop;}},workStarted:false};
    const run=new Function(...Object.keys(bindings),code)(...Object.values(bindings));const result=run(cut,control,proof,"catalog",selected);
    if(row.result==="failed")await expect(result).rejects.toThrow("Complete s held boot driver required");else await expect(result).rejects.toBe(stop);
    expect(events).toEqual(row.events);const oracle=db.query("select ?='success' built").get(row.result) as {built:number};expect(events.includes("renderer")).toBe(Boolean(oracle.built));
   }
  }finally{db.close();}
 }finally{if(previous===undefined)delete process.env.SEMIO_PLUGIN_CATALOG;else process.env.SEMIO_PLUGIN_CATALOG=previous;}
});
