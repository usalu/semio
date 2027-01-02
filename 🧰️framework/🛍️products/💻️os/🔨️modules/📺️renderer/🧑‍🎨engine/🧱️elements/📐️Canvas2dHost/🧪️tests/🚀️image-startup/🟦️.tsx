import { act, createElement } from "react";
import { createRoot } from "react-dom/client";
import { expect, it, vi } from "vitest";
import { mat2d, vec2 } from "gl-matrix";
import { WasmCanvas } from "@semio-tech/framework/canvas/react-renderer";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import fixture from "./🔣️.json";
import transparentPriority from "./transparent-priority.json";
import transparentScope from "./transparent-scope.json";

it("mounts the real canvas pointer path before an image finishes decoding", async () => {
  let finish!: () => void;
  const decoding = new Promise<void>(resolve => { finish = resolve; });
  const decode = vi.fn(() => decoding);
  vi.stubGlobal("Image", function () { return Object.assign(document.createElement("img"), { decode }); });
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  const bounds = vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: fixture.width, bottom: fixture.height, width: fixture.width, height: fixture.height, toJSON: () => ({}) } as DOMRect);
  const context = vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue({} as never);
  const captured = new Set<number>();
  const capture = vi.fn((id: number) => captured.add(id));
  const release = vi.fn((id: number) => captured.delete(id));
  const methods = { setPointerCapture: capture, hasPointerCapture: (id: number) => captured.has(id), releasePointerCapture: release };
  const previous = Object.fromEntries(Object.keys(methods).map(key => [key, Object.getOwnPropertyDescriptor(HTMLCanvasElement.prototype, key)]));
  for (const [key, value] of Object.entries(methods)) Object.defineProperty(HTMLCanvasElement.prototype, key, { configurable: true, value });
  const actions: string[] = [];
  const session = new JsonLayersCanvasSession(() => JSON.stringify([{ kind: "image", dataUrl: fixture.image }]), { x: 0, y: 0, zoom: 1 }, () => {}, action => { actions.push(action); });
  const paint = vi.spyOn(session, "renderFrame").mockImplementation(() => {});
  const container = document.createElement("div"); document.body.appendChild(container);
  const root = createRoot(container);
  try {
    await act(async () => { root.render(createElement(WasmCanvas, { sessionFactory: () => session })); });
    const canvas = container.querySelector("canvas")!;
    const event = new MouseEvent("pointerdown", { bubbles: true, clientX: fixture.press[0], clientY: fixture.press[1], button: 0 });
    Object.defineProperty(event, "pointerId", { value: 1 });
    await act(async () => { canvas.dispatchEvent(event); });
    expect(decode).toHaveBeenCalledOnce();
    expect(actions).toContain("canvasPointerDown");
    expect(capture).toHaveBeenCalledWith(1);
    expect(paint).toHaveBeenCalled();
    finish(); await vi.waitFor(() => expect(paint.mock.calls.length).toBeGreaterThanOrEqual(2));
  } finally {
    finish(); await act(async () => root.unmount()); container.remove();
    bounds.mockRestore(); context.mockRestore();
    for (const [key, descriptor] of Object.entries(previous)) descriptor ? Object.defineProperty(HTMLCanvasElement.prototype, key, descriptor) : Reflect.deleteProperty(HTMLCanvasElement.prototype, key);
    vi.unstubAllGlobals();
  }
  expect(release).toHaveBeenCalledWith(1);
});

it("starts viewport images before offscreen prefetch using painted bounds", async () => {
  const started: string[] = [];
  const pending: (() => void)[] = [];
  vi.stubGlobal("Image", class {
    decoding = "";
    set src(value: string) { started.push(value); }
    decode() { return new Promise<void>(resolve => pending.push(resolve)); }
    removeAttribute() {}
  });
  const scene = fixture.priority;
  const matrix = mat2d.fromValues(0, 1, -1, 0, 1005, 495);
  expect([...vec2.transformMat2d(vec2.create(), [20, 10], matrix)]).toEqual([995, 515]);
  const session = new JsonLayersCanvasSession(() => JSON.stringify(scene.layers), scene.camera, () => {});
  vi.spyOn(session, "renderFrame").mockImplementation(() => {});
  const canvas = { getContext: () => ({}), closest: () => null } as unknown as HTMLCanvasElement;
  try {
    await session.attachCanvas(canvas, scene.width, scene.height, 1);
    expect(started).toEqual(scene.initial);
    pending[0]!(); pending[1]!();
    await vi.waitFor(() => expect(started.slice(4)).toEqual(scene.remaining));
  } finally { session.detachGpu(); vi.unstubAllGlobals(); }
});

