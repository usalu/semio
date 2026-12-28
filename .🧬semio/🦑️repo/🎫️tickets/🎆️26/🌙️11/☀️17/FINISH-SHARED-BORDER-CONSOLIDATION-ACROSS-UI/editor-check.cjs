const fs = require("node:fs");
const path = require("node:path");
const ts = require("typescript");
const assert = require("node:assert/strict");
const Ajv = require("ajv");
const read = file => fs.readFileSync(file, "utf8");
const fixture = file => JSON.parse(read(file));
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements";
const helpers = root + "/🛠️ShellHelpers";
const tree = root + "/🎛️UtilityTree";
const palette = fixture(tree + "/🧪️tests/🧫️fixtures/📐️bounded-palette/🔣️.json");
const roster = fixture(helpers + "/🧪️tests/🧫️fixtures/🧰️utility-roster.json");
function functions(file, names, context = {}) {
  const src = ts.createSourceFile(file,read(file),ts.ScriptTarget.Latest);
  assert.deepEqual(src.parseDiagnostics.map(d => d.messageText), []);
  const body = src.statements.filter(s => ts.isFunctionDeclaration(s) && names.includes(s.name.text)).map(s => s.getText(src)).join("\n");
  const js = ts.transpileModule(body,{compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.CommonJS}}).outputText;
  return Function("exports",...Object.keys(context),js+"\nreturn {"+names.join(",")+"}")({},...Object.values(context));
}
const {resolveUtilities} = functions(helpers+"/🌳️tree-windows/🟦️.tsx",["resolveUtilities"]);
const registered = new Ajv().compile({enum:roster.app.utilities});
for(const row of roster.cases) {
  const kind = roster.app.windowKinds.find(k => k.id===row.windowKindId);
  assert.deepEqual([...new Set(kind.utilities.filter(id=>registered(id)))],row.expected);
  assert.deepEqual(resolveUtilities({utilities:roster.app.utilities.map(id=>({id}))},kind).map(u=>u.id),row.expected);
}
const {selectionMethodUtilityId,enabledUtilityToggleIds} = functions(helpers+"/🪟️window-panes/🪛️utility-bar-options/🟦️.tsx",["selectionMethodUtilityId","enabledUtilityToggleIds"]);
const row=palette.enabledMethods;
assert.deepEqual(enabledUtilityToggleIds([{kind:"toggle",id:row.available},{kind:"toggle",id:row.disabled,disabled:true},{kind:"collection",disabled:true,children:[{kind:"toggle",id:row.hiddenByGroup}]}]),row.expected);
for(const row of palette.windowMethods) for(const key of ["rectangle","lasso"]) assert.equal(selectionMethodUtilityId(key,row.ids)??null,row[key]);
const {createShellScope} = functions("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🐚️ShellScope/🟦️.tsx",["createShellScope","createSelectionModeStore"],{createShellI18nInstance:()=>({})});
const {source,other,mode,untouched,events} = palette.isolation;
const scope = createShellScope({shellId:"first"});
const calls=[0,0];
const stop=[source,other].map((id,i)=>scope.selection(id).subscribe(()=>calls[i]++));
scope.selection(source).set(mode);
scope.selection(source).set(mode);
assert.equal(scope.selection(source).get(),mode);
assert.equal(scope.selection(other).get(),untouched);
assert.equal(createShellScope({shellId:"second"}).selection(source).get(),untouched);
stop.forEach(f=>f());
scope.selection(source).set(untouched);
assert.deepEqual(calls,events);
scope.selection(source).set(mode);
scope.selection(other).set("subtractive");
scope.retireSelections(id=>id===source);
assert.equal(scope.selection(source).get(),palette.isolation.retired);
assert.equal(scope.selection(other).get(),"subtractive");
const {findSetActiveUtilityDescriptor} = functions(tree+"/🟦️.tsx",["findSetActiveUtilityDescriptor"],{SET_ACTIVE_UTILITY_ACTION_ID:"setActiveUtility"});
const {pressed,generation,otherGeneration}=palette.fold;
const leaf=(id,expectedGeneration)=>({kind:"toggle",id,onChange:{action:"setActiveUtility",args:{expectedGeneration}}});
assert.equal(findSetActiveUtilityDescriptor([leaf("another",otherGeneration),{kind:"collection",children:[leaf(pressed,generation)]}],pressed).args.expectedGeneration,generation);
console.log("Passed utility rosters, methods, shell and window isolation, notification and fold checks");
const host=root+"/🏛️ShellHost";
const selectionCases=fixture("🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/🎯️window-selection.json");
const busApi=functions("🧰️framework/🔨️modules/🎯️action-bus/🟦️.ts", ["windowKindHasSelection","windowAcceptsAppAction","resolveWindowActions"],{INTERACTION_VERB_IDS:new Set(selectionCases.verbs)});
const {undeclaredActionDiagnostic}=functions(helpers+"/🔩️plumbing/🆔️action-ids/🟦️.ts",["undeclaredActionDiagnostic"],{...busApi,FRAMEWORK_RESERVED_ACTION_IDS:new Set(["undo"])});
for(const kind of selectionCases.app.windowKinds){
  const app=selectionCases.app;
  const offered=new Ajv().compile({enum:selectionCases.offered[kind.id]});
  assert.deepEqual(busApi.resolveWindowActions(app,kind).map(item=>item.id).sort(),[...selectionCases.offered[kind.id]].sort());
  for(const entry of [...app.actions,...app.windowKinds.flatMap(item=>item.actions)]){
    assert.equal(undeclaredActionDiagnostic("selection",entry.id,app.windowKinds,kind.id,app.actions)===null,offered(entry.id));
  }
}
console.log("Passed window selection menu and dispatch parity");
const windows=[{id:"generation3d-generations",actions:[{id:"addGeneration"}]},{id:"procedural-main",actions:[{id:"nodeGraphEdit"}]}];
const owns=new Ajv().compile({enum:windows.flatMap(kind=>kind.actions.map(action=>[kind.id,action.id]))});
const suites=path.dirname(root)+"/🧪️tests/";
for(const {action,target,allowed} of fixture(suites+"📖️procedural-descriptors/dispatch.cases.json")){
  assert.equal(owns([target,action]),allowed);
  const window=windows.find(kind=>kind.id===target);
  assert.equal(!!window && busApi.resolveWindowActions({windowKinds:windows,actions:[{id:action}]},window).some(item=>item.id===action),allowed);
  assert.equal(undeclaredActionDiagnostic("test",action,windows,target,[{id:action}])===null,allowed);
}
const ledger=functions(host+"/🎯️input-ledger/🟦️.ts",["inputActionWindowV1"]);
const spawned=functions(host+"/🪟️spawned-program/🟦️.ts",["spawnedIdOfWindowInstanceV1","spawnedProgramViewStateV1","programModeIdV1"],{SPAWNED_WINDOW_SEPARATOR:"::"});
const {resolveDispatchTarget}=functions(host+"/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts",["resolveDispatchTarget"],{...ledger,...spawned,SET_ACTIVE_TOOL_ACTION_ID:"setActiveTool"});
const entry={id:"workbook-2",pluginId:"xlsx",appId:"editor",instanceId:42};
const ports={hostMode:true,panel:{spawnedApps:[entry]},loadedPlugins:[{handle:{pluginId:"xlsx"},manifest:{apps:[{id:"editor",controllerId:"xlsx-editor"}]}}],session:{pluginId:"home",app:{id:"home",controllerId:"home"},instanceId:1,viewState:{}},spawnedIdsRef:{current:[entry.id]},contributorInstancesRef:{current:new Map()}};
for(const row of fixture(suites+"🪟️spawned-layout-projection/scope.cases.json")){
  const commandAddress=row.command?{owner:{app:{pluginId:row.plugin,appId:row.app}},commandId:row.action}:undefined;
  const result=resolveDispatchTarget({...ports,activeWindowIdRef:{current:row.focus},action:{controllerId:row.controller,action:row.action,commandAddress}});
  assert.deepEqual([result.targetSession.instanceId,result.hostWindowId??null],[row.instance,row.window]);
}
console.log("Passed action owner and app command, tool, utility and action routing checks");

