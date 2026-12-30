import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";
import ts from "typescript";
import rows from "./wgpu-concurrent-retirement.cases.json";
const root = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/",import.meta.url);
const runtime = await readFile(new URL("🟦️.ts",root),"utf8");
const {stagePluginReplacements, reservePluginReloadOwners, retirePluginSelection} = await import(new URL("plugin-reload.ts",root).href);
const {retirePluginOwner, replacePluginOwner} = await import(new URL("🧩️lazy-install/🟦️.ts",root).href);
const tree = ts.createSourceFile("worker.ts",runtime,ts.ScriptTarget.Latest,true);
const methods=["retirePluginBatch","preparePluginReload"].map(name=>{
  const declaration=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===name);
  assert(declaration);
  return declaration.getText(tree);
});
const db=new Database(":memory:");
db.exec("CREATE TABLE edges(owner TEXT, dependency TEXT)");
const add=db.prepare("INSERT INTO edges VALUES (?,?)");
const unrelated=db.query(`WITH RECURSIVE protected(id) AS (
  SELECT 'a' UNION SELECT dependency FROM edges JOIN protected ON owner=id
) SELECT NOT ?1 AND json_array_length(?2)=1 AND NOT EXISTS (
  SELECT id FROM protected INTERSECT SELECT value FROM json_each(?2)
) AS allowed`);
const mayPublish=db.query(`SELECT NOT ?4 AND (NOT ?1 OR NOT EXISTS (
  SELECT value FROM json_each(?2) INTERSECT SELECT value FROM json_each(?3)
)) AS allowed`);
const latch=()=>{let open!:()=>void; const ready=new Promise<void>(resolve=>{open=resolve}); return {ready,open};};
for (const row of rows) {
  db.exec("DELETE FROM edges");
  for (const [owner,dependency] of row.edges) add.run(owner,dependency);
  const retirementAllowed=Boolean((unrelated.get(Number(row.scoped),JSON.stringify(row.ids)) as {allowed:number}).allowed);
  assert.equal(retirementAllowed,row.retired,row.name);
  assert.equal(Boolean((mayPublish.get(Number(retirementAllowed),JSON.stringify(row.ids),JSON.stringify(row.candidate),Number(row.cancelReload===true)) as {allowed:number}).allowed),row.reloaded,row.name);

  const preparing=latch(), finishPreparation=latch(), disposing=latch(), finishDisposal=latch();
  const old=new Map(["a","b","p"].map(id=>[id,{id,manifest:{dependencies:row.edges.filter(([owner])=>id===owner).map(([,pluginId])=>({pluginId}))},dispose:async()=>{
    if(id==="b" && row.heldRetirement){disposing.open();await finishDisposal.ready;}
  }}]));
  const mounted=new Map(old), suppressed:string[]=[];
  const candidate={id:"new-a",manifest:{dependencies:[]},dispose:async()=>{}};
  const reservations=new Set<string>();
  const deps={
    closed:false,closing:false,failed:false,mountingPlugins:0,onDemandRequests:0,hubPluginGenerationAvailable:true,retiringPlugins:reservations,
    suppressedInstalls:{busy:()=>false},onDemandActivator:undefined,PLUGIN_RELOAD_STEP_DEADLINE_MILLISECONDS:30_000,
    requiredDependencies:(manifest:{dependencies:unknown[]})=>manifest.dependencies,
    admittedPluginModules:new Map(),typedMediaPlugins:mounted,onDemandModules:new Map(),bootAbort:new AbortController(),
    manualPluginSuppression:{requireSelected(){},retired(id:string){suppressed.push(id);},committed(){}},frameTurns:undefined,
    stagePluginReplacements,reservePluginReloadOwners,retirePluginSelection,retirePluginOwner,replacePluginOwner,wgpuPluginReadyV1:()=>true,wgpuPluginHasActiveWorkV1:()=>false,
    dynamicExtensionModules:new Map(),dynamicExtensionRecords:new Map(),extensionStoreRevision:0,extensionStoreObservation:Symbol(),explicitPluginModules:undefined,workerCatalog:undefined,
    detachedPluginRetirements:{reserve:()=>({release(){},retire(close:()=>Promise<void>){void close()}})},
    monitoredSuspension:(_name:string,run:()=>Promise<unknown>)=>run(),suspensionLedger:{},
    acquireHubPluginGeneration:async()=>({generationId:"g",moduleUrl:"/a"}),fetchPackageDescriptor:async()=>({}),
    componentPackageReceiptSource:{},admittedWgpuPluginModule:()=>({dependencies:row.candidate.map(pluginId=>({pluginId}))}),
    provePluginComponents:async()=>{},getShardClient:()=>null,consumedTopics:()=>[],
    publishWgpuPluginBatchV1:(rows:{candidate:{publish():object}}[])=>rows.map(row=>row.candidate.publish()),
    preparePluginModule:async()=>{preparing.open();await finishPreparation.ready;return {handle:candidate,publish:()=>candidate,dispose:async()=>{}};},
    pluginHandleForBridge:(handle:unknown)=>handle,
  };
  const prelude=["let activeReload;let retirementInProgress=false;",...methods,"return {retirePluginBatch,preparePluginReload,cancel:()=>activeReload?.abort.abort()};"].join(String.fromCharCode(10));
  const make=new Function(...Object.keys(deps),ts.transpile(prelude,{target:ts.ScriptTarget.ES2022}));
  const worker=make(...Object.values(deps));
  const pending=worker.preparePluginReload("group",JSON.stringify(["a"]),JSON.stringify([...old.keys()])).then((lease:unknown)=>({lease}),(error:unknown)=>({error}));
  await preparing.ready;
  const unload=worker.retirePluginBatch(row.ids,row.scoped?"a".repeat(32):undefined).then((value:unknown)=>({value}),(error:unknown)=>({error}));
  if(row.heldRetirement) await disposing.ready;
  else assert.equal("value" in await unload,row.retired,row.name);
  if(row.cancelReload)worker.cancel();
  finishPreparation.open();
  const staged=await pending;
  if(row.reloaded){
    assert("lease" in staged,row.name);
    staged.lease.commit();
    assert.equal(mounted.get("a"),candidate,row.name);
  }else{
    assert("error" in staged,row.name);
    assert.equal(mounted.get("a"),old.get("a"),row.name);
  }
  if(row.heldRetirement) assert(!reservations.has("b"),row.name);
  finishDisposal.open();
  assert.equal("value" in await unload,row.retired,row.name);
  assert.deepEqual(suppressed,row.retired?row.ids:[],row.name);
  assert.equal(reservations.size,0,row.name);
  if(row.retired)assert(!mounted.has("b"),row.name);
}
db.close();
console.log("Passed eight production browser reload and retirement paths against SQLite");
