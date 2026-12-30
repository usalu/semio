// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, waitFor } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { DatabaseSync } from "node:sqlite";
import { GestureBarV1 } from "../../🟦️.tsx";
import { EMPTY_APP_LABELS_OVERLAY } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { useDocumentTransferRefState } from "../../../🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx";
import law from "../🧫️fixtures/gesture-order.json" with {type:"json"};

afterEach(cleanup);
const ref = <T,>(current:T) => ({current});
const windowId = "drawing-canvas", controller = "s.draw.drawing@1/*#editor";
const app = { id:controller, controllerId:controller, defaultModeId:"edit", modes:[{id:"edit",tools:[],commands:[]}], tools:[], utilities:[],panelTabs:[],
 actions:law.actions.map(({id})=>({id,label:id,kind:"mutation"})), windowKinds:[{id:windowId,actions:[],utilities:[],interactions:[]}],
 commands:[],keybindings:law.actions.map(({id,keys})=>({keys,action:{controllerId:controller,action:id}})) };
function Harness({host,onAction}:{host:HTMLElement;onAction:ReturnType<typeof vi.fn>}) {
  const scope = {rootRef:ref(host)}, held = {commitIfMoved:()=>{},open:()=>false,commit:async()=>{},cancel:()=>{},release:()=>{}};
  let tail = Promise.resolve();
  const enqueue = (run:()=>Promise<unknown>) => { const next = tail.then(run);tail=next.then(()=>{},()=>{});return next; };
  const core = {scope,focusedModeId:"edit",focusedProgram:null,keyboard:{held,enqueue},mountedWindowOwnersRef:ref(new Map([[windowId,Symbol.for("mount")]])),documents:{openingStateV1:{keep:()=>{},answers:()=>()=>{}}},inputBarrier:{until:(x:unknown)=>x},localSourceOwnerRef:ref(null),localSourceRefreshRef:ref(()=>{}),loadedPluginsRef:ref([]),localCatalog:{documents:[]},localDataDir:null};
  const session = {pluginId:"draw",instanceId:7,app,viewState:{activeModeId:"edit"}}, noop = () => {};
  useDocumentTransferRefState({core,scope,session,focusedApp:app,focusedWindowInstancesRef:ref([{id:windowId,windowKindId:windowId}]),activeWindowIdRef:ref(windowId),focusedSpawnedId:null,effectiveModeLayoutRef:ref({kind:"window",windowKindId:windowId}),uiKeybindingOverrides:{},activeUtilityByWindowIdRef:ref({}),onAction,onActionStable:onAction,utilityGenerationFor:()=>0,activeToolIdRef:ref(null),toolGeneration:()=>0,appLabelsOverlay:EMPTY_APP_LABELS_OVERLAY,uiTerminology:"native",uiLocale:"en",showTransientNotice:noop,agentBridge:{pendingApprovals:[]},openDocumentSessionsRef:ref(new Map()),localDocumentOwnerRegistry:{retain:noop,acquire:noop},panel:null,foldSpaceDirectoryRef:ref(noop),browserActorUiByRuntimeKeyRef:ref(new Map()),browserActorUiVersion:0,onBrowserActorIntent:noop,dispatch:noop} as never);
  return <GestureBarV1 owner={scope.rootRef} windowId={windowId} running cycle={false} surface={scope.rootRef} />;
}
it.each(law.cases)("orders Draw touch commands: $name", async ({second, expected}) => {
 const host=document.createElement("section");document.body.append(host);const first=Promise.withResolvers<{kind:string}>();
 const onAction=vi.fn(({action}:{action:string})=>action===law.back?first.promise:Promise.resolve({kind:"applied"}));
 const view=render(<Harness host={host} onAction={onAction} />, {container:host});
 try {
  const touch=new MouseEvent("pointerdown",{bubbles:true,clientY:20});Object.defineProperty(touch,"pointerType",{value:"touch"});act(()=>host.dispatchEvent(touch));
  fireEvent.click(host.querySelector('[data-gesture-command="back"]')!);
  await waitFor(()=>expect(onAction).toHaveBeenCalledTimes(1));expect(onAction.mock.calls[0]![0].action).toBe(law.back);
  fireEvent.click(host.querySelector(`[data-gesture-command="${second}"]`)!);
  if (second === "cancel") await waitFor(()=>expect(onAction).toHaveBeenCalledTimes(2));
  else { await act(async()=>{});expect(onAction).toHaveBeenCalledTimes(1); }
  if (second === "done") { await act(async()=>{first.resolve({kind:"applied"});});await waitFor(()=>expect(onAction).toHaveBeenCalledTimes(2)); }
  else first.resolve({kind:"applied"});
  using sqlite=new DatabaseSync(":memory:");sqlite.exec("create table actions (seq integer, name text)");
  for(const [index,name] of expected.entries())sqlite.prepare("insert into actions values (?,?)").run(index,name);
  expect(onAction.mock.calls.map(([action])=>action.action)).toEqual((sqlite.prepare("select name from actions order by seq").all() as {name:string}[]).map(row=>row.name));
 } finally {view.unmount();host.remove();}
});
