// @vitest-environment jsdom
/** 💧️ Pixel sampling preserves colour for transparent windows. */
import { act, cleanup, fireEvent, render, waitFor } from "@semio-tech/ui-react/test";
import sharp from "sharp";
import { afterEach, expect, it, vi } from "vitest";
import { PixelEditingOverlay } from "../../🟦️.tsx";
import fixture from "./🔣️.json";
import gestures from "../🧫️fixtures/🖌️tool-gestures/🔣️.json";
vi.mock("@semio-tech/ui-react", async original => ({ ...(await original<typeof import("@semio-tech/ui-react")>()), useTranslation: () => ({ i18n: { resolvedLanguage: "en" } }) }));
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });
for (const row of fixture) it(`samples ${row.name}`, async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  const width = row.rgba.length / 4, encoded = await sharp(Buffer.from(row.rgba), {raw:{width,height:1,channels:4}}).png().toBuffer();
  const decoded = await sharp(encoded).ensureAlpha().raw().toBuffer();
  expect([...decoded]).toEqual(row.rgba);
  vi.stubGlobal("createImageBitmap", vi.fn(async () => ({width,height:1,close:vi.fn()})));
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockImplementation(function(this:HTMLCanvasElement) { return this.width === width && this.height === 1 ? {drawImage:vi.fn(),getImageData:()=>({data:Uint8ClampedArray.from(decoded)})} as unknown as CanvasRenderingContext2D : null; } as HTMLCanvasElement["getContext"]);
  const host = document.createElement("div"); host.getBoundingClientRect = () => ({left:0,top:0,width:100,height:100} as DOMRect);
  const dispatch = vi.fn(), layer = {kind:"pixel",id:"p",width,height:1,...(row.blank?{}:{imageKey:"image"})};
  const view = render(<PixelEditingOverlay documentJson={JSON.stringify({layers:[layer]})} assetsJson={JSON.stringify({image:{mime:"image/png",data:encoded.toString("base64")}})} assetExtentsJson={JSON.stringify({image:{width,height:1}})} selectionJson={JSON.stringify(["p"])} activeUtility="sampleColor" paintTarget="pixels" maskValue={255} brushSize={1} brushOpacity={1} brushColor="#123456" paintTools={{...gestures.paintTools,eyedropperSampleAll:false,eyedropperSampleSize:width===1?1:3} as never} camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={() => {}} onCameraChange={() => {}} />);
  const surface = view.getByRole("application", {name:"Image editor"}); surface.setPointerCapture = () => {};
  fireEvent.pointerDown(surface,{pointerId:1,button:0,clientX:50,clientY:50});
  if (row.color === null) {
    await waitFor(() => expect(view.getByText("Nothing is painted here; the foreground colour stays.")).toBeTruthy());
    expect(dispatch).not.toHaveBeenCalledWith("setBrushColor",expect.anything());
  } else {
    const pixels = Array.from({length:width},(_,i)=>row.rgba.slice(4*i,4*i+4));
    const alpha = pixels.reduce((sum,p)=>sum+p[3]!,0);
    const oracle = "#" + [0,1,2].map(channel => Math.round(pixels.reduce((sum,p)=>sum+p[channel]!*p[3]!,0)/alpha).toString(16).padStart(2,"0")).join("");
    expect(oracle).toBe(row.color);
    await waitFor(() => expect(dispatch).toHaveBeenCalledWith("setBrushColor",{value:oracle}));
  }
});

