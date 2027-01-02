import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {applyPatch} from "diff";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "./bim-spawned-refresh-owner.schema.json";
import vectors from "./bim-spawned-refresh-owner.vectors.json";
const frozen=JSON.parse(await readFile(join(import.meta.dirname,"🗑️generated","bim-candidate-source-1625.json"),"utf8"));
const sourcePath=join(frozen.root,"\u{1f9f0}\uFE0Fframework/\u{1f6cd}\uFE0Fproducts/\u{1f4bb}\uFE0Fos/\u{1f528}\uFE0Fmodules/\u{1f4fa}\uFE0Frenderer/\u{1f9d1}\u200D\u{1f3a8}engine/\u{1f9f1}\uFE0Felements/\u{1f3db}\uFE0FShellHost/\u{1f6eb}\uFE0Fspawned-session/\u{1f536}\uFE0Fdocument-services/\u{1f7e6}\uFE0F.ts"),stage=join(import.meta.dirname,"\u{1f5d1}\uFE0Fgenerated","bim-spawned-refresh-owner-stage-1625-v2");
const sha=(b:Uint8Array|string)=>Bun.SHA256.hash(b,"hex");
async function callback(){
 const descriptor=JSON.parse(await readFile(join(stage,"patch-stage.json"),"utf8")),base=await readFile(sourcePath,"utf8"),patch=await readFile(join(stage,"input.patch"),"utf8");expect(sha(base)).toBe(descriptor.files[0].pre);expect(sha(patch)).toBe(descriptor.patchSha256);const text=applyPatch(base,patch,{fuzzFactor:0});expect(typeof text).toBe("string");expect(sha(text as string)).toBe(descriptor.files[0].post);expect(text).toContain("spawnedWorkspacesRef.current.read(activeSpawned) !== workspace");
 const start=(text as string).indexOf("async (spawned: SpawnedAppEntry, viewState: ViewModel) => {"),end=(text as string).indexOf("\n    [toolRegisters, publishContributions",start);expect(start).toBeGreaterThan(0);expect(end).toBeGreaterThan(start);
 const expression=(text as string).slice(start,end).trim().replace(/,\s*$/u,"");const js=new Bun.Transpiler({loader:"ts"}).transformSync("const pass = "+expression+"; return pass;");
 return (values:Record<string,unknown>)=>new Function(...Object.keys(values),js)(...Object.values(values));
}
function rig(){
 const spawned={id:"s",pluginId:"bim",appId:"editor",instanceId:7},workspace={generation:0,activeModeId:"main",windows:[{id:"a",windowKindId:"plan"},{id:"b",windowKindId:"sheet"}]},state={workspace,focus:"s::a",layout:{owner:"s",mounted:new Set(["s::a","s::b"])},binding:spawned,handle:null as any};
 let contrib=Promise.withResolvers<any>(),refresh=Promise.withResolvers<any>(),entered=Promise.withResolvers<void>(),published=0,applied=0;const app={id:"editor",panelTabs:[]},handle={refreshUi:()=>{entered.resolve();return refresh.promise}};state.handle=handle;
 const values:any={spawnedWorkspacesRef:{current:{read:()=>state.workspace}},spawnedAppsRef:{current:[state.binding]},spawnedIdsRef:{current:["s"]},loadedPluginsRef:{current:[{handle:{pluginId:"bim",...handle},manifest:{apps:[app]}}]},spawnedRefreshLedgerRef:{current:{enter:()=>new Map(),current:()=>true,retire:()=>{}}},scopedLayoutRef:{get current(){return state.layout}},activeWindowIdRef:{get current(){return state.focus}},toolRegisters:{},activeUtilityByWindowIdRef:{current:{}},uiLocale:"en",uiTerminology:"native",writeUtilityRegister:()=>{},builtNodeStoreCacheRef:{current:{}},treeWindowSchedulerRef:{current:{viewStateFields:()=>({})}},
  mergeRecordPreservingIdentity:(_a:any,b:any)=>b,withProgramEntriesV1:(c:any)=>c,spawnedWindowInstanceIdV1:(a:string,b:string)=>a+"::"+b,flattenPanelTabLeaves:()=>[],treeWindowViewFieldsOfProgramV1:()=>({}),spawnedGuestBodyKeyOfV1:()=>({}),spawnedProgramViewStateV1:()=>({}),programInputsV1:()=>({}),sessionProgramsV1:()=>[],publishContributions:()=>contrib.promise,buildUiRefreshRequest:()=>({}),treeRefreshRequestsForOwnersV1:()=>[{}],refreshTreeOwnersV1:()=>{entered.resolve();return refresh.promise},applyUiRefreshResponseToCache:()=>{applied++},pendingWindowUiNode:()=>({activity:"idle"}),applyProgramUtilitiesV1:()=>({}),publishBuiltNodesV1:()=>{published++},dispatch:()=>{published++},programKeyedEntriesV1:()=>({}),publishPanelBodiesV1:()=>[],spawnedPanelBodyKeyV1:(a:string,b:string)=>a+"::"+b};
 return {spawned,state,values,contrib,refresh,entered,get published(){return published},get applied(){return applied}};
}
test("exact staged pass rejects changed ownership after each asynchronous boundary",async()=>{
 expect(new Ajv().compile(schema)(vectors)).toBe(true);const make=await callback();using db=new Database(":memory:");const oracle=db.query("select ?1 = 0 as publish");
 for(const row of vectors.cases){const x=rig(),run=make(x.values)(x.spawned,{});if(row.boundary==="refresh"){x.contrib.resolve({status:"unchanged"});await x.entered.promise}
  if(row.change==="reseed")x.state.workspace={...x.state.workspace};
  if(row.change==="binding")x.values.spawnedAppsRef.current=[];
  if(row.change==="handle")x.values.loadedPluginsRef.current=[{handle:{pluginId:"bim",refreshUi:async()=>({})},manifest:{apps:[{id:"editor",panelTabs:[]}]}}];
  if(row.change==="mount")x.state.layout={...x.state.layout,mounted:new Set(["s::a"])};
  if(row.change==="focus")x.state.focus="s::b";
  if(row.boundary==="contribution")x.contrib.resolve({status:"unchanged"});else x.refresh.resolve({});
  if(row.boundary==="contribution"&&row.change==="none"){await x.entered.promise;x.refresh.resolve({})}
  await run;expect((db.query("select ?1 = 0 as ok").get(row.change==="none"?0:1) as {ok:number}).ok===1).toBe(row.publish);expect(x.published>0,row.name).toBe(row.publish);expect(x.applied>0,row.name).toBe(row.publish);
 }
});

