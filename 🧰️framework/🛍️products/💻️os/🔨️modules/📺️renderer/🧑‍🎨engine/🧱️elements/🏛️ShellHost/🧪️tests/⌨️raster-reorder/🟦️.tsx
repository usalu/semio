// @vitest-environment jsdom
/** ⌨️ Raster reorder chords through the real layer Tree and shell RefState hook. */
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { shellOwnsInputV1 } from "@semio-tech/ui-react";
import { matchAppShortcutV1 } from "../../../🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import { Tree } from "@semio-tech/ui-react";
import { afterEach, expect, it, vi } from "vitest";
import { useDocumentTransferRefState } from "../../📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx";
import shortcuts from "../../../../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔌️app-assembly/🧪️tests/shortcuts.json";
afterEach(() => { cleanup(); vi.restoreAllMocks(); seen.mockClear(); });
const ref = <T,>(current:T) => ({current});
const seen=vi.fn();
const controller = "s.raster.raster@1/*#editor", windowId = "raster-composite", layer = "layer-top";
const commands = shortcuts.shortcuts.filter(row => ["raiseLayers","lowerLayers"].includes(row.action));
const app = { id:controller, controllerId:controller, defaultModeId:"edit", modes:[{id:"edit", tools:[], commands:[]}], tools:[], utilities:[], panelTabs:[], actions:[], windowKinds:[{id:windowId,actions:[],utilities:[],interactions:[]}], commands:commands.map(({action}) => ({id:action})), keybindings:commands.map(({action,keys}) => ({keys,action:{controllerId:controller,action}})) };
function Harness({onAction, root}:{onAction:ReturnType<typeof vi.fn>;root:HTMLElement}) {
  const scope = {rootRef:ref(root)};
  const held = {commitIfMoved:seen,open:()=>false,commit:async()=>{},cancel:()=>{},release:()=>{}};
  const core = {scope, focusedModeId:"edit", focusedProgram:null, keyboard:{held,enqueue:(run:()=>unknown)=>run()}, mountedWindowOwnersRef:ref(new Map([[windowId,Symbol.for("mount")]])), documents:{openingStateV1:{keep:()=>{},answers:()=>()=>{}}}, inputBarrier:{until:(x:unknown)=>x}, localSourceOwnerRef:ref(null), localSourceRefreshRef:ref(()=>{}), loadedPluginsRef:ref([]), localCatalog:{documents:[]}, localDataDir:null};
  const session = {pluginId:"raster",instanceId:7,app,viewState:{activeModeId:"edit"}};
  const noop = () => {};
  useDocumentTransferRefState({ core,scope,session,focusedApp:app,focusedWindowInstancesRef:ref([{id:windowId,windowKindId:windowId}]),activeWindowIdRef:ref(windowId),focusedSpawnedId:null,effectiveModeLayoutRef:ref({kind:"window",windowId}),uiKeybindingOverrides:{},activeUtilityByWindowIdRef:ref({}),onAction,onActionStable:onAction,utilityGenerationFor:()=>0,activeToolIdRef:ref(null),toolGeneration:()=>0,appLabelsOverlay:null,uiTerminology:"native",uiLocale:"en",showTransientNotice:noop,agentBridge:{pendingApprovals:[]},openDocumentSessionsRef:ref(new Map()),localDocumentOwnerRegistry:{retain:noop,acquire:noop},panel:null,foldSpaceDirectoryRef:ref(noop),browserActorUiByRuntimeKeyRef:ref(new Map()),browserActorUiVersion:0,onBrowserActorIntent:noop,dispatch:noop } as never);
  return <Tree sections={[{id:"layers",label:"Layers",defaultOpen:true,items:[{id:layer,label:"Top layer",isSelected:true},{id:"layer-bottom",label:"Bottom layer"}]}]} />;
}
for (const modifier of ["ctrlKey","metaKey"] as const) for (const [key,expected] of [["ArrowDown","lowerLayers"],["ArrowUp","raiseLayers"]] as const) it(`${modifier}+Shift+${key} reaches Raster ${expected}`, async () => {
  const host=document.createElement("div"); document.body.append(host); const onAction=vi.fn(async()=>({kind:"applied"}));
  const view=render(<Harness root={host} onAction={onAction} />, {container:host});
  const row=screen.getByRole("treeitem",{name:"Top layer"}); row.focus();
  expect(document.activeElement).toBe(row);
  expect(row.getAttribute("aria-selected")).toBe("true");
  expect(shellOwnsInputV1(host,row)).toBe(true);
  const probe=new KeyboardEvent("keydown",{key,code:key,shiftKey:true,[modifier]:true,bubbles:true});
  expect(matchAppShortcutV1(app.keybindings,probe,new Set(),[],()=>true)?.binding.action.action).toBe(expected);
  row.dispatchEvent(probe);
  expect(seen).toHaveBeenCalled();
  await waitFor(()=>expect(onAction).toHaveBeenCalledTimes(1));
  expect(onAction.mock.calls[0]![0]).toMatchObject({controllerId:controller,action:expected,commandAddress:{owner:{app:{pluginId:"raster",appId:controller}},commandId:expected},targetProgram:{pluginId:"raster",appId:controller,instanceId:7,spawnedId:null},shortcutWindow:{id:windowId,mount:Symbol.for("mount")}});
  expect(document.activeElement).toBe(row);
  view.unmount();host.remove();
});
