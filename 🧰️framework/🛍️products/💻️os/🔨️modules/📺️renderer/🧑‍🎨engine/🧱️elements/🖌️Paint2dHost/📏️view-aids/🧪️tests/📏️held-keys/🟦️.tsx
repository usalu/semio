// @vitest-environment jsdom
/** 📏️ Pointer-owned guides cannot receive a second edit from the keyboard. */
import { act, cleanup, fireEvent, render, screen } from "@semio-tech/ui-react/test";
import { vec2, mat2d } from "gl-matrix";
import { afterEach, expect, it, vi } from "vitest";
import { ViewAidsOverlay } from "../../🟦️.tsx";
import { observedCameraRefV1 } from "../../../../📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import fixture from "./🔣️.json";
vi.mock("@semio-tech/ui-react", async original => ({ ...(await original<typeof import("@semio-tech/ui-react")>()), useTranslation: () => ({ i18n:{resolvedLanguage:"en"} }) }));
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });
function mounted() {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  const host = document.createElement("div"); host.getBoundingClientRect = () => ({left:0,top:0,width:100,height:100} as DOMRect);
  const dispatch = vi.fn();
  const view = render(<ViewAidsOverlay documentJson={JSON.stringify({canvas:{x:0,y:0,width:100,height:100},layers:[],guides:fixture.guides})} assetExtentsJson="{}" aids={{rulers:true,grid:false,gridSpacing:32,guides:true,snapping:false,autoSelect:true}} grabGuides camera={observedCameraRefV1({x:0,y:0,zoom:1})} container={{current:host}} dispatch={dispatch} onWheel={() => {}} />);
  const guide = screen.getAllByRole("slider", {name:"Horizontal guide"})[0]!;
  const line = guide.querySelector("line[stroke=transparent]") as SVGLineElement;
  line.setPointerCapture = () => {};
  return { view, guide, line, dispatch };
}
for (const key of ["Delete","ArrowDown"]) it(`ignores ${key} while a guide drag owns the edit`, () => {
  const { guide,line,dispatch } = mounted();
  fireEvent.pointerDown(line,{pointerId:1,button:0,clientX:fixture.start[0],clientY:fixture.start[1]});
  fireEvent.pointerMove(line,{pointerId:1,clientX:fixture.end[0],clientY:fixture.end[1]});
  fireEvent.keyDown(guide,{key});
  expect(dispatch).not.toHaveBeenCalled();
  fireEvent.pointerUp(line,{pointerId:1,clientX:fixture.end[0],clientY:fixture.end[1]});
  const world = vec2.transformMat2d(vec2.create(), fixture.end as [number,number], mat2d.fromTranslation(mat2d.create(),[-50,-50]));
  expect(world[1]).toBe(fixture.expected);
  expect(dispatch).toHaveBeenCalledExactlyOnceWith("moveGuide",{index:0,value:fixture.expected});
});
it("does not add an extra guide when Enter occurs during a ruler drag", () => {
  const { view,dispatch } = mounted();
  const ruler = view.container.querySelector<HTMLElement>("[data-paint2d-ruler=horizontal]")!;
  ruler.setPointerCapture = () => {};
  fireEvent.pointerDown(ruler,{pointerId:1,button:0,clientX:fixture.start[0],clientY:fixture.start[1]});
  fireEvent.pointerMove(ruler,{pointerId:1,clientX:fixture.end[0],clientY:fixture.end[1]});
  fireEvent.keyDown(ruler,{key:"Enter"});
  expect(dispatch).not.toHaveBeenCalled();
  fireEvent.pointerUp(ruler,{pointerId:1,clientX:fixture.end[0],clientY:fixture.end[1]});
  expect(dispatch).toHaveBeenCalledExactlyOnceWith("addGuide",{axis:"horizontal",value:fixture.expected});
});

