/** 🎚️ A cancelled queued gesture must not enter the real shell gateway. */
import { createElement } from "react";
import { act, cleanup, fireEvent, render, waitFor } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
const port = vi.hoisted(() => ({ run: vi.fn() }));
vi.mock("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts", () => ({ runShellInput: port.run }));
import { useShellActions } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🟦️.ts";
import { renderWindowMeasuresTree } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/🎚️window-measures/🟦️.tsx";
import { PixelEditingOverlay } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🟦️.tsx";
vi.mock("@semio-tech/ui-react", async original => ({...await original<typeof import("@semio-tech/ui-react")>(),useTranslation:()=>({i18n:{resolvedLanguage:"en"}})}));
afterEach(()=>{cleanup();vi.restoreAllMocks();vi.unstubAllGlobals();port.run.mockReset();});
for (const tool of ["pointer-brush","keyboard-brush","pointer-bucket","keyboard-bucket"] as const) for (const mode of ["cancel","unmount","continue"] as const) it("handles " + tool + " " + mode + " while a prior measure is settling", async()=>{
  vi.stubGlobal("ResizeObserver",class {observe(){} unobserve(){} disconnect(){}});
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  let release=()=>{};const held=new Promise<void>(resolve=>{release=resolve;});const calls:string[]=[];
  const session={pluginId:"raster",instanceId:1,app:{id:"paint",controllerId:"raster"},viewState:{}};
  const core:any={sessionRef:{current:session},session,hostMode:false,activeWindowIdRef:{current:"paint"},spawnedIdsRef:{current:[]},contributorInstancesRef:{current:new Map()},loadedPluginsRef:{current:[]},captureDialogOrigin:()=>({}),captureEffectOwner:(target:unknown)=>({session:target}),clipboardQueue:{run:(_action:unknown,task:()=>unknown)=>task()},inputLedgerRef:{current:{issue:(action:unknown)=>({action,provenance:{inputSeq:1,windowId:"paint",origin:"user"}}),settle:()=>true}}};
  port.run.mockImplementation(async({requested}:any)=>{calls.push(requested.action);if(requested.action==="setMaskValue")await held;return {kind:"applied"};});
  const host=document.createElement("div");host.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  const measure={kind:"slider",id:"mask-value",label:"Mask value",value:0,min:0,max:255,step:1,onChange:{controllerId:"raster",action:"setMaskValue"}} as never;
  function Harness(){const shell=useShellActions(core);return createElement("div",null,renderWindowMeasuresTree([measure],shell.onActionStable),createElement(PixelEditingOverlay,{documentJson:JSON.stringify({layers:[{kind:"pixel",id:"p",width:32,height:32}]}),assetsJson:"{}",assetExtentsJson:"{}",selectionJson:'["p"]',activeUtility:tool.endsWith("bucket")?"paintBucket":"paintBrush",brushSize:3,brushOpacity:1,brushColor:"#2878dc",paintTarget:"pixels",maskValue:255,camera:{current:{x:0,y:0,zoom:1}},container:{current:host},dispatch:(action:string,args:unknown,lifecycle:unknown)=>shell.onActionStable({controllerId:"raster",action,args} as never,lifecycle as never),onWheel:()=>{},onCameraChange:()=>{}}));}
  const view=render(createElement(Harness)),slider=view.getByRole("slider",{name:"Mask value"}),canvas=view.getByRole("application",{name:"Image editor"});
  canvas.setPointerCapture=()=>{};canvas.releasePointerCapture=()=>{};canvas.hasPointerCapture=()=>true;
  fireEvent.keyDown(slider,{key:"ArrowRight"});fireEvent.keyUp(slider,{key:"ArrowRight"});expect(calls).toEqual(["setMaskValue"]);
  if(tool.startsWith("keyboard")) fireEvent.keyDown(canvas,{key:"Enter"}); else act(()=>{canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:50,clientY:50}));canvas.dispatchEvent(new PointerEvent("pointermove",{bubbles:true,pointerId:1,button:0,clientX:53,clientY:50}));canvas.dispatchEvent(new PointerEvent("pointerup",{bubbles:true,pointerId:1,button:0,clientX:53,clientY:50}));});
  await waitFor(()=>expect(view.getByText("Editing image; progress and cancellation are available in Tasks.")).toBeTruthy());
  if(mode==="cancel") {
    fireEvent.keyDown(canvas,{key:"Escape"});
    await waitFor(()=>expect(view.container.textContent).not.toContain("Editing image; progress and cancellation are available in Tasks."));
    expect(view.container.textContent).not.toContain("The edit could not be applied");
  } else if(mode==="unmount") view.unmount();
  expect(calls).toEqual(["setMaskValue"]);
  await act(async()=>{release();await held;});
  await act(async()=>{for(let i=0;i<8;i++)await Promise.resolve();});
  expect(calls).toEqual(mode==="continue"?["setMaskValue",tool.endsWith("bucket")?"fillRegion":"paintStroke"]:["setMaskValue"]);
});
