// @vitest-environment jsdom
/** 🌈️ A gradient retry keeps the settings of the original press. */
import { act, cleanup, fireEvent, render, waitFor } from "@semio-tech/ui-react/test";
import isEqual from "lodash/isEqual";
import { afterEach, expect, it, vi } from "vitest";
import { PixelEditingOverlay } from "../../🟦️.tsx";
import * as gradient from "../../🌈️gradient/🟦️.ts";
import fixture from "./🔣️.json";
import gestures from "../🧫️fixtures/🖌️tool-gestures/🔣️.json";
vi.mock("@semio-tech/ui-react", async original => ({ ...(await original<typeof import("@semio-tech/ui-react")>()), useTranslation: () => ({ i18n: { resolvedLanguage: "en" } }) }));
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });
for (const changed of [false,true]) it(`${changed?"changed":"unchanged"} stops at a delayed retryable refusal`, async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div"); host.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  let finish!:(value:unknown)=>void; const first=new Promise(resolve=>{finish=resolve;});
  const dispatch=vi.fn().mockImplementationOnce(()=>first).mockResolvedValue({kind:"applied"});
  const props={documentJson:gestures.documentJson,assetsJson:"{}",assetExtentsJson:"{}",selectionJson:JSON.stringify(["p"]),activeUtility:"paintGradient",paintTarget:"pixels" as const,maskValue:255,brushSize:8,brushOpacity:1,brushColor:"#2878dc",camera:{current:{x:0,y:0,zoom:1}},container:{current:host},dispatch,onWheel:()=>{},onCameraChange:()=>{}};
  expect(isEqual(fixture.oldStops, fixture.newStops)).toBe(false);
  const tools=(stops:typeof fixture.oldStops)=>({...gestures.paintTools,gradientStops:stops}) as never;
  const view=render(<PixelEditingOverlay {...props} paintTools={tools(fixture.oldStops)}/>), surface=view.getByRole("application",{name:"Image editor"});
  fireEvent.keyDown(surface,{key:"Enter"}); fireEvent.keyDown(surface,{key:"Enter"}); fireEvent.keyDown(surface,{key:"ArrowRight"}); fireEvent.keyDown(surface,{key:"Enter"});
  await waitFor(()=>expect(dispatch).toHaveBeenCalledTimes(1)); const firstArgs=dispatch.mock.calls[0]![1];
  view.rerender(<PixelEditingOverlay {...props} paintTools={tools(changed?fixture.newStops:fixture.oldStops)}/>);
  await act(async()=>{finish({kind:"refused",reason:"busy",retryable:true}); await first;});
  if(changed) {
    await waitFor(()=>expect(view.getByText("Some paint strokes could not be saved.")).toBeTruthy());
    expect(dispatch).toHaveBeenCalledTimes(1);
  } else {
    await waitFor(()=>expect(dispatch).toHaveBeenCalledTimes(2)); expect(dispatch.mock.calls[1]![1]).toEqual(firstArgs);
  }
});

it("unrelated gradient stop changes do not discard a failed brush", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} }); vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div"); host.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  let finish!:(value:unknown)=>void; const first=new Promise(resolve=>{finish=resolve;}); const dispatch=vi.fn().mockImplementationOnce(()=>first).mockResolvedValue({kind:"applied"});
  const props={documentJson:gestures.documentJson,assetsJson:"{}",assetExtentsJson:"{}",selectionJson:JSON.stringify(["p"]),activeUtility:"paintBrush",paintTarget:"pixels" as const,maskValue:255,brushSize:8,brushOpacity:1,brushColor:"#2878dc",camera:{current:{x:0,y:0,zoom:1}},container:{current:host},dispatch,onWheel:()=>{},onCameraChange:()=>{}};
  expect(isEqual(fixture.oldStops, fixture.newStops)).toBe(false);
  const tools=(stops:typeof fixture.oldStops)=>({...gestures.paintTools,gradientStops:stops}) as never;
  const view=render(<PixelEditingOverlay {...props} paintTools={tools(fixture.oldStops)}/>), surface=view.getByRole("application",{name:"Image editor"});
  fireEvent.keyDown(surface,{key:"Enter"}); await waitFor(()=>expect(dispatch).toHaveBeenCalledTimes(1)); const firstArgs=dispatch.mock.calls[0]![1];
  view.rerender(<PixelEditingOverlay {...props} paintTools={tools(fixture.newStops)}/>);
  await act(async()=>{finish({kind:"refused",reason:"busy",retryable:true}); await first;});
  await waitFor(()=>expect(dispatch).toHaveBeenCalledTimes(2)); expect(dispatch.mock.calls[1]![1]).toEqual(firstArgs);
});