const cells = functions(root+"/🏛️ShellHost/🎯️input-ledger/🟦️.ts", ["createToolRegistersV1","createVersionedRegisterV1"]).createToolRegistersV1();
const steps = fixture("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🪟️spawned-layout-projection/tool-registers.json");
const oracle = new Map();
for(const step of steps){
  if(step.retire){
    oracle.delete(step.app);
    cells.retain(new Set(oracle.keys()));
  }else{
    const prior=oracle.get(step.app)??{value:null,generation:0};
    if(prior.generation===step.expected) oracle.set(step.app,{value:step.tool,generation:prior.generation+Number(step.tool!==prior.value)});
    cells.forApp(step.app).write(step.tool,step.expected);
  }
  const expected={value:step.value,generation:step.generation};
  assert(new Ajv().compile({const:expected})(oracle.get(step.app)??{value:null,generation:0}));
  assert.deepEqual(cells.forApp(step.app).read(),expected);
}
console.log("Passed app tool register isolation, stale generation and retirement");
const ledgerApi=functions(root+"/🏛️ShellHost/🎯️input-ledger/🟦️.ts",["resolveUtilityActivationV1","expectedGenerationFromArgsV1"]);
const {handleSetActiveToolAction}=functions(root+"/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🧰️utility-and-tool-activation/🟦️.ts",["handleSetActiveToolAction"],ledgerApi);
(async()=>{
 const toolCell=cells.forApp("background");
 const fire=(toolId,expectedGeneration=0)=>handleSetActiveToolAction({
   target:{session:{app:{id:"draw",tools:[{id:"pen"}]}}},toolCell,focused:false,
   action:{args:{toolId,expectedGeneration}},loadedPlugins:[],writeToolRegister:(v,g,cell)=>cell.write(v,g),
   applied:()=>"applied",refuse:reason=>reason
 });
 assert.equal(await fire("foreign"),"undeclared-action");
 assert.equal(await fire(undefined),"undeclared-action");
 assert.equal(await fire("pen"),"applied");
 assert.equal(await fire("pen"),"stale-generation");
 assert.equal(toolCell.read().value,"pen");
 assert.equal(await fire("",1),"applied");
 assert.equal(toolCell.read().value,null);
 console.log("Passed background activation, rejection and clearing checks");
})().catch(err=>{console.error(err);process.exitCode=1;});

