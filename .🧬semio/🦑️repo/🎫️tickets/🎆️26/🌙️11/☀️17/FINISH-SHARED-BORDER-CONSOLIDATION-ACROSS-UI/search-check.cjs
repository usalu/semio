const ts=require("typescript"),fs=require("fs"),assert=require("node:assert/strict");
const [route,fixture]=process.argv.slice(2);
const source=fs.readFileSync(route,"utf8");
const mod=ts.createSourceFile(route,source,ts.ScriptTarget.Latest);
const script=mod.statements.find(n=>n.name?.text==="windowSearchCommandsV1").getText(mod);
const output={};
new Function("exports",ts.transpileModule(script,{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText)(output);
const vector=JSON.parse(fs.readFileSync(fixture));
for(const [i,id] of vector.windows.entries()){
 const calls=[];
 const rows=vector.rows.map(row=>({...row,label:row.id,onSelect:()=>calls.push(row.ownerWindowId??row.id)}));
 for(const item of output.windowSearchCommandsV1(rows,id))item.onSelect();
 assert.deepEqual(calls,vector.expected[i]);
}
console.log("Passed window search dispatch vectors");
const itemsPath=process.argv[4];
const itemsSource=ts.createSourceFile(itemsPath,fs.readFileSync(itemsPath,"utf8"),ts.ScriptTarget.Latest);
const hook=itemsSource.statements.find(n=>n.name?.text==="useSearchItems").getText(itemsSource);
const busFile="🧰️framework/🔨️modules/🎯️action-bus/🟦️.ts";
const readModule=(file,dependencies={})=>{
 const result={};
 const js=ts.transpileModule(fs.readFileSync(file,"utf8"),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ESNext}}).outputText;
 new Function("require","exports",js)(id=>dependencies[id]??readModule(require("node:path").resolve(require("node:path").dirname(file),id)),result);
 return result;
};
const {resolveWindowPaneActionsV1,resolveWindowActions}=readModule(busFile);
const ports={useMemo:f=>f(),flattenPanelTabLeaves:()=>[],resolveWindowPaneActionsV1,resolveWindowActions,actionRequiresStagedForm:def=>def.staged,resolveAppLabel:(_,kind,id)=>id,resolveManifestLabel:s=>s,declaredLabelWordsV1:s=>[s],actionDescriptionText:()=>"",ribbonParentLabel:s=>s,documentLibraryMenuEntriesV1:()=>[],shellLabel:s=>s,React:require("react"),Icon:()=>null};
new Function("exports",...Object.keys(ports),ts.transpileModule(hook,{fileName:"hook.tsx",compilerOptions:{jsx:ts.JsxEmit.React,module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText)(output,...Object.values(ports));
const kind={id:"canvas",actions:[...vector.excludedActions,{id:"zoom",inPalette:true},{id:"align",inPalette:true,staged:true}]};
const table={id:"table",actions:[{id:"sort",inPalette:true}]};
const events=[];
const opts={session:{app:{windowKinds:[],controllerId:"host"}},focusedApp:{windowKinds:[kind,table],controllerId:"guest"},searchWindows:new Map([["canvas",kind],["canvas.copy",kind],["table",table]]),keysByActionId:new Map(),resolvedCommands:[],dispatch:e=>events.push(e),onAction:e=>events.push(e),historyUndoBlock:null,historyRedoBlock:null};
for(const id of ["canvas.copy","canvas","table",null]){
 const {searchItems,commandSearchItems}=output.useSearchItems({...opts,activeWindowId:id});
 const rows=searchItems.filter(row=>row.id.startsWith("window-action."));
 assert.deepEqual(rows.map(row=>row.id),id===null?[]:id==="table"?["window-action.sort"]:["window-action.zoom","window-action.align"]);
 if(!id)continue;
 rows[0].onSelect();
 assert.deepEqual(events.pop(),{controllerId:"guest",args:{windowId:id},action:id==="table"?"sort":"zoom"});
 const staged=output.windowSearchCommandsV1(commandSearchItems,"canvas.copy").find(row=>row.id==="window-action.align");
 staged.onSelect();
 assert.deepEqual(events.splice(-2),[{type:"SET_ACTION_PANE_FOLDED",windowId:"canvas.copy",value:false},{type:"SET_ACTION_PANE_EXPANDED",windowId:"canvas.copy",value:"align"}]);
}
console.log("Passed focused palette, guest controller and staged sibling form dispatch");
const peerScript=mod.statements.find(n=>n.name?.text==="otherWindowToolCommandsV1").getText(mod);
new Function("exports",ts.transpileModule(peerScript,{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText)(output);
const calls=[];
const peers=vector.peers.map(({windowId,sessionActive,id,label})=>({windowId,title:windowId,engagement:{sessionActive,possibleEngagements:[{id,label,action:{action:id}}]},run:()=>calls.push(windowId)}));
for(const tool of output.otherWindowToolCommandsV1(undefined,peers))tool.onSelect();
assert.deepEqual(calls,vector.toolOwners);
console.log("Passed peer tools and live option isolation");
const panel=fs.readFileSync(process.argv[5],"utf8");
const owners=panel.slice(panel.indexOf("  const spawned ="),panel.indexOf("  const { searchItems,"));
const host={session:{app:opts.focusedApp},hostMode:false,activeSpawnedApp:null,activeSpawnedEntry:null,focusedSpawnedId:null,extraWindowInstances:[{id:"canvas.copy",windowKindId:"canvas"}],mountedWindowIds:new Set(["canvas.copy","table","unknown"]),useMemo:f=>f()};
const project=context=>new Function(...Object.keys(context),ts.transpileModule(owners,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+"\nreturn searchWindows;")(...Object.values(context));
assert.deepEqual([...project(host)],[["canvas.copy",kind],["table",table]]);
const guest={...host,hostMode:true,activeSpawnedApp:opts.focusedApp,activeSpawnedEntry:{id:"guest"},focusedSpawnedId:"guest",mountedWindowIds:new Set(["guest/canvas.copy","guest/closed"]),spawnedWindowInstanceIdV1:(id,w)=>id+"/"+w,core:{spawnedWorkspacesRef:{current:{read:()=>({windows:host.extraWindowInstances})}}}};
assert.deepEqual([...project(guest)],[["guest/canvas.copy",kind]]);
console.log("Passed primary and guest mounted-window projections");
