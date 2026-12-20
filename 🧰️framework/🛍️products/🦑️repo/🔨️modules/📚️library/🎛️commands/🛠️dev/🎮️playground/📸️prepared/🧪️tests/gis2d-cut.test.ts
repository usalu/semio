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

test("the held descriptor emitter is verified or built before renderer work",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("prepared.ts",source,ts.ScriptTarget.Latest,true),calls:{name:string;args:string[];at:number;awaited:boolean}[]=[];
 const visit=(node:import("typescript").Node)=>{if(ts.isCallExpression(node))calls.push({name:node.expression.getText(tree),args:node.arguments.map(arg=>arg.getText(tree)),at:node.getStart(tree),awaited:ts.isAwaitExpression(node.parent)});ts.forEachChild(node,visit);};visit(tree);
 const verify=calls.find(row=>row.name==="verifyPreparedDescriptorEmitterV1")!,build=calls.find(row=>row.name==="buildPreparedDescriptorEmitterV1")!,renderer=calls.find(row=>row.name==="buildPreparedRendererEnginesV1")!;
 expect(verify.args.slice(0,4)).toEqual(["workspace","invocation","cutControl","proof"]);expect(build.args).toEqual(["workspace","invocation","cutControl","proof"]);
 expect([verify.awaited,build.awaited,renderer.awaited]).toEqual([true,true,true]);
 const db=new Database(":memory:");try{const ordered=db.query<{name:string},[string]>("select json_extract(value,'$.name') name from json_each(?) order by json_extract(value,'$.at')").all(JSON.stringify([verify,build,renderer])).map(row=>row.name);expect(ordered).toEqual(fixture.emitterBeforeRenderer);}finally{db.close();}
 const stages=[{name:"support",call:calls.find(row=>row.name.endsWith(".runWithPreparedComponentCutV1"))},{name:"boot",call:calls.find(row=>row.name==="buildComponentClosureV1")},{name:"renderer",call:renderer},{name:"wgpu",call:calls.find(row=>row.name==="wgpu.ensurePreparedWgpuRendererV1")},{name:"fonts",call:calls.find(row=>row.name==="publishPreparedFontArtifactV1")},{name:"activation",call:calls.find(row=>row.name==="publishPreparedPlaygroundActivationV1")}];
 expect(stages.every(stage=>stage.call?.awaited)).toBe(true);
 const order=new Database(":memory:");try{const actual=order.query<{name:string},[string]>("select json_extract(value,'$.name') name from json_each(?) order by json_extract(value,'$.call.at')").all(JSON.stringify(stages)).map(row=>row.name);expect(actual).toEqual(fixture.declarationOrder);}finally{order.close();}
});

test("renderer tools are synchronized before any prepared cut or Cargo hold",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("prepared.ts",source,ts.ScriptTarget.Latest,true),calls:{name:string;at:number}[]=[];
 const visit=(node:import("typescript").Node)=>{if(ts.isCallExpression(node))calls.push({name:node.expression.getText(tree),at:node.getStart(tree)});ts.forEachChild(node,visit);};visit(tree);
 const sync=calls.find(row=>row.name==="ensurePreparedRendererToolsV1"),cut=calls.find(row=>row.name==="withOwnedPlaygroundPreparedCutV1"),hold=calls.find(row=>row.name==="withRepositoryCargoPreparationV1");
 expect(sync).toBeDefined();expect(sync!.at).toBeLessThan(cut!.at);expect(sync!.at).toBeLessThan(hold!.at);
 expect(source).toContain('if(preparedRendererRequestV1(request))await ensurePreparedRendererToolsV1(workspace,invocation,control,request)');
});

test("renderer setup prepares pinned optimizer and targets before the exact held route",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("prepared.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="ensurePreparedRendererToolsV1");if(!fn)throw Error("Renderer tool owner required");
 const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText.replaceAll("export ",""),db=new Database(":memory:"),invocation={},control={};let calls:string[]=[];
 class NativeDependenciesScript{constructor(root:string,workspace:string,actual:unknown){expect([root,workspace,actual]).toEqual(["/workspace","/workspace",invocation]);}async runWithControl(args:string[],actual:unknown){expect(actual).toBe(control);calls.push(args[0]!);}}
 const store={};const withRepositoryToolingStoreV1=async(root:string,actual:unknown,phase:unknown,body:Function)=>{expect([root,actual,phase]).toEqual(["/workspace",invocation,control]);calls.push("tool-store");return body(store);},prepareBinaryen=async(root:string,actual:unknown)=>{expect([root,actual]).toEqual(["/workspace",store]);calls.push("binaryen");};
 const run=new Function("NativeDependenciesScript","preparedRendererRequestV1","refuseDevV1","withRepositoryToolingStoreV1","prepareBinaryen",code+";return ensurePreparedRendererToolsV1;")(NativeDependenciesScript,preparedRendererRequestV1,refuseDevV1,withRepositoryToolingStoreV1,prepareBinaryen);
 try{for(const request of [{variant:"layout",renderer:"react",profile:"prototype",sourceCut:true},{variant:"gis2d",renderer:"react",profile:"prototype",sourceCut:true},{variant:"gis3d",renderer:"react",profile:"prototype",sourceCut:true},... ["bitmap","grid2d","wfc2d","grid3d","wfc3d"].map(variant=>({variant,renderer:"react",profile:"prototype",sourceCut:true})),{variant:"s",renderer:"react",profile:"prototype",sourceCut:true},{variant:"gis2d",renderer:"wgpu",profile:"prototype",sourceCut:true},{variant:"gis2d",renderer:"react",profile:"release",sourceCut:true}]){calls=[];const accepted=Boolean(db.query("select ? in ('gis2d','gis3d','layout','bitmap','grid2d','wfc2d','grid3d','wfc3d') and ?='react' and ?='prototype' and ?=1").values(request.variant,request.renderer,request.profile,Number(request.sourceCut))[0]![0]);if(accepted){await run("/workspace",invocation,control,request);expect(calls).toEqual(["wasm","browser-wasm","tool-store","binaryen"]);}else{await expect(run("/workspace",invocation,control,request)).rejects.toThrow();expect(calls).toEqual([]);}}}finally{db.close();}
});
