import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./gis2d-cut.json" with {type:"json"};
import {refuseDevV1} from "../../../📖️texts/🟦️.ts";
import {preparedRendererRequestV1} from "../../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/📋️contract/🟦️.ts";

test("GIS2D and GIS3D prepare their catalog closures including Stdio",async()=>{
 const previous=process.env.SEMIO_PLUGIN_CATALOG;process.env.SEMIO_PLUGIN_CATALOG=resolve("✏️s/🧑‍💻dev/🧩️catalog/🤖️generated");
 try{
  const {playgroundComponentClosureV1}=await import("../../../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts");
  const {runtimeCatalogBuildInventoryV1}=await import("../../../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts");
  const inventory=runtimeCatalogBuildInventoryV1(),db=new Database(":memory:");
  try{
   const rows=db.query("with recursive closure(id) as (select ?1 union select dep.value from closure join json_each(?2) node on json_extract(node.value,'$.pluginId')=closure.id join json_each(node.value,'$.dependsOn') dep) select id from closure order by id").all(fixture.root,JSON.stringify([...inventory.plugins,...inventory.extensions])) as {id:string}[];
   const oracle=rows.map(row=>row.id);
   expect(oracle).toEqual(fixture.expected);
   for(const variant of fixture.variants){
    expect([...playgroundComponentClosureV1(variant,"boot")].sort()).toEqual(oracle);
    expect([...playgroundComponentClosureV1(variant,"full")].sort()).toEqual(oracle);
   }
  }finally{db.close();}
 }finally{if(previous===undefined)delete process.env.SEMIO_PLUGIN_CATALOG;else process.env.SEMIO_PLUGIN_CATALOG=previous;}
});

test("renderer owners enter the held batch before the same proof builds them",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("prepared.ts",source,ts.ScriptTarget.Latest,true),calls:{name:string;args:string[];at:number}[]=[];
 const visit=(node:import("typescript").Node)=>{if(ts.isCallExpression(node))calls.push({name:node.expression.getText(tree),args:node.arguments.map(arg=>arg.getText(tree)),at:node.getStart(tree)});ts.forEachChild(node,visit);};visit(tree);
 const selected=calls.find(row=>row.name==="rendererEngines.preparedRendererCargoSelectionsV1"),batch=calls.find(row=>row.name==="withPreparedNativeCargoBatchV1"),capture=calls.find(row=>row.name==="capture"),build=calls.find(row=>row.name==="buildPreparedRendererEnginesV1"),activate=calls.find(row=>row.name==="publishPreparedPlaygroundActivationV1");
 expect(selected?.args).toEqual(["sourceRoot","request"]);expect(batch?.args[1]).toBe("selections");expect(capture?.args).toEqual(["held","batch","phase.leaseControl","selected"]);
 expect(build?.args).toEqual(["workspace","invocation","cutControl","proof"]);
 expect(selected!.at).toBeLessThan(batch!.at);expect(batch!.at).toBeLessThan(capture!.at);expect(build!.at).toBeLessThan(activate!.at);expect(source).toContain("requirePreparedComponentCutV1(proof,invocation,cutControl)");
});

test("renderer tools are synchronized before any prepared cut or Cargo hold",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("prepared.ts",source,ts.ScriptTarget.Latest,true),calls:{name:string;at:number}[]=[];
 const visit=(node:import("typescript").Node)=>{if(ts.isCallExpression(node))calls.push({name:node.expression.getText(tree),at:node.getStart(tree)});ts.forEachChild(node,visit);};visit(tree);
 const sync=calls.find(row=>row.name==="ensurePreparedRendererToolsV1"),cut=calls.find(row=>row.name==="withOwnedPlaygroundPreparedCutV1"),hold=calls.find(row=>row.name==="withRepositoryCargoPreparationV1");
 expect(sync).toBeDefined();expect(sync!.at).toBeLessThan(cut!.at);expect(sync!.at).toBeLessThan(hold!.at);
 expect(source).toContain('if(preparedRendererRequestV1(request))await ensurePreparedRendererToolsV1(workspace,invocation,control,request)');
});

test("renderer setup uses both owned target preparations only for the exact route",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("prepared.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="ensurePreparedRendererToolsV1");if(!fn)throw Error("Renderer tool owner required");
 const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText.replaceAll("export ",""),db=new Database(":memory:"),invocation={},control={};let calls:string[]=[];
 class NativeDependenciesScript{constructor(root:string,workspace:string,actual:unknown){expect([root,workspace,actual]).toEqual(["/workspace","/workspace",invocation]);}async runWithControl(args:string[],actual:unknown){expect(actual).toBe(control);calls.push(args[0]!);}}
 const run=new Function("NativeDependenciesScript","preparedRendererRequestV1","refuseDevV1",code+";return ensurePreparedRendererToolsV1;")(NativeDependenciesScript,preparedRendererRequestV1,refuseDevV1);
 try{for(const request of [{variant:"layout",renderer:"react",profile:"prototype",sourceCut:true},{variant:"gis2d",renderer:"react",profile:"prototype",sourceCut:true},{variant:"gis3d",renderer:"react",profile:"prototype",sourceCut:true},{variant:"s",renderer:"react",profile:"prototype",sourceCut:true},{variant:"gis2d",renderer:"wgpu",profile:"prototype",sourceCut:true},{variant:"gis2d",renderer:"react",profile:"release",sourceCut:true}]){calls=[];const accepted=Boolean(db.query("select ? in ('gis2d','layout') and ?='react' and ?='prototype' and ?=1").values(request.variant,request.renderer,request.profile,Number(request.sourceCut))[0]![0]);if(accepted){await run("/workspace",invocation,control,request);expect(calls).toEqual(["wasm","browser-wasm"]);}else{await expect(run("/workspace",invocation,control,request)).rejects.toThrow();expect(calls).toEqual([]);}}}finally{db.close();}
});
