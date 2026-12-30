// @vitest-environment jsdom
/** ⌨️ Crop and transform commit only after a held pointer ends. */
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createRef } from "react";
import { vec2 } from "gl-matrix";
import { afterEach, expect, it, vi } from "vitest";
import { TransformOverlay } from "../../🟦️.tsx";
import geometry from "../🧫️fixtures/🔣️.json";
import fixture from "./🔣️.json";
vi.mock("@semio-tech/ui-react", async original => ({ ...(await original<typeof import("@semio-tech/ui-react")>()), useTranslation: () => ({ i18n:{resolvedLanguage:"en"} }) }));
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });
function mounted(tool:"transformCrop"|"transformFree") {
  vi.stubGlobal("ResizeObserver",class {observe(){} disconnect(){}}); vi.spyOn(HTMLCanvasElement.prototype,"getContext").mockReturnValue(null);
  const container=createRef<HTMLDivElement>(),dispatch=vi.fn(),camera={current:{x:0,y:0,zoom:1},subscribe:()=>()=>{}};
  const view=render(<div ref={container}><TransformOverlay tool={tool} documentJson={JSON.stringify(tool==="transformCrop"?{canvas:fixture.crop,layers:[]}:geometry.document)} assetsJson="{}" assetExtentsJson={JSON.stringify(geometry.assetExtents)} selectionJson={JSON.stringify([geometry.layer.id])} paintTarget="pixels" camera={camera} container={container} dispatch={dispatch} onWheel={()=>{}} onPreview={()=>{}} autoSelect={false} pick={()=>null}/></div>);
  container.current!.getBoundingClientRect=()=>({left:0,top:0,width:100,height:100} as DOMRect);
  const surface=view.getByRole("application",{name:tool==="transformCrop"?"Crop":"Free Transform"}); surface.setPointerCapture=()=>{};surface.releasePointerCapture=()=>{};surface.hasPointerCapture=()=>true;
  return {surface,dispatch};
}
for(const beforeMove of [true,false]) it(`crop ignores Enter while held, before movement=${beforeMove}`,()=>{
  const {surface,dispatch}=mounted("transformCrop");
  fireEvent.pointerDown(surface,{pointerId:1,button:0,clientX:fixture.press[0],clientY:fixture.press[1]});
  if(!beforeMove)fireEvent.pointerMove(surface,{pointerId:1,clientX:fixture.first[0],clientY:fixture.first[1]});
  expect(fireEvent.keyDown(surface,{key:"Enter",ctrlKey:true})).toBe(true);
  expect(fireEvent.keyDown(surface,{key:"Enter"})).toBe(false); expect(dispatch).not.toHaveBeenCalled();
  fireEvent.pointerMove(surface,{pointerId:1,clientX:fixture.last[0],clientY:fixture.last[1]});
  fireEvent.pointerUp(surface,{pointerId:1,clientX:fixture.last[0],clientY:fixture.last[1]});
  fireEvent.keyDown(surface,{key:"Enter"});
  const delta=vec2.subtract(vec2.create(),fixture.last as [number,number],fixture.press as [number,number]);
  const expected={...fixture.crop,x:fixture.crop.x+delta[0],y:fixture.crop.y+delta[1]}; expect(expected).toEqual(fixture.expected);
  expect(dispatch).toHaveBeenCalledExactlyOnceWith("cropCanvas",expected);
});
it("free transform waits for its held pointer before Enter",()=>{
  const {surface,dispatch}=mounted("transformFree"); fireEvent.keyDown(surface,{key:"ArrowRight"});
  fireEvent.pointerDown(surface,{pointerId:1,button:0,clientX:fixture.freePress[0],clientY:fixture.freePress[1]});
  expect(fireEvent.keyDown(surface,{key:"Enter",ctrlKey:true})).toBe(true);
  expect(fireEvent.keyDown(surface,{key:"Enter"})).toBe(false); expect(dispatch).not.toHaveBeenCalled();
  fireEvent.pointerUp(surface,{pointerId:1,clientX:fixture.freePress[0],clientY:fixture.freePress[1]}); fireEvent.keyDown(surface,{key:"Enter"});
  expect(dispatch).toHaveBeenCalledTimes(1);expect(dispatch.mock.calls[0]![0]).toBe("transformLayer");
});