it("a later coloured sample clears the transparent notice", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  const rgba = [40,80,120,255], encoded = await sharp(Buffer.from(rgba), {raw:{width:1,height:1,channels:4}}).png().toBuffer();
  vi.stubGlobal("createImageBitmap", vi.fn(async () => ({width:1,height:1,close:vi.fn()})));
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockImplementation(function(this:HTMLCanvasElement) { return this.width===1&&this.height===1?{drawImage:vi.fn(),getImageData:()=>({data:Uint8ClampedArray.from(rgba)})} as unknown as CanvasRenderingContext2D:null; } as HTMLCanvasElement["getContext"]);
  const host = document.createElement("div"); host.getBoundingClientRect = () => ({left:0,top:0,width:100,height:100} as DOMRect);
  const dispatch = vi.fn(), props = {assetsJson:JSON.stringify({image:{mime:"image/png",data:encoded.toString("base64")}}),assetExtentsJson:JSON.stringify({image:{width:1,height:1}}),selectionJson:JSON.stringify(["p"]),activeUtility:"sampleColor",paintTarget:"pixels" as const,maskValue:255,brushSize:1,brushOpacity:1,brushColor:"#123456",paintTools:{...gestures.paintTools,eyedropperSampleAll:false,eyedropperSampleSize:1} as never,camera:{current:{x:0,y:0,zoom:1}},container:{current:host},dispatch,onWheel:()=>{},onCameraChange:()=>{}};
  const doc = (imageKey?:string) => JSON.stringify({layers:[{kind:"pixel",id:"p",width:1,height:1,...(imageKey?{imageKey}:{})}]});
  const view = render(<PixelEditingOverlay {...props} documentJson={doc()} />), surface = view.getByRole("application",{name:"Image editor"});
  surface.setPointerCapture = () => {};
  fireEvent.pointerDown(surface,{pointerId:1,button:0,clientX:50,clientY:50});
  await waitFor(() => expect(view.getByText("Nothing is painted here; the foreground colour stays.")).toBeTruthy());
  fireEvent.pointerUp(surface,{pointerId:1,clientX:50,clientY:50});
  view.rerender(<PixelEditingOverlay {...props} documentJson={doc("image")} />);
  fireEvent.pointerDown(surface,{pointerId:2,button:0,clientX:50,clientY:50});
  await waitFor(() => expect(dispatch).toHaveBeenCalledWith("setBrushColor",{value:"#285078"}));
  expect(view.container.textContent).not.toContain("Nothing is painted here; the foreground colour stays.");
});

it("unmount retires an in-flight bitmap sample", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const encoded = await sharp(Buffer.from([40,80,120,255]), {raw:{width:1,height:1,channels:4}}).png().toBuffer();
  let finish!:(value:unknown)=>void; const result = new Promise(resolve => {finish=resolve;}), close=vi.fn(), decode=vi.fn(()=>result);
  vi.stubGlobal("createImageBitmap", decode);
  const host = document.createElement("div"); host.getBoundingClientRect = () => ({left:0,top:0,width:100,height:100} as DOMRect);
  const dispatch = vi.fn(), view = render(<PixelEditingOverlay documentJson={JSON.stringify({layers:[{kind:"pixel",id:"p",width:1,height:1,imageKey:"image"}]})} assetsJson={JSON.stringify({image:{mime:"image/png",data:encoded.toString("base64")}})} assetExtentsJson={JSON.stringify({image:{width:1,height:1}})} selectionJson={JSON.stringify(["p"])} activeUtility="sampleColor" paintTarget="pixels" maskValue={255} brushSize={1} brushOpacity={1} brushColor="#123456" paintTools={{...gestures.paintTools,eyedropperSampleAll:false,eyedropperSampleSize:1} as never} camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={() => {}} onCameraChange={() => {}} />);
  const surface = view.getByRole("application", {name:"Image editor"}); surface.setPointerCapture = () => {};
  fireEvent.pointerDown(surface,{pointerId:1,button:0,clientX:50,clientY:50});
  await waitFor(() => expect(decode).toHaveBeenCalledTimes(1)); view.unmount();
  await act(async () => { finish({width:1,height:1,close}); await result; });
  expect(close).toHaveBeenCalledTimes(1); expect(dispatch).not.toHaveBeenCalledWith("setBrushColor",expect.anything());
});