for (const changed of [false,true]) it(`${changed?"changed":"unchanged"} stops at a failed ledger publication`, async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} }); vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const host=document.createElement("div"); host.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect); const dispatch=vi.fn().mockResolvedValue({kind:"applied"});
  const props={documentJson:gestures.documentJson,assetsJson:"{}",assetExtentsJson:"{}",selectionJson:JSON.stringify(["p"]),activeUtility:"paintGradient",paintTarget:"pixels" as const,maskValue:255,brushSize:8,brushOpacity:1,brushColor:"#2878dc",camera:{current:{x:0,y:0,zoom:1}},container:{current:host},dispatch,onWheel:()=>{},onCameraChange:()=>{}};
  expect(isEqual(fixture.oldStops, fixture.newStops)).toBe(false);
  const tools=(stops:typeof fixture.oldStops)=>({...gestures.paintTools,gradientStops:stops}) as never;
  const view=render(<PixelEditingOverlay {...props} paintTools={tools(fixture.oldStops)}/>), surface=view.getByRole("application",{name:"Image editor"});
  fireEvent.keyDown(surface,{key:"Enter"}); fireEvent.keyDown(surface,{key:"Enter"}); fireEvent.keyDown(surface,{key:"ArrowRight"}); fireEvent.keyDown(surface,{key:"Enter"});
  await waitFor(()=>expect(dispatch).toHaveBeenCalledTimes(1)); const firstArgs=dispatch.mock.calls[0]![1], doc=JSON.parse(gestures.documentJson); doc.presses={p:{applied:[],refused:[],withdrawn:[],failed:[firstArgs.press]}};
  view.rerender(<PixelEditingOverlay {...props} documentJson={JSON.stringify(doc)} paintTools={tools(changed?fixture.newStops:fixture.oldStops)}/>);
  if(changed) {await waitFor(()=>expect(view.getByText("Some paint strokes could not be saved.")).toBeTruthy()); expect(dispatch).toHaveBeenCalledTimes(1);}
  else {await waitFor(()=>expect(dispatch).toHaveBeenCalledTimes(2)); expect(dispatch.mock.calls[1]![1]).toEqual(firstArgs);}
});


for (const input of ["keyboard","pointer"]) it(`holds the committed ${input} gradient settings until its publication`, async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  const context = new Proxy({}, {get: () => () => {}}) as CanvasRenderingContext2D;
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockImplementation(function(this:HTMLCanvasElement) { return this.hasAttribute("data-pending-strokes") ? null : context; } as never);
  const preview=vi.spyOn(gradient,"paintGradientPreview").mockImplementation(()=>{});
  const host=document.createElement("div");host.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  const dispatch=vi.fn().mockImplementation(()=>new Promise(()=>{}));
  const props={documentJson:gestures.documentJson,assetsJson:"{}",assetExtentsJson:"{}",selectionJson:JSON.stringify(["p"]),activeUtility:"paintGradient",paintTarget:"pixels" as const,maskValue:255,brushSize:8,brushColor:"#2878dc",camera:{current:{x:0,y:0,zoom:1}},container:{current:host},dispatch,onWheel:()=>{},onCameraChange:()=>{}};
  const tools=(stops:typeof fixture.oldStops)=>({...gestures.paintTools,gradientStops:stops}) as never;
  const view=render(<PixelEditingOverlay {...props} brushOpacity={0.75} paintTools={tools(fixture.oldStops)}/>),surface=view.getByRole("application",{name:"Image editor"});
  surface.setPointerCapture=()=>{};surface.releasePointerCapture=()=>{};surface.hasPointerCapture=()=>true;
  const pointer=(type:string,at:number[])=>act(()=>{surface.dispatchEvent(new PointerEvent(type,{bubbles:true,pointerId:1,button:0,clientX:at[0],clientY:at[1]}));});
  if(input==="keyboard"){fireEvent.keyDown(surface,{key:"Enter"});fireEvent.keyDown(surface,{key:"Enter"});fireEvent.keyDown(surface,{key:"ArrowRight"});fireEvent.keyDown(surface,{key:"Enter"});}
  else{pointer("pointerdown",gestures.drag.from);pointer("pointermove",gestures.drag.to);pointer("pointerup",gestures.drag.to);}
  await waitFor(()=>expect(dispatch).toHaveBeenCalledTimes(1));
  await waitFor(()=>expect(preview).toHaveBeenCalled());preview.mockClear();
  view.rerender(<PixelEditingOverlay {...props} brushOpacity={0.25} paintTools={tools(fixture.newStops)}/>);
  await waitFor(()=>expect(preview).toHaveBeenCalled());
  expect(preview.mock.calls.at(-1)![1].gradientStops).toEqual(fixture.oldStops);
  const canvases=view.container.querySelectorAll("canvas");expect(canvases[2]!.style.opacity).toBe("0.75");
  preview.mockClear();pointer("pointerdown",gestures.drag.from);
  expect(preview.mock.calls[0]![1].gradientStops).toEqual(fixture.oldStops);
  expect(view.container.querySelector("[data-held-press]")?.getAttribute("style")).toContain("opacity: 0.75");
});
