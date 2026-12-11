const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const ts = require("typescript");
const host = process.argv[2];
const file = path.join(host, "🖱️shell-actions/🧭️input-funnel/🧰️utility-and-tool-activation/🟦️.ts");
const source = fs.readFileSync(file, "utf8").replace(/^import .*$/gm, "");
const compiled = ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.CommonJS } }).outputText;
const api = {};
const viewContext = (view, windowId) => ({ ...view, windowId });
const buildInvocation = (session, action, extras, windowId) => ({ address: { appId: session.app.id, actionId: action.action, windowInstanceId: windowId }, arguments: action.args });
vm.runInNewContext(compiled, {
  exports: api,
  expectedGenerationFromArgsV1: args => args.expectedGeneration,
  resolveUtilityActivationV1: (old, tool) => !tool || old === tool ? null : tool,
  leftoverWorldSelectionOverlayV1: () => undefined,
  publishLeftoverWorldSelectionV1: () => {},
  guestActiveUtilityByWindowIdV1: utilities => utilities,
  resolveUiDirtyScope: () => undefined,
  sessionWindowInstances: () => [],
  windowViewContext: viewContext, panelViewContext: viewContext,
  windowActionInvocation: buildInvocation,
  encodeWindowActionInvocation: (...args) => JSON.stringify(buildInvocation(...args)),
  causalOrderKeyV1: provenance => provenance.inputSeq,
  browserActorActionRefusalReasonV1: () => "owner-mismatch",
});
async function scenario(kind) {
  const guest = {pluginId:"layout",instanceId:4,app:{id:"edit",controllerId:"guest"},viewState:{}};
  const actor = {identity:{instanceId:0}};
  const calls = [];
  const ctx = {
    activeToolIdRef:{current:"rectangle"}, activeWindowIdRef:{current:"other-current-window"},
    action:{action:"setActiveTool",args:{toolId:"rectangle",expectedGeneration:7}},
    writeToolRegister:(tool,generation)=>{calls.push(["register",tool,generation]);return {kind:kind==="stale"?"refused":"applied", expected:7,register:{generation:8}};},
    completeIntroductionInteraction:()=>{}, uiLocaleRef:{},uiTerminologyRef:{},activeUtilityByWindowIdRef:{},spawnedIdsRef:{},
    loadedPlugins:[{handle:{pluginId:"layout",handleAction:async (...args)=>{calls.push(["local",args[0]]);if(kind==="local-failure")throw Error("local refusal");return {};}}}],
    programOfWindow:window=>window==="spawned-blueprint"?{session:guest,spawnedId:"spawned",extraInstances:[],guestWindowId:"blueprint",spawnedWindows:[]}:undefined,
    directBrowserActorForSession:session=>{assert.equal(session,guest);if(kind==="retired")throw Error("signed owner retired");return kind.startsWith("local")?null:actor;},
    dispatchBrowserActorViewActivation:async (owner,invocation,view,sequence)=>{
      assert.equal(owner,actor);
      calls.push(["signed",invocation.address.windowInstanceId,invocation.arguments.toolId,view.windowId,view.activeToolId,sequence]);
      return kind==="refused"?{outcome:"rejected",reason:"action-guest-refused"}:{outcome:"guest-applied"};
    },
    primaryActionOwner:{}, captureEffectOwner:(session)=>{assert.equal(session,guest);return {};}, isCurrentEffectOwner:()=>true, applyHistoryPatch:()=>{}, applyLeftoverInteractionView:()=>{}, applyHostEffects:()=>{},
    entry:{provenance:{inputSeq:13,windowId:"spawned-blueprint"}}, applied:()=>"applied",refuse:reason=>reason,
  };
  return [await api.handleSetActiveToolAction(ctx),calls];
}
async function utilityScenario() {
  const guest = {pluginId:"layout",instanceId:4,app:{id:"edit",controllerId:"guest"},viewState:{}};
  const actor = {identity:{instanceId:0}};
  const calls = [];
  const utilities = {current:{"blueprint":null}};
  const forwarded = async (owner,invocation,view,sequence) => {
    assert.equal(owner,actor);
    calls.push(["signed",invocation.address.actionId,invocation.address.windowInstanceId,invocation.arguments.utilityId,view.windowId,view.activeUtilityByWindowId.blueprint,view.activeToolId,sequence]);
    return {outcome:"guest-applied"};
  };
  const ctx = {
    activeToolIdRef:{current:"shapeRect"}, activeWindowIdRef:{current:"different-window"},
    action:{action:"setActiveUtility",args:{utilityId:"pan",windowId:"blueprint",expectedGeneration:7}},
    activeUtilityByWindowIdRef:utilities,
    writeUtilityRegister:(window,utility,generation)=>{calls.push(["register",window,utility,generation]);utilities.current[window]=utility;return {kind:"applied"};},
    completeIntroductionInteraction:()=>{}, uiLocaleRef:{},uiTerminologyRef:{},spawnedIdsRef:{},
    loadedPlugins:[{handle:{pluginId:"layout",handleAction:async ()=>{calls.push(["local"]);return {};}}}],
    programOfWindow:window=>window==="blueprint"?{session:guest,spawnedId:null,extraInstances:[],guestWindowId:"blueprint",spawnedWindows:[{id:"blueprint",windowKindId:"blueprint",bodyKey:"blueprint"}]}:undefined,
    directBrowserActorForSession:session=>{assert.equal(session,guest);return actor;},
    dispatchBrowserActorViewActivation:forwarded,
    primaryActionOwner:{}, captureEffectOwner:()=>({}), isCurrentEffectOwner:()=>true, applyHistoryPatch:()=>{}, applyLeftoverInteractionView:()=>{}, applyHostEffects:()=>{},
    entry:{provenance:{inputSeq:14,windowId:"blueprint"}}, applied:()=>"applied",refuse:reason=>reason,
  };
  return [await api.handleSetActiveUtilityAction(ctx),calls];
}
(async () => {
  assert.deepEqual(await scenario("signed"),["applied",[["register",null,7],["signed","blueprint",null,"blueprint",undefined,13]]]);
  assert.deepEqual(await scenario("local"),["applied",[["register",null,7],["local",4]]]);
  assert.deepEqual(await scenario("local-failure"),["dispatch-failed",[["register",null,7],["local",4]]]);
  assert.deepEqual(await scenario("retired"),["owner-mismatch",[]]);
  assert.deepEqual(await scenario("stale"),["stale-generation",[["register",null,7]]]);
  assert.deepEqual(await scenario("refused"),["owner-mismatch",[["register",null,7],["signed","blueprint",null,"blueprint",undefined,13]]]);
  assert.deepEqual(await utilityScenario(),["applied",[["register","blueprint","pan",7],["signed","setActiveUtility","blueprint","pan","blueprint","pan","shapeRect",14]]]);
  console.log("Exact direct React activation passed seven signed and local ownership cases");
})().catch(error=>{console.error(error);process.exitCode=1;});