it("Escape cancels the held guide without a late release edit", () => {
  const {guide,line,dispatch} = mounted();
  fireEvent.pointerDown(line,{pointerId:1,button:0,clientX:fixture.start[0],clientY:fixture.start[1]});
  fireEvent.pointerMove(line,{pointerId:1,clientX:fixture.end[0],clientY:fixture.end[1]});
  expect(fireEvent.keyDown(guide,{key:"Escape"})).toBe(false);
  fireEvent.pointerUp(line,{pointerId:1,clientX:fixture.end[0],clientY:fixture.end[1]});
  expect(dispatch).not.toHaveBeenCalled();
});
it("keyboard guide movement and deletion still work when idle", () => {
  const {guide,dispatch} = mounted();
  fireEvent.keyDown(guide,{key:"ArrowDown"});
  fireEvent.keyDown(guide,{key:"Delete"});
  expect(dispatch.mock.calls).toEqual([["moveGuide",{index:0,value:11}],["removeGuide",{index:0}]]);
});

for (const replacement of ["document", "tool", "guides"]) it(`drops a guide drag when its ${replacement} is replaced`, () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  const host = document.createElement("div"); host.getBoundingClientRect = () => ({left:0,top:0,width:100,height:100} as DOMRect);
  const dispatch = vi.fn(), camera = observedCameraRefV1({x:0,y:0,zoom:1});
  const aids = {rulers:true,grid:false,gridSpacing:32,guides:true,snapping:false,autoSelect:true};
  const doc = (guides:typeof fixture.guides) => JSON.stringify({canvas:{x:0,y:0,width:100,height:100},layers:[],guides});
  const draw = (guides:typeof fixture.guides, grab:boolean, options = aids) => <ViewAidsOverlay documentJson={doc(guides)} assetExtentsJson="{}" aids={options} grabGuides={grab} camera={camera} container={{current:host}} dispatch={dispatch} onWheel={() => {}} />;
  const view = render(draw(fixture.guides,true));
  const guide = screen.getAllByRole("slider", {name:"Horizontal guide"})[0]!;
  const original = guide.querySelector("line[stroke=transparent]") as SVGLineElement; original.setPointerCapture = () => {};
  fireEvent.pointerDown(original,{pointerId:1,button:0,clientX:fixture.start[0],clientY:fixture.start[1]});
  fireEvent.pointerMove(original,{pointerId:1,clientX:fixture.end[0],clientY:fixture.end[1]});
  if (replacement === "document") view.rerender(draw([...fixture.guides].reverse(),true));
  else if (replacement === "tool") { view.rerender(draw(fixture.guides,false)); view.rerender(draw(fixture.guides,true)); }
  else { view.rerender(draw(fixture.guides,true,{...aids,guides:false})); view.rerender(draw(fixture.guides,true)); }
  const current = screen.getAllByRole("slider", {name:"Horizontal guide"})[0]!.querySelector("line[stroke=transparent]")!;
  fireEvent.pointerUp(current,{pointerId:1,clientX:fixture.end[0],clientY:fixture.end[1]});
  expect(dispatch).not.toHaveBeenCalled();
});

it("keeps a ruler drag when only guide grabbing changes", () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  const host = document.createElement("div"); host.getBoundingClientRect = () => ({left:0,top:0,width:100,height:100} as DOMRect);
  const dispatch = vi.fn(), camera = observedCameraRefV1({x:0,y:0,zoom:1});
  const aids = {rulers:true,grid:false,gridSpacing:32,guides:true,snapping:false,autoSelect:true};
  const doc = JSON.stringify({canvas:{x:0,y:0,width:100,height:100},layers:[],guides:fixture.guides});
  const draw = (grab:boolean) => <ViewAidsOverlay documentJson={doc} assetExtentsJson="{}" aids={aids} grabGuides={grab} camera={camera} container={{current:host}} dispatch={dispatch} onWheel={() => {}} />;
  const view = render(draw(true));
  const ruler = view.container.querySelector<HTMLElement>("[data-paint2d-ruler=horizontal]")!; ruler.setPointerCapture = () => {};
  fireEvent.pointerDown(ruler,{pointerId:1,button:0,clientX:fixture.start[0],clientY:fixture.start[1]});
  view.rerender(draw(false));
  fireEvent.pointerUp(ruler,{pointerId:1,clientX:fixture.end[0],clientY:fixture.end[1]});
  expect(dispatch).toHaveBeenCalledExactlyOnceWith("addGuide",{axis:"horizontal",value:fixture.expected});
});

