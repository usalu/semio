import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {requiredDependencies} from "@semio-tech/framework";
import {Database} from "bun:sqlite";
import announcedCases from "./react-announced-install.cases.json";
const base="/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle";
const {admitsPluginCandidate,localPluginDependencyNodes,reservePluginPrerequisites,withPluginDependency,pluginSuppressionFor}=await import(base+"/candidate-dependencies.ts");
const {upsertLoadedProgramV1}=await import("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/♻️slice-reducers/🟦️.ts");
const text=await readFile(base+"/🧱️lifecycle-state-and-install/🟦️.ts","utf8");
const start=text.indexOf("  const installPlugin = useCallback("), end=text.indexOf("\n\n  /**",start);
assert(start>=0&&end>start);
const js=new Bun.Transpiler({loader:"ts"}).transformSync(text.slice(start,end)+"\nreturn installPlugin;");
const names=["useCallback","pluginOpInFlightRef","suppressedPluginIdsRef","loadedPluginsRef","pluginInstallAbortsRef","hubPluginSource","registry","pluginSource","dispatch","notePluginInstallProgress","preparePluginModuleResilient","requiredDependencies","withPluginDependency","admitsPluginCandidate","localPluginDependencyNodes","reservePluginPrerequisites","pluginSuppressionFor","upsertLoadedProgramV1","pluginModuleUrlByIdRef","recordPluginArtifactRebuiltAt","pluginShouldEstablishSession","primaryPluginId","sessionRef","establishPrimaryWithShardRetry","appId"];
const ctor=new Function(...names,js);
let resolve!:()=>void; let gate=Promise.resolve(); let fail=false; let rootFail=false; let beforeRootAcquire=async()=>{}; const suppressed={current:new Set(["root","dep"])}; const loaded={current:[] as any[]}; const operations={current:new Set<string>()}; let disposed=0;
const candidate=(id:string)=>({pluginId:id,manifest:{pluginId:id,version:"1.0.0",apps:[],dependencies:id==="root"?[{pluginId:"dep",version:"=1.0.0"}]:[]},dispose:async()=>{disposed++}});
let rootModule = "root";
const source={list:async()=>[],acquireModule:async(id:string,_stamp?:number,options?:{expectedModuleUrl?:string})=>{
  if(id==="root") {
    await beforeRootAcquire();
    if(options?.expectedModuleUrl !== undefined && options.expectedModuleUrl !== rootModule) throw Error("announced generation has changed");
  }
  if(id==="dep"){await gate;if(fail)throw Error("unavailable")}
  return {moduleUrl:id==="root"?rootModule:id,rebuiltAt:1};
}};
const fn=ctor((f:any)=>f,operations,suppressed,loaded,{current:new Map()},null,[{pluginId:"root"},{pluginId:"dep"}],source,()=>{},()=>{},async(id:string)=>({handle:candidate(id),publish:()=>{if(id === "root" && rootFail) throw Error("publish refused")}}),requiredDependencies,withPluginDependency,admitsPluginCandidate,localPluginDependencyNodes,reservePluginPrerequisites,pluginSuppressionFor,upsertLoadedProgramV1,{current:new Map()},()=>{},()=>false,"host",{current:null},async()=>{},undefined);
assert.equal(await fn("root",undefined,undefined,{selectedPluginIds:new Set(["root"])}),"failed");
assert.equal(loaded.current.length,0);
assert.deepEqual([...suppressed.current].sort(),["dep","root"]);
disposed=0;
gate=new Promise<void>(r=>resolve=r);
let pending=fn("root",undefined,undefined,{selectedPluginIds:new Set(["root","dep"])}); await new Promise(r=>setTimeout(r,0)); assert.deepEqual([...suppressed.current].sort(),["dep","root"]); fail=true;resolve();assert.equal(await pending,"failed");assert.deepEqual([...suppressed.current].sort(),["dep","root"]);assert.equal(loaded.current.length,0);assert.equal(disposed,1);
fail=false;gate=Promise.resolve();rootFail=true;assert.equal(await fn("root",undefined,undefined,{selectedPluginIds:new Set(["root","dep"])}),"failed");assert.deepEqual([...suppressed.current],["root"]);assert.deepEqual(loaded.current.map((x:any)=>x.handle.pluginId),["dep"]);
rootFail=false;assert.equal(await fn("root",undefined,undefined,{selectedPluginIds:new Set(["root","dep"])}),"loaded");assert.deepEqual([...suppressed.current],[]);assert.deepEqual(loaded.current.map((x:any)=>x.handle.pluginId),["dep","root"]);
loaded.current=loaded.current.filter(entry=>entry.handle.pluginId==="dep");
let startRoot!:()=>void; let resumeRoot!:()=>void;
const rootAcquiring=new Promise<void>(resolve=>{startRoot=resolve});
const heldRoot=new Promise<void>(resolve=>{resumeRoot=resolve});
beforeRootAcquire=async()=>{startRoot(); await heldRoot};
pending=fn("root",undefined,undefined,{selectedPluginIds:new Set()});
await rootAcquiring; suppressed.current.add("root"); resumeRoot();
assert.equal(await pending,"failed");
assert.equal(suppressed.current.has("root"),true);
assert.deepEqual(loaded.current.map(entry=>entry.handle.pluginId),["dep"]);
suppressed.current.delete("root");
let selectionValid=true;
let beginSelection!:()=>void; let resumeSelection!:()=>void;
const selectionAcquiring=new Promise<void>(resolve=>{beginSelection=resolve});
const heldSelection=new Promise<void>(resolve=>{resumeSelection=resolve});
beforeRootAcquire=async()=>{beginSelection(); await heldSelection};
pending=fn("root",undefined,undefined,{selectedPluginIds:new Set(["root"]),isSelectionCurrent:()=>selectionValid});
await selectionAcquiring; selectionValid=false; resumeSelection();
assert.equal(await pending,"failed");
assert.deepEqual(loaded.current.map(entry=>entry.handle.pluginId),["dep"]);
const db = new Database(":memory:");
try {
  const expected = db.query("SELECT CASE WHEN ?1 = 'root' AND ?2 <> ?3 THEN 'failed' ELSE 'loaded' END AS outcome");
  for (const row of announcedCases) {
    loaded.current = loaded.current.filter(entry => entry.handle.pluginId === "dep");
    rootModule = row.available;
    const outcome = await fn("root", undefined, undefined, { selectedPluginIds: new Set(), announcedModule: { pluginId: row.announced, moduleUrl: row.url } });
    assert.equal(outcome, row.outcome);
    assert.equal(outcome, (expected.get(row.announced, row.url, row.available) as { outcome: string }).outcome);
    assert.equal(loaded.current.some(entry => entry.handle.pluginId === "root"), row.outcome === "loaded");
  }
} finally { db.close(); }
console.log("PASS actual install callback preserves manual suppression and checks the current group at publication");
