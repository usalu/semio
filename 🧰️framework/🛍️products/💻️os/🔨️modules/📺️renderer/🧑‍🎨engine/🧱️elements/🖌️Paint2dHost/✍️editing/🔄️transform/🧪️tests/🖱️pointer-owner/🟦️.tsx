// @vitest-environment jsdom
/** 🖱️ A transform drag is owned by the pointer that began it. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createRef } from "react";
import { vec2 } from "gl-matrix";
import { afterEach, expect, it, vi } from "vitest";
import { TransformOverlay } from "../../🟦️.tsx";
import geometry from "../🧫️fixtures/🔣️.json";
import fixture from "./🔣️.json";
vi.mock("@semio-tech/ui-react", async original => ({ ...(await original<typeof import("@semio-tech/ui-react")>()), useTranslation: () => ({ i18n:{resolvedLanguage:"en"} }) }));
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });
function mounted() {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const container=createRef<HTMLDivElement>(), dispatch=vi.fn(), preview=vi.fn();
  const camera={current:{x:0,y:0,zoom:1},subscribe:()=>()=>{}};
  const view=render(<div ref={container}><TransformOverlay tool="transformMove" documentJson={JSON.stringify(geometry.document)} assetsJson="{}" assetExtentsJson={JSON.stringify(geometry.assetExtents)} selectionJson={JSON.stringify([geometry.layer.id])} paintTarget="pixels" camera={camera} container={container} dispatch={dispatch} onWheel={() => {}} onPreview={preview} autoSelect={false} pick={() => null} /></div>);
  container.current!.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  const surface=view.getByRole("application",{name:"Move"});
  surface.setPointerCapture=()=>{}; surface.releasePointerCapture=()=>{}; surface.hasPointerCapture=()=>true;
  return {surface,dispatch,preview};
}
function start(surface:HTMLElement) {
  fireEvent.pointerDown(surface,{pointerId:1,button:0,clientX:fixture.press[0],clientY:fixture.press[1]});
  fireEvent.pointerMove(surface,{pointerId:1,clientX:fixture.move[0],clientY:fixture.move[1]});
}
for(const event of ["foreign-press","foreign-cancel","foreign-lost"]) it(`ignores ${event} during a held layer move`,()=>{
  const {surface,dispatch}=mounted(); start(surface);
  if(event === "foreign-press") fireEvent.pointerDown(surface,{pointerId:2,button:0,clientX:fixture.press[0],clientY:fixture.press[1]});
  else if(event === "foreign-cancel") fireEvent.pointerCancel(surface,{pointerId:2});
  else act(()=>{surface.dispatchEvent(new PointerEvent("lostpointercapture",{bubbles:true,pointerId:2}));});
  fireEvent.pointerUp(surface,{pointerId:1,clientX:fixture.move[0],clientY:fixture.move[1]});
  const delta=vec2.subtract(vec2.create(),fixture.move as [number,number],fixture.press as [number,number]);
  expect([...delta]).toEqual(fixture.delta);
  expect(dispatch).toHaveBeenCalledExactlyOnceWith("nudgeLayer",{layerId:geometry.layer.id,dx:delta[0],dy:delta[1]});
});
for(const event of ["cancel","lost"]) it(`drops the move when its owner receives ${event}`,()=>{
  const {surface,dispatch,preview}=mounted(); start(surface);
  expect(preview.mock.calls.some(([value]) => value.hidden.includes(geometry.layer.id))).toBe(true);
  if(event === "cancel") fireEvent.pointerCancel(surface,{pointerId:1});
  else act(()=>{surface.dispatchEvent(new PointerEvent("lostpointercapture",{bubbles:true,pointerId:1}));});
  fireEvent.pointerUp(surface,{pointerId:1,clientX:fixture.move[0],clientY:fixture.move[1]});
  expect(dispatch).not.toHaveBeenCalled();
  expect(preview.mock.calls.at(-1)![0].hidden).toEqual([]);
});

it("ignores owner capture loss after a completed move",()=>{
  const {surface,dispatch}=mounted(); start(surface);
  fireEvent.pointerUp(surface,{pointerId:1,clientX:fixture.move[0],clientY:fixture.move[1]});
  act(()=>{surface.dispatchEvent(new PointerEvent("lostpointercapture",{bubbles:true,pointerId:1}));});
  expect(dispatch).toHaveBeenCalledExactlyOnceWith("nudgeLayer",{layerId:geometry.layer.id,dx:fixture.delta[0],dy:fixture.delta[1]});
});