test("real workspace retire and reseed at generation zero cannot publish an old pass",async()=>{
 const {SpawnedWorkspaceStoreV1}=await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪟️spawned-program/🗂️workspace/🟦️.ts"),make=await callback();
 for(const boundary of ["contribution","refresh"]){
  const x=rig(),store=new SpawnedWorkspaceStoreV1(),layout={kind:"stack",children:[{kind:"window",windowKindId:"plan"},{kind:"window",windowKindId:"sheet"}]} as const,kinds=[{id:"plan",bodyKey:"plan"},{id:"sheet",bodyKey:"sheet"}],slot={kind:"ephemeral",slotId:"s"} as const;
  const old=store.seed(x.spawned,slot,layout,kinds,"main");x.values.spawnedWorkspacesRef.current=store;x.state.layout={owner:"s",mounted:new Set(["s::plan","s::sheet"])};x.state.focus="s::plan";const run=make(x.values)(x.spawned,{});
  if(boundary==="refresh"){x.contrib.resolve({status:"unchanged"});await x.entered.promise}
  expect(store.retire(x.spawned)).toBe(true);const replacement=store.seed(x.spawned,slot,layout,kinds,"main");expect(replacement.generation).toBe(old.generation);expect(replacement).not.toBe(old);
  if(boundary==="contribution")x.contrib.resolve({status:"unchanged"});else x.refresh.resolve({});await run;expect(x.published).toBe(0);expect(x.applied).toBe(0);
 }
});

test("frozen rebase contains only the original v2 guard and has no reviewed layer overlap",async()=>{
 const {diffLines}=await import("diff"),{repairedSuccessorSourceLayersV1}=await import("./bim-repaired-release-layers.ts"),g=join(import.meta.dirname,"🗑️generated"),selection=JSON.parse(await readFile(join(g,"bim-release-selection-r09.json"),"utf8")),layers=repairedSuccessorSourceLayersV1(import.meta.dirname,selection.reviewPin),target=JSON.parse(await readFile(join(stage,"patch-stage.json"),"utf8")).files[0].path;
 for(const row of [...layers.slice(0,5),layers[6]!]){const bytes=await readFile(row.review);expect(sha(bytes)).toBe(row.reviewPin);expect(JSON.parse(bytes.toString()).changes.some((x:any)=>x.path===target)).toBe(false)}
 const review=await readFile(join(g,"bim-schedule-successor-034c02bfc5e7f458d05c.json"));expect(sha(review)).toBe("034c02bfc5e7f458d05ca3e0e7a8c598c603bd320d0de32dcb945b1a0cd3a087");expect(JSON.parse(review.toString()).changes.some((x:any)=>x.path===target)).toBe(false);
 const oldDir=join(g,"bim-spawned-refresh-owner-stage-v2"),oldMeta=JSON.parse(await readFile(join(oldDir,"patch-stage.json"),"utf8")),live=await readFile(resolve(target),"utf8"),frozenSource=await readFile(sourcePath,"utf8");expect(sha(live)).toBe(oldMeta.files[0].pre);
 const old=applyPatch(live,await readFile(join(oldDir,"input.patch"),"utf8"),{fuzzFactor:0}),next=applyPatch(frozenSource,await readFile(join(stage,"input.patch"),"utf8"),{fuzzFactor:0});expect(typeof old).toBe("string");expect(typeof next).toBe("string");
 const changes=(a:string,b:string)=>diffLines(a,b).filter(x=>x.added||x.removed).map(x=>({kind:x.added?"+":"-",value:x.value}));const normalized=(next as string).replace("activeWindowId, activeWindowIdRef, shellStateRef,","activeWindowIdRef, shellStateRef,").replace("  const scopedFocus = activeWindowId !== null && scopedLayout?.mounted.has(activeWindowId) ? activeWindowId : null;\n  const scopedLayoutKey = scopedLayout === null ? null : JSON.stringify([scopedLayout.owner, scopedLayout.generation, [...scopedLayout.mounted].sort(), scopedFocus]);","  const scopedLayoutKey = scopedLayout === null ? null : JSON.stringify([scopedLayout.owner, scopedLayout.generation, [...scopedLayout.mounted].sort()]);");expect(normalized).not.toBe(next);expect(changes(frozenSource,normalized)).toEqual(changes(live,old as string));
});
