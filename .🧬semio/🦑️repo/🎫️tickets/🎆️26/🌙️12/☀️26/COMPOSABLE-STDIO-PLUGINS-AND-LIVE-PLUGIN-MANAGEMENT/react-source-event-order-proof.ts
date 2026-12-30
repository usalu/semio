import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";
import cases from "./react-source-event-order.cases.json";
const engine = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/", import.meta.url);
const shell = new URL("🧱️elements/🏛️ShellHost/🎮️focus-and-input/⌨️registers-and-context-menu/🟦️.tsx", engine);
const source = await readFile(shell, "utf8");
const start = source.lastIndexOf("  useEffect(() => {", source.indexOf("const registryIds = new Set"));
const end = source.indexOf("\n\n  useEffect(() => { sourceWorkWakeRef.current()", start);
assert(start >= 0 && end > start);
const transpile = (text: string) => new Bun.Transpiler({ loader: "ts" }).transformSync(text);
const names = ["useEffect", "registry", "extensionRegistry", "pluginInstallConcurrency", "suppressedPluginIdsRef", "loadedPluginsRef", "pluginArtifactRebuiltAtRef", "pluginModuleUrlByIdRef", "pluginAvailabilityRouteV1", "reloadPlugin", "installPlugin", "uninstallPlugin", "pluginSource", "pluginSourceActionsV1", "pluginOpInFlightRef", "sameGroupSourceUrlV1", "sessionRef", "sourceWorkWakeRef", "sourcePrimaryPluginIdRef", "captureProgramRetirementOwnersV1", "hasRequiredPluginDependent", "localPluginDependencyNodes", "pluginHandleHasActiveWorkV1", "onPluginHandleWorkIdleV1", "sourceInputsRef"];
const activateEffect = new Function(...names, transpile(source.slice(start, end)));
const activate = (...args: any[]) => activateEffect(...args, {current:null}, {current:()=>{}}, {current:"host"}, ()=>[], ()=>false, ()=>[], ()=>false, ()=>()=>{}, {current:{registry:args[1],extensionRegistry:args[2],pluginOpInFlightRef:args[14],suppressedPluginIdsRef:args[4],loadedPluginsRef:args[5],sessionRef:{current:null},pluginModuleUrlByIdRef:args[7],pluginArtifactRebuiltAtRef:args[6],installPlugin:args[10],reloadPlugin:args[9],uninstallPlugin:args[11]}});
const {pluginSourceActionsV1} = await import(new URL("🧱️elements/🛠️ShellHelpers/🧩️extension-lifecycle/🟦️.ts", engine).href);
const {sameGroupSourceUrlV1}=await import(new URL("🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/group-entries.ts",engine).href);
const routeText = await readFile(new URL("🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx", engine), "utf8");
const routeStart = routeText.indexOf("export function pluginAvailabilityRouteV1");
const routeEnd = routeText.indexOf("\n}", routeStart) + 2;
const route = new Function(transpile(routeText.slice(routeStart, routeEnd).replace("export ", "")) + "\nreturn pluginAvailabilityRouteV1;")();
const {PluginOperationSetV1} = await import(new URL("🧱️elements/🏛️ShellHost/🧵️backbone-worker/🔧️plugin-install-state/🔀️operations/🟦️.ts", engine).href);
const db = new Database(":memory:");
db.exec("CREATE TABLE events (event_order INTEGER PRIMARY KEY, kind TEXT, id TEXT, revision INTEGER)");
const latest = db.query("SELECT kind, id, revision FROM events WHERE id = 'video' AND (kind = 'removed' OR event_order > (SELECT coalesce(max(event_order), 0) FROM events WHERE id = 'video' AND kind = 'removed')) ORDER BY (kind = 'built') DESC, revision DESC, event_order DESC LIMIT 1");
const record = db.prepare("INSERT INTO events(kind, id, revision) VALUES (?,?,?)");
for (const row of cases) {
  db.exec("DELETE FROM events");
  for (const [kind,id,revision] of row.events) record.run(kind,id,revision);
  assert.deepEqual(Object.values(latest.get() as object), row.last, row.name);
  const loaded = {current: [] as {handle:{pluginId:string}}[]};
  const stamps = {current:new Map<string,number>()};
  const events:string[] = [];
  const operations = new PluginOperationSetV1();
  if (row.heldByManual) operations.add("video");
  let receive!:(event:object)=>void;
  let close!:()=>void;
  let release!:()=>void;
  const held = new Promise<void>(resolve => { release = resolve; });
  const put = async (label:string, id:string, revision:number, signal?:AbortSignal, intent?:{selectedPluginIds:Set<string>}) => {
    assert.equal(intent?.selectedPluginIds.size,0);
    events.push(`${label}:${id}:${revision}`);
    if (events.length === 1) await held;
    if (signal?.aborted) return;
    if (!loaded.current.some(entry => entry.handle.pluginId === id)) loaded.current.push({handle:{pluginId:id}});
    stamps.current.set(id,revision);
  };
  const remove = async (id:string, signal?:AbortSignal, origin?:string) => {
    assert.equal(origin,"source");
    if (signal?.aborted) return;
    events.push(`retire:${id}`);
    loaded.current = loaded.current.filter(entry => entry.handle.pluginId !== id);
    stamps.current.delete(id);
  };
  activate((effect:()=>()=>void)=>{close = effect();}, [{pluginId:"video"},{pluginId:"text"}],[],()=>1,
    {current:new Set()}, loaded, stamps, {current:new Map()}, route, put.bind(null,"reload"), put.bind(null,"install"), remove,
    {async list(){return []},subscribe(listener:(event:object)=>void){receive=listener;return ()=>{};}}, pluginSourceActionsV1, {current:operations},sameGroupSourceUrlV1);
  for (const [kind,pluginId,rebuiltAt] of row.events) receive({kind,pluginId,rebuiltAt:rebuiltAt ?? undefined});
  if (row.heldByManual) {
    await Promise.resolve();
    assert.deepEqual(events,[],row.name);
    operations.delete("video");
  }
  if (row.closeBeforeRelease) close();
  release();
  await new Promise(resolve => setTimeout(resolve, 0));
  if (!row.closeBeforeRelease) close();
  if (row.closeBeforeRelease) assert.equal(loaded.current.length,0,row.name);
  assert.deepEqual(events,row.expected,row.name);
  assert.equal(stamps.current.get("video") ?? null,row.resident,row.name);
}
{
  const operations = new PluginOperationSetV1(), loaded = {current:[{handle:{pluginId:"video"}}]}, stamps = {current:new Map([["video",10]])}, urls = {current:new Map([["video","/v1"]])};
  const events:string[]=[];let receive!:(event:object)=>void,close!:()=>void,release!:()=>void;
  const held=new Promise<void>(resolve=>{release=resolve});
  const reload=async (_id:string,_stamp:number,signal:AbortSignal,intent:{announcedModule:{moduleUrl:string};isSelectionCurrent:()=>boolean})=>{
    events.push(`prepare:${intent.announcedModule.moduleUrl}`);
    if(intent.announcedModule.moduleUrl==="/v2")await held;
    if(signal.aborted||!intent.isSelectionCurrent())return;
    urls.current.set("video",intent.announcedModule.moduleUrl);events.push(`commit:${intent.announcedModule.moduleUrl}`);
  };
  activate((effect:()=>()=>void)=>{close=effect()},[{pluginId:"video"}],[],()=>1,{current:new Set()},loaded,stamps,urls,route,reload,async()=>{},async()=>{},
    {async list(){return []},subscribe(listener:(event:object)=>void){receive=listener;return()=>{}}},pluginSourceActionsV1,{current:operations},sameGroupSourceUrlV1);
  receive({kind:"built",pluginId:"video",rebuiltAt:10,moduleUrl:"/v2"});await Promise.resolve();
  receive({kind:"built",pluginId:"video",rebuiltAt:10,moduleUrl:"/v3"});release();
  await new Promise(resolve=>setTimeout(resolve,0));close();
  assert.deepEqual(events,["prepare:/v2","prepare:/v3","commit:/v3"]);
}
{
  const operations=new PluginOperationSetV1(), loaded={current:[{handle:{pluginId:"video"}}]}, stamps={current:new Map([["video",10]])}, urls={current:new Map([["video","/package"]])};
  const events:string[]=[];let receive!:(event:object)=>void,close!:()=>void;
  activate((effect:()=>()=>void)=>{close=effect()},[],[],()=>1,{current:new Set()},loaded,stamps,urls,route,
    async(_id:string,_stamp:unknown,_signal:unknown,intent:{announcedModule:{moduleUrl:string}})=>{events.push(`fallback:${intent.announcedModule.moduleUrl}`)},async()=>{},async()=>{events.push("retire")},
    {async list(){return [{pluginId:"video",moduleUrl:"/catalog"}]},subscribe(listener:(event:object)=>void){receive=listener;return()=>{}}},pluginSourceActionsV1,{current:operations},sameGroupSourceUrlV1);
  receive({kind:"removed",pluginId:"video"});await new Promise(resolve=>setTimeout(resolve,0));close();
  assert.deepEqual(events,["fallback:/catalog"]);
}
db.close();
console.log("Passed source event order and exact same-time generation replacement using the production effect and SQLite");