it("reprioritizes pending images after the camera moves", async () => {
  const started: string[] = [];
  const pending: (() => void)[] = [];
  vi.stubGlobal("Image", class {
    decoding = "";
    set src(value: string) { started.push(value); }
    decode() { return new Promise<void>(resolve => pending.push(resolve)); }
    removeAttribute() {}
  });
  const scene = fixture.panPriority;
  const session = new JsonLayersCanvasSession(() => JSON.stringify(scene.layers), { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, undefined, () => JSON.stringify([["tile", scene.tile]]));
  vi.spyOn(session, "renderFrame").mockImplementation(() => {});
  const classify = vi.spyOn(session as any, "onScreen");
  try {
    await session.attachCanvas({ getContext: () => ({}), closest: () => null } as unknown as HTMLCanvasElement, 200, 100, 1);
    expect(started).toEqual(scene.initial);
    const initialClassifications = classify.mock.calls.length;
    session.updateCamera({ x: 1000, y: 0, zoom: 1 });
    pending[0]!();
    await vi.waitFor(() => expect(started[4]).toBe(scene.next));
    const movedClassifications = classify.mock.calls.length;
    expect(movedClassifications).toBeGreaterThan(initialClassifications);
    pending[1]!();
    await vi.waitFor(() => expect(started[5]).toBe(scene.last));
    pending[2]!();
    await vi.waitFor(() => expect(started[6]).toBe(scene.tile));
    expect(classify.mock.calls.length).toBe(movedClassifications);
  } finally { session.detachGpu(); vi.unstubAllGlobals(); }
});

it("starts visible pattern fills and strokes before offscreen images and tiles", async () => {
  const started: string[] = [];
  const pending: (() => void)[] = [];
  vi.stubGlobal("Image", class {
    set src(value: string) { started.push(value); }
    decode() { return new Promise<void>(resolve => pending.push(resolve)); }
    removeAttribute() {}
  });
  const scene = fixture.patternPriority;
  const affine = mat2d.fromValues(...scene.affine as [number, number, number, number, number, number]);
  const points = scene.corners.map(point => vec2.transformMat2d(vec2.create(), point as [number, number], affine));
  expect(points.every(([x, y]) => Math.abs(x) < 100 && Math.abs(y) < 50)).toBe(true);
  const segments = [...scene.corners.map((to, i) => ({ kind: i === 0 ? "move" : "line", to })), { kind: "close" }];
  const pattern = (asset: string) => ({ kind: "pattern", asset });
  const layers = [
    ...scene.offscreenPictures.map(src => ({ image: { src, width: 10, height: 10 }, transform: [1, 0, 0, 1, scene.remoteX, 0] })),
    { segments, transform: [1, 0, 0, 1, scene.remoteX, 0], fill: pattern("far") },
    { segments, transform: scene.affine, fill: pattern("fill"), stroke: { width: 2, paint: pattern("stroke") } },
  ];
  const session = new JsonLayersCanvasSession(() => JSON.stringify(layers), { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, undefined, () => JSON.stringify(scene.lane));
  vi.spyOn(session, "renderFrame").mockImplementation(() => {});
  const measure = vi.spyOn(session as any, "effectContentBounds");
  try {
    await session.attachCanvas({ getContext: () => ({}), closest: () => null } as unknown as HTMLCanvasElement, 200, 100, 1);
    expect(started).toEqual(scene.initial);
    expect(measure).toHaveBeenCalledTimes(2);
    session.updateCamera({ x: scene.remoteX, y: 0, zoom: 1 });
    for (const resolve of pending.slice(0, 3)) resolve();
    await vi.waitFor(() => expect(started.slice(4)).toEqual(scene.remaining));
    expect(measure).toHaveBeenCalledTimes(2);
  } finally { session.detachGpu(); vi.unstubAllGlobals(); }
});

it("prioritizes visible pattern paint over transparent pattern prefetch",async()=>{
 const started:string[]=[],pending=new Map<string,()=>void>();
 vi.stubGlobal("Image",class{src="";decoding="";decode(){started.push(this.src);return new Promise<void>(resolve=>pending.set(this.src,resolve));}removeAttribute(){}});
 const source=(asset:string,opacity:number)=>({kind:"pattern",asset,width:2,height:2,transform:[1,0,0,1,0,0],opacity});
 const segments=[{kind:"move",to:[0,0]},{kind:"line",to:[10,0]},{kind:"line",to:[10,10]},{kind:"close"}];
 const layers=[...transparentPriority.background.map((asset,index)=>index%2?{segments,stroke:{width:2,paint:source(asset,transparentPriority.mutedOpacity)}}:{segments,fill:source(asset,transparentPriority.mutedOpacity)}),{segments,fill:source(transparentPriority.visible,transparentPriority.mutedOpacity)},{segments,fill:source(transparentPriority.visible,transparentPriority.visibleOpacity)}];
 const lane=[...transparentPriority.background,transparentPriority.visible].map(asset=>[asset,asset]);
 const session=new JsonLayersCanvasSession(()=>JSON.stringify(layers),{x:0,y:0,zoom:1},()=>{},undefined,undefined,undefined,undefined,undefined,()=>JSON.stringify(lane));
 vi.spyOn(session,"renderFrame").mockImplementation(()=>{});
 try{await session.attachCanvas({getContext:()=>({}),closest:()=>null} as unknown as HTMLCanvasElement,100,100,1);expect(started).toEqual(transparentPriority.initial);pending.get(transparentPriority.visible)!();await vi.waitFor(()=>expect(started[4]).toBe(transparentPriority.afterOne));}
 finally{session.detachGpu();for(const resolve of pending.values())resolve();vi.unstubAllGlobals();}
});

it("promotes a transparent tile when its stroke becomes visible",async()=>{
 const started:string[]=[],cancelled:string[]=[],pending=new Map<string,()=>void>();
 vi.stubGlobal("Image",class{src="";decoding="";decode(){started.push(this.src);return new Promise<void>(resolve=>pending.set(this.src,resolve));}removeAttribute(){cancelled.push(this.src);}});
 const source=(asset:string,opacity:number)=>({kind:"pattern",asset,width:2,height:2,transform:[1,0,0,1,0,0],opacity});
 const segments=[{kind:"move",to:[0,0]},{kind:"line",to:[10,0]},{kind:"line",to:[10,10]},{kind:"close"}];
 const layers=transparentPriority.background.map(asset=>({segments,stroke:{width:2,paint:source(asset,transparentPriority.mutedOpacity)}}));
 layers.push({segments,stroke:{width:2,paint:source(transparentPriority.visible,transparentPriority.visibleOpacity)}});
 const lane=[...transparentPriority.background,transparentPriority.visible].map(asset=>[asset,asset]);
 const session=new JsonLayersCanvasSession(()=>JSON.stringify(layers),{x:0,y:0,zoom:1},()=>{},undefined,undefined,undefined,undefined,undefined,()=>JSON.stringify(lane));
 vi.spyOn(session,"renderFrame").mockImplementation(()=>{});
 try{await session.attachCanvas({getContext:()=>({}),closest:()=>null} as unknown as HTMLCanvasElement,100,100,1);expect(started).toEqual(transparentPriority.initial);layers[3]!.stroke.paint.opacity=transparentPriority.visibleOpacity;session.syncLayersJson();expect(started[4]).toBe(transparentPriority.afterOne);expect(cancelled).toHaveLength(1);}
 finally{session.detachGpu();for(const resolve of pending.values())resolve();vi.unstubAllGlobals();}
});

it("does not decode sources used only by an invisible normal scope",async()=>{
 const started:string[]=[],cancelled:string[]=[],pending=new Map<string,()=>void>();
 vi.stubGlobal("Image",class{src="";decoding="";decode(){started.push(this.src);return new Promise<void>(resolve=>pending.set(this.src,resolve));}removeAttribute(){cancelled.push(this.src);}});
 const hidden={id:"hidden",opacity:0,blendMode:"normal"},mask={id:"mask",opacity:0,blendMode:"maskAlpha"};
 const segments=[{kind:"move",to:[0,0]},{kind:"line",to:[10,0]},{kind:"line",to:[10,10]},{kind:"close"}];
 const pattern=(asset:string)=>({kind:"pattern",asset,width:2,height:2,transform:[1,0,0,1,0,0]});
 const layers=[{segments,fill:pattern(transparentScope.hidden),groups:[hidden]},{segments,fill:pattern(transparentScope.shared),groups:[hidden]},{image:{assetId:transparentScope.mask,width:10,height:10},groups:[mask]},{image:{assetId:transparentScope.shared,width:10,height:10}}];
 const lane=[transparentScope.hidden,transparentScope.shared,transparentScope.mask].map(key=>[key,key]);
 const session=new JsonLayersCanvasSession(()=>JSON.stringify(layers),{x:0,y:0,zoom:1},()=>{},undefined,undefined,undefined,undefined,undefined,()=>JSON.stringify(lane));
 vi.spyOn(session,"renderFrame").mockImplementation(()=>{});
 try{
  await session.attachCanvas({getContext:()=>({}),closest:()=>null} as unknown as HTMLCanvasElement,100,100,1);
  expect(started).toEqual(transparentScope.initial);
  hidden.opacity=1;session.syncLayersJson();expect(started).toEqual(transparentScope.afterReveal);
  hidden.opacity=0;session.syncLayersJson();expect(cancelled).toEqual([transparentScope.hidden]);
 }finally{session.detachGpu();for(const resolve of pending.values())resolve();vi.unstubAllGlobals();}
});
