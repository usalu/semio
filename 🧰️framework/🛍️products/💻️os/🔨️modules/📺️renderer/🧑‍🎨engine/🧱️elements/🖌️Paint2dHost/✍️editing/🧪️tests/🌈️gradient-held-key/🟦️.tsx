// @vitest-environment jsdom
/** 🌈️ A pointer gradient keeps its endpoints while keyboard input occurs. */
import { act, cleanup, fireEvent, render, waitFor } from "@semio-tech/ui-react/test";
import { mat2d, vec2 } from "gl-matrix";
import { afterEach, expect, it, vi } from "vitest";
import { PixelEditingOverlay } from "../../🟦️.tsx";
import fixture from "../🧫️fixtures/🖌️tool-gestures/🔣️.json";
vi.mock("@semio-tech/ui-react", async original => ({ ...(await original<typeof import("@semio-tech/ui-react")>()), useTranslation: () => ({ i18n: { resolvedLanguage: "en" } }) }));
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });
for (const key of ["Enter", "ArrowRight", "Space"]) it(`keeps the pointer gradient when ${key} is pressed`, async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const host = document.createElement("div"); host.getBoundingClientRect = () => ({ left:0, top:0, width:100, height:100 } as DOMRect);
  const dispatch = vi.fn();
  const view = render(<PixelEditingOverlay documentJson={fixture.documentJson} assetsJson="{}" assetExtentsJson="{}" selectionJson={JSON.stringify(["p"])} activeUtility="paintGradient" paintTarget="pixels" maskValue={255} brushSize={8} brushOpacity={1} brushColor="#2878dc" paintTools={fixture.paintTools as never} camera={{current:{x:0,y:0,zoom:1}}} container={{current:host}} dispatch={dispatch} onWheel={() => {}} onCameraChange={() => {}} />);
  const canvas = view.getByRole("application", { name: "Image editor" });
  canvas.setPointerCapture = () => {}; canvas.releasePointerCapture = () => {}; canvas.hasPointerCapture = () => true;
  const pointer = (type:string, at:number[]) => act(() => { canvas.dispatchEvent(new PointerEvent(type, { bubbles:true, pointerId:1, button:0, clientX:at[0], clientY:at[1] })); });
  pointer("pointerdown", fixture.drag.from); pointer("pointermove", fixture.drag.to);
  if (key === "Space") { fireEvent.keyDown(canvas, { key: " ", code: "Space" }); fireEvent.keyUp(canvas, { key: " ", code: "Space" }); }
  else fireEvent.keyDown(canvas, { key });
  pointer("pointerup", fixture.drag.to);
  const matrix = mat2d.fromTranslation(mat2d.create(), [-18,-18]);
  const start = vec2.transformMat2d(vec2.create(), fixture.drag.from as [number,number], matrix), end = vec2.transformMat2d(vec2.create(), fixture.drag.to as [number,number], matrix);
  expect([start[0],start[1],end[0],end[1]]).toEqual([fixture.gradient.startX,fixture.gradient.startY,fixture.gradient.endX,fixture.gradient.endY]);
  await waitFor(() => {
    const calls = dispatch.mock.calls.filter(call => call[0] === "paintGradient");
    expect(calls).toHaveLength(1);
    expect(calls[0]![1]).toMatchObject(fixture.gradient);
  });
});