it("drops a ruler drag if the ruler is hidden and shown again", () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  const host = document.createElement("div"); host.getBoundingClientRect = () => ({left:0,top:0,width:100,height:100} as DOMRect);
  const dispatch = vi.fn(), camera = observedCameraRefV1({x:0,y:0,zoom:1});
  const doc = JSON.stringify({canvas:{x:0,y:0,width:100,height:100},layers:[],guides:fixture.guides});
  const draw = (rulers:boolean) => <ViewAidsOverlay documentJson={doc} assetExtentsJson="{}" aids={{rulers,grid:false,gridSpacing:32,guides:true,snapping:false,autoSelect:true}} grabGuides camera={camera} container={{current:host}} dispatch={dispatch} onWheel={() => {}} />;
  const view = render(draw(true));
  const ruler = view.container.querySelector<HTMLElement>("[data-paint2d-ruler=horizontal]")!; ruler.setPointerCapture = () => {};
  fireEvent.pointerDown(ruler,{pointerId:1,button:0,clientX:fixture.start[0],clientY:fixture.start[1]});
  view.rerender(draw(false)); view.rerender(draw(true));
  fireEvent.pointerUp(view.container.querySelector<HTMLElement>("[data-paint2d-ruler=horizontal]")!,{pointerId:1,clientX:fixture.end[0],clientY:fixture.end[1]});
  expect(dispatch).not.toHaveBeenCalled();
});

for (const interruption of ["foreign-press", "foreign-cancel", "foreign-lost"]) it(`ignores ${interruption} while a guide pointer owns the drag`, () => {
  const {line,dispatch} = mounted();
  fireEvent.pointerDown(line,{pointerId:1,button:0,clientX:fixture.start[0],clientY:fixture.start[1]});
  fireEvent.pointerMove(line,{pointerId:1,clientX:fixture.end[0],clientY:fixture.end[1]});
  if (interruption === "foreign-press") fireEvent.pointerDown(line,{pointerId:2,button:0,clientX:fixture.start[0],clientY:fixture.start[1]});
  else if (interruption === "foreign-cancel") fireEvent.pointerCancel(line,{pointerId:2});
  else act(() => { line.dispatchEvent(new PointerEvent("lostpointercapture",{bubbles:true,pointerId:2})); });
  fireEvent.pointerUp(line,{pointerId:1,clientX:fixture.end[0],clientY:fixture.end[1]});
  expect(dispatch).toHaveBeenCalledExactlyOnceWith("moveGuide",{index:0,value:fixture.expected});
});
it("drops a drag when its captured pointer is lost", () => {
  const {line,dispatch} = mounted();
  fireEvent.pointerDown(line,{pointerId:1,button:0,clientX:fixture.start[0],clientY:fixture.start[1]});
  fireEvent.pointerMove(line,{pointerId:1,clientX:fixture.end[0],clientY:fixture.end[1]});
  act(() => { line.dispatchEvent(new PointerEvent("lostpointercapture",{bubbles:true,pointerId:1})); });
  fireEvent.pointerUp(line,{pointerId:1,clientX:fixture.end[0],clientY:fixture.end[1]});
  expect(dispatch).not.toHaveBeenCalled();
});

it("ignores a lost-capture notification after a completed release", () => {
  const {line,dispatch} = mounted();
  fireEvent.pointerDown(line,{pointerId:1,button:0,clientX:fixture.start[0],clientY:fixture.start[1]});
  fireEvent.pointerUp(line,{pointerId:1,clientX:fixture.end[0],clientY:fixture.end[1]});
  act(() => { line.dispatchEvent(new PointerEvent("lostpointercapture",{bubbles:true,pointerId:1})); });
  expect(dispatch).toHaveBeenCalledExactlyOnceWith("moveGuide",{index:0,value:fixture.expected});
});