const keys=fixture("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⌨️history-key-route/shortcut-owners.json");
const commands=functions("🧰️framework/🔨️modules/🛂️manifest/🔁️host-effects-choices-and-fault-notices/🟦️.ts",["resolveProgramCommandAddressV1"]);
const invocations=functions("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📨️program-invocation/🟦️.ts",["withDeclaredCommandAddressV1"],commands);
for(const row of keys.cases){
 const activeModeId=spawned.programModeIdV1(keys.app,row.mode);
 assert.equal(activeModeId,row.expectedMode);
 const bound=invocations.withDeclaredCommandAddressV1({action:row.action},{pluginId:keys.pluginId,app:keys.app,activeModeId});
 assert(new Ajv().compile({const:row.owner})(bound.commandAddress?.owner??null));
}
console.log("Passed app and mode shortcut address checks");
const keySource=ts.createSourceFile("keys.tsx",read(host+"/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx"),ts.ScriptTarget.Latest);
let callback;
function walk(node){
 if(ts.isVariableDeclaration(node)&&node.name.getText(keySource)==="handleAppKeydown")callback=node.initializer.arguments[0];
 ts.forEachChild(node,walk);
}
walk(keySource);
const keyJs=ts.transpileModule("const keydown="+callback.getText(keySource),{compilerOptions:{target:ts.ScriptTarget.ESNext}}).outputText;
const nil=()=>null, no=()=>false, now=f=>f();
const focusedApp={...keys.app,controllerId:"draw-editor",windowKinds:[{id:"canvas",actions:[]}],modes:[{...keys.app.modes[1],tools:["pencil"]}],tools:[{id:"pencil",keys:"p"}],keybindings:["save","snap"].map(action=>({keys:action,action:{controllerId:"draw-editor",action}}))};
const dispatched=[];
const heldApi={};
const keyChainApi=functions(host+"/⛓️key-chain/🟦️.ts",["createKeyChainV1"]);
Function("exports","require",ts.transpileModule(read(host+"/⏸️held-command/🟦️.ts"),{compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.CommonJS}}).outputText)(heldApi,id=>{assert.equal(id,"../⛓️key-chain/🟦️.ts");return keyChainApi});
const UTILITY_CHOICE_MARK_V1=Symbol("choice");
let issued=0;
const intent=functions(host+"/🎯️requested-utility/🙋️author-choice/🟦️.ts",["noteAuthorUtilityIntentV1"],{choices:new WeakMap(),nextCanvasInputOrderV1:()=>++issued});
const env={...intent,UTILITY_CHOICE_MARK_V1,held:heldApi.createShellKeyboardV1().held,
 showTransientNotice:nil,keybindingUnownedTextV1:nil,uiLocale:"en",formatKeybindingShortcut:nil,KEYBINDING_UNOWNED_CODE:"unowned",...heldApi,...commands,...busApi,...invocations,...functions("🧰️framework/🔨️modules/🎯️action-bus/🟦️.ts",["resolveModeTools"]),
 ...functions(host+"/⌨️window-scope/🟦️.ts",["resolveKeybindingTargetWindowV1","routeAppKeybindingV1","resolveUtilityChordV1"]),
 session:{app:{id:"home"},pluginId:"host",viewState:{activeModeId:keys.hostMode}},focusedApp,focusedProgram:{pluginId:keys.pluginId},
 focusedModeId:keys.app.defaultModeId,focusedWindowInstancesRef:{current:[{id:"w2",windowKindId:"canvas"}]},activeWindowIdRef:{current:"w2"},
 effectiveModeLayoutRef:{current:{}},modeLayoutStacksV1:()=>[{windowIds:["w2"]}],scope:{rootRef:{current:null}},
 reservedShellChordsV1:()=>new Set(),SHELL_KEYBINDINGS:[],shellOverridesForAppV1:nil,uiKeybindingOverrides:{},declaredAppFindV1:nil,
 editorTargetWindowId:nil,hoveredWindowIdV1:nil,gestureWindowV1:()=>null,windowGestureRunningV1:no,drawingSurfaceWindowV1:nil,entryWindowV1:nil,isEditableEventTarget:no,cycleWindowV1:no,
 historyVerbForChordV1:nil,resolveUtilityShortcutIdV1:nil,toolShortcutBlockedByFocus:no,controlOwnsKeyboardEvent:no,keybindingControlIdV1:nil,resolveGestureKeyV1:()=>({kind:"continue"}),
 activeUtilityByWindowIdRef:{current:{}},entrySteps:{previous:no},handleGripFocusKeyV1:no,isFocusRowControlKeyV1:no,
 resolveToolShortcutIdV1:(tools,e)=>tools.find(t=>t.keys===e.key)?.id??null,toolGeneration:()=>7,SET_ACTIVE_TOOL_ACTION_ID:"setActiveTool",SET_ACTIVE_UTILITY_ACTION_ID:"setActiveUtility",
 effectiveChordsV1:key=>[key],keyboardEventMatchesChord:(event,key)=>event.key===key,appFindV1:nil,chainKeyDispatch:now,runAfterGestureLanesV1:now,onAction:a=>dispatched.push(a)
};
const keydown=Function(...Object.keys(env),keyJs+"\nreturn keydown")(...Object.values(env));
for(const key of ["snap","save","p"])keydown({key,preventDefault(){}});
assert.deepEqual(dispatched.map(a=>a.commandAddress?.owner??a.args.toolId),[keys.cases[0].owner,keys.cases[2].owner,"pencil"]);
console.log("Passed hosted keydown mode, command and tool dispatch");
{
for(const test of fixture(host+"/🧪️tests/🧫️fixtures/🧰️utility-shortcuts/🔣️.json").gestureCases){
 let observed;
 const context={...env,activeWindowIdRef:{current:test.focus},modeLayoutStacksV1:()=>[{windowIds:["a","b"]}],
  editorTargetWindowId:()=>test.pane??null,drawingSurfaceWindowV1:()=>test.surface,gestureWindowV1:ids=>ids.find(id=>id==="a")??null,windowGestureRunningV1:id=>id==="a",
  resolveGestureKeyV1:state=>{observed=state.running;return {kind:"native"}}};
 const run=Function(...Object.keys(context),keyJs+"\nreturn keydown")(...Object.values(context));
 run({key:"Escape",preventDefault(){}});
 assert.equal(observed,test.running,JSON.stringify(test));
}
const windows=fixture(host+"/🧪️tests/🧫️fixtures/🧰️utility-shortcuts/🔣️.json").windows;
for(const test of windows.cases){
 const events=[];
 const context={...env,focusedApp:{...focusedApp,windowKinds:windows.kinds,keybindings:[]},focusedSpawnedId:"hosted",
  focusedWindowInstancesRef:{current:windows.mounted},activeWindowIdRef:{current:test.focused},
  modeLayoutStacksV1:()=>[{windowIds:windows.mounted.map(row=>row.id)}],
  activeUtilityByWindowIdRef:{current:Object.fromEntries(test.armed.map(id=>[id,test.utility]))},
  resolveUtilityShortcutIdV1:()=>test.utility,utilityGenerationFor:()=>12,onAction:a=>events.push(a.args)};
 const run=Function(...Object.keys(context),keyJs+"\nreturn keydown")(...Object.values(context));
 let consumed=false;
 run({key:"v",preventDefault(){consumed=true}});
 assert.deepEqual(events,test.expected.kind==="arm"?[{windowId:test.expected.windowId,utilityId:test.utility,select:true,expectedGeneration:12,[UTILITY_CHOICE_MARK_V1]:issued}]:[],test.name);
 assert.equal(consumed,test.expected.kind!=="unowned",test.name);
}
console.log("Passed",windows.cases.length,"isolated keyboard utility cases");
}
{
 const f=fixture(host+"/🧪️tests/🧫️fixtures/⌨️window-scope/🔣️.json");
 const route=functions(host+"/⌨️window-scope/🟦️.ts",["modeLayoutStacksV1","resolveKeybindingTargetWindowV1","routeAppKeybindingV1"],{windowIdOf:w=>w.instanceId??w.windowKindId});
 for(const row of f.chords){
  const app=f.apps[row.app],mounted=route.modeLayoutStacksV1(app.modes[row.mode]).flatMap(stack=>stack.windowIds.map(id=>({id,windowKindId:id})));
  const target=route.resolveKeybindingTargetWindowV1({...row,kinds:app.kinds,mounted});
  assert.deepEqual(target,{kind:row.expectedKind,windowId:row.expectedWindowId},row.id);
 }
 console.log("Passed",f.chords.length,"window action chords");
}
{
 const f=fixture(host+"/🧪️tests/🧫️fixtures/⌨️keybinding-route/🔣️.json");
 const route=functions(host+"/⌨️window-scope/🟦️.ts",["resolveKeybindingTargetWindowV1","routeAppKeybindingV1"]);
 const ids=values=>values.map(id=>({id}));
 const app={...f.app,actions:[],commands:ids(f.app.commands),modes:f.app.modes.map(m=>({...m,commands:ids(m.commands)})),windowKinds:f.app.windowKinds.map(k=>({...k,actions:ids(k.actions)}))};
 const kinds=f.app.windowKinds.map(k=>({id:k.id,actionIds:k.actions}));
 for(const row of f.cases){
  const address=commands.resolveProgramCommandAddressV1({pluginId:f.pluginId,app,activeModeId:row.activeModeId},row.actionId);
  const result=route.routeAppKeybindingV1({...row,mounted:f.mounted,kinds,isCommand:address!==null});
  assert.equal(result.kind,row.expected.kind,row.name);
  if(result.kind==="window")assert.equal(result.target.windowId,row.expected.windowId,row.name);
 }
 console.log("Passed",f.cases.length,"app command and action routes");
}
(async()=>{
 const path=host+"/🎯️requested-utility/🧪️tests/🙋️author-choice/ownership.json";
 const marks=functions(host+"/🧰️tool-choice/🟦️.ts",["noteCanvasReleaseV1","canvasReleasePrecedesV1"],{INPUTS_HELD:64,releases:new WeakMap()});
 let order=0;
 const nextCanvasInputOrderV1=()=>++order;
 const choices=functions(host+"/🎯️requested-utility/🙋️author-choice/🟦️.ts",["noteAuthorUtilityIntentV1","noteAuthorUtilityV1","utilityAnswerIsOvertakenV1"],{choices:new WeakMap(),nextCanvasInputOrderV1,...marks});
 for(const row of fixture(host+"/🎯️requested-utility/🧪️tests/🙋️author-choice/release.json")){
  const shell={},target=row.sameShell?shell:{};
  const mark=nextCanvasInputOrderV1();
  const chosenAt=choices.noteAuthorUtilityIntentV1(shell,row.owner);
  marks.noteCanvasReleaseV1(target,11,row.before?mark:nextCanvasInputOrderV1());
  assert.equal(choices.utilityAnswerIsOvertakenV1(target,row.answer,11),row.stale);
  choices.noteAuthorUtilityV1(shell,row.owner,10,chosenAt);
  assert.equal(choices.utilityAnswerIsOvertakenV1(target,row.answer,11),row.stale);
 }
 const {handleSetActiveUtilityAction}=functions(host+"/🖱️shell-actions/🧭️input-funnel/🧰️utility-and-tool-activation/🟦️.ts",["handleSetActiveUtilityAction"],{...ledgerApi,...choices,UTILITY_CHOICE_MARK_V1,resolveUtilities:()=>[{id:"pan"}]});
 const {applySetActiveUtilityEffect}=functions(host+"/⚡️host-effects/🎛️view-state-effects/🟦️.ts",["applySetActiveUtilityEffect"],choices);
 for(const test of fixture(path)){
  const writes=[],activeWindowIdRef={current:test.focus},writeUtilityRegister=(id,value)=>{writes.push([id,value]);return {kind:"written"}};
  await handleSetActiveUtilityAction({entry:{provenance:{inputSeq:11,origin:"user",windowId:test.owner}},activeWindowIdRef,
    action:{args:{windowId:test.argument,utilityId:"pan"}},activeUtilityByWindowIdRef:{current:{}},writeUtilityRegister,
    programOfWindow:id=>({session:{app:{windowKinds:[{id:"editor"}]}},guestWindowId:id,spawnedWindows:[{id,windowKindId:"editor"}]}),
    completeIntroductionInteraction(){},loadedPlugins:[],refuse(){},applied(){}});
  assert.deepEqual(writes,test.expected?[[test.expected,"pan"]]:[],JSON.stringify(test));
  if(!test.expected)continue;
  const effect={setActiveUtility:{windowId:test.expected,utilityId:"select"}};
  applySetActiveUtilityEffect({writeUtilityRegister,activeWindowIdRef,effect,nextViewState:{},answeredSeq:10});
  assert.equal(writes.length,1);
  applySetActiveUtilityEffect({writeUtilityRegister,activeWindowIdRef:{current:test.focus},effect,nextViewState:{},answeredSeq:10});
  assert.equal(writes.length,2);
 }
 console.log("Passed queued utility activation and shell-local answer ordering");
})().catch(err=>{console.error(err);process.exitCode=1});
