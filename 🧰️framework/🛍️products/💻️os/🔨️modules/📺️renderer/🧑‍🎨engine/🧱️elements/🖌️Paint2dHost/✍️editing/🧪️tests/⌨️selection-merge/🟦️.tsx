// @vitest-environment jsdom
/** ⌨️ Selection modifier chords preserve keyboard marquee intent. */
import { cleanup, fireEvent, render, waitFor } from "@semio-tech/ui-react/test";
import { vec2 } from "gl-matrix";
import { afterEach, expect, it, vi } from "vitest";
import { PixelEditingOverlay } from "../../🟦️.tsx";
import fixture from "./🔣️.json";
vi.mock("@semio-tech/ui-react", async original => ({ ...(await original<typeof import("@semio-tech/ui-react")>()), useTranslation: () => ({ i18n: { resolvedLanguage: "en" } }) }));
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });
for (const tool of ["selectMarquee", "selectEllipse", "selectLasso"] as const) for (const row of fixture.cases) it(`${tool} ${row.modifier} ${row.mode} via keyboard`, async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const host = document.createElement("div"); host.getBoundingClientRect = () => ({left:0,top:0,width:100,height:100} as DOMRect);
  const dispatch = vi.fn();
  const view = render(<PixelEditingOverlay documentJson={JSON.stringify({layers:[{kind:"pixel",id:"p",width:fixture.width,height:fixture.height}]})} assetsJson="{}" assetExtentsJson="{}" selectionJson={JSON.stringify(["p"])} activeUtility={tool} paintTarget="pixels" maskValue={255} brushSize={1} brushOpacity={1} brushColor="#2878dc" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={() => {}} onCameraChange={() => {}} />);
  const surface = view.getByRole("application", { name: "Image editor" });
  fireEvent.keyDown(surface, { key:"ArrowRight", shiftKey:true });
  expect(fireEvent.keyDown(surface, { key:"Enter", [row.modifier]:true, shiftKey:row.shift })).toBe(false);
  const start = vec2.fromValues(fixture.width / 2, fixture.height / 2), end = vec2.add(vec2.create(), start, vec2.fromValues(2, 1));
  await waitFor(() => expect(dispatch).toHaveBeenCalledWith("selectPixels", expect.objectContaining({ layerId:"p", target:"pixels", method:tool === "selectEllipse" ? "ellipse" : "rectangle", mode:row.mode, path:JSON.stringify([[...start],[...end]]) }), expect.anything()));
});

it("a held pointer keeps ownership and unrelated shortcuts propagate", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const host = document.createElement("div"); host.getBoundingClientRect = () => ({left:0,top:0,width:100,height:100} as DOMRect);
  const dispatch = vi.fn();
  const view = render(<PixelEditingOverlay documentJson={JSON.stringify({layers:[{kind:"pixel",id:"p",width:fixture.width,height:fixture.height}]})} assetsJson="{}" assetExtentsJson="{}" selectionJson={JSON.stringify(["p"])} activeUtility="selectMarquee" paintTarget="pixels" maskValue={255} brushSize={1} brushOpacity={1} brushColor="#2878dc" camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={() => {}} onCameraChange={() => {}} />);
  const surface = view.getByRole("application", { name: "Image editor" });
  surface.setPointerCapture = () => {}; surface.releasePointerCapture = () => {}; surface.hasPointerCapture = () => true;
  fireEvent.pointerDown(surface, { pointerId:1, button:0, clientX:50, clientY:50 });
  expect(fireEvent.keyDown(surface, {key:"Enter", altKey:true})).toBe(false);
  expect(fireEvent.keyDown(surface, {key:"z", ctrlKey:true})).toBe(true);
  expect(dispatch).not.toHaveBeenCalled();
  fireEvent.pointerUp(surface, { pointerId:1, clientX:60, clientY:60 });
  await waitFor(() => expect(dispatch).toHaveBeenCalledTimes(1));
  expect(dispatch).toHaveBeenCalledWith("selectPixels", expect.objectContaining({ method:"rectangle", mode:"replace" }), expect.anything());
});
