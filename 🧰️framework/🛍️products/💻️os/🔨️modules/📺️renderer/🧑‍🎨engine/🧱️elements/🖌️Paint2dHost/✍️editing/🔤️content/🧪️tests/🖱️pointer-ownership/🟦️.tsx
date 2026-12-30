// @vitest-environment jsdom
/** 🖱️ A held content gesture owns activation until it ends or is cancelled. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createRef } from "react";
import { mat2d, vec2 } from "gl-matrix";
import { afterEach, expect, it, vi } from "vitest";
import { ContentEditingOverlay } from "../../🟦️.tsx";
import fixture from "./🔣️.json";

vi.mock("@semio-tech/ui-react", async original => ({ ...(await original<typeof import("@semio-tech/ui-react")>()), useTranslation: () => ({ i18n: { resolvedLanguage: "en" } }) }));
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });
function mounted(tool: "addShape" | "addText" = "addShape") {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  const container = createRef<HTMLDivElement>();
  const camera = { current: { x: 0, y: 0, zoom: 1 }, subscribe: () => () => {} };
  const dispatch = vi.fn();
  const view = render(<div ref={container}><ContentEditingOverlay documentJson={JSON.stringify({ layers: [] })} assetExtentsJson="{}" activeUtility={tool} shapeKind="rectangle" shapeSides={3} textEdit={null} camera={camera} container={container} dispatch={dispatch} /></div>);
  const surface = view.getByRole("application");
  const rect = () => ({ left: 0, top: 0, width: fixture.viewSize[0], height: fixture.viewSize[1] } as DOMRect);
  container.current!.getBoundingClientRect = rect; surface.getBoundingClientRect = rect;
  surface.setPointerCapture = () => {}; surface.releasePointerCapture = () => {}; surface.hasPointerCapture = () => true;
  return { surface, dispatch };
}
for (const key of ["Enter", " "]) it(`ignores ${key} activation until pointer release`, () => {
  const { surface, dispatch } = mounted();
  fireEvent.pointerDown(surface, { pointerId: 1, button: 0, clientX: fixture.press[0], clientY: fixture.press[1] });
  fireEvent.keyDown(surface, { key });
  expect(dispatch).not.toHaveBeenCalled();
  fireEvent.pointerUp(surface, { pointerId: 1, clientX: fixture.release[0], clientY: fixture.release[1] });
  const inverse = mat2d.fromTranslation(mat2d.create(), [-fixture.viewSize[0]! / 2, -fixture.viewSize[1]! / 2]);
  const a = vec2.transformMat2d(vec2.create(), fixture.press as [number, number], inverse), b = vec2.transformMat2d(vec2.create(), fixture.release as [number, number], inverse);
  expect([...a, ...b]).toEqual(fixture.expected);
  expect(dispatch).toHaveBeenCalledExactlyOnceWith("addShapeLayer", { shape: "rectangle", x1: a[0], y1: a[1], x2: b[0], y2: b[1], xs: [], ys: [] });
});

it("Escape cancels a held shape before release", () => {
  const { surface, dispatch } = mounted();
  fireEvent.pointerDown(surface, { pointerId: 1, button: 0, clientX: fixture.press[0], clientY: fixture.press[1] });
  expect(fireEvent.keyDown(surface, { key: "Escape" })).toBe(false);
  fireEvent.pointerUp(surface, { pointerId: 1, clientX: fixture.release[0], clientY: fixture.release[1] });
  expect(dispatch).not.toHaveBeenCalled();
});
it("keyboard activation still draws when no pointer is held", () => {
  const { surface, dispatch } = mounted();
  fireEvent.keyDown(surface, { key: "ArrowRight", shiftKey: true });
  fireEvent.keyDown(surface, { key: "Enter" });
  expect(dispatch).toHaveBeenCalledExactlyOnceWith("addShapeLayer", { shape: "rectangle", x1: 0, y1: 0, x2: 10, y2: 0, xs: [], ys: [] });
});

it("text placement also waits for its pointer", () => {
  const { surface, dispatch } = mounted("addText");
  fireEvent.pointerDown(surface, { pointerId: 1, button: 0, clientX: fixture.press[0], clientY: fixture.press[1] });
  fireEvent.keyDown(surface, { key: "Enter" });
  expect(dispatch).not.toHaveBeenCalled();
  fireEvent.pointerUp(surface, { pointerId: 1, clientX: fixture.release[0], clientY: fixture.release[1] });
  expect(dispatch).toHaveBeenCalledExactlyOnceWith("beginTextEdit", { id: "new:10,10" });
});
it("unrelated keyboard shortcuts continue to propagate", () => {
  const { surface } = mounted();
  fireEvent.pointerDown(surface, { pointerId: 1, button: 0, clientX: fixture.press[0], clientY: fixture.press[1] });
  expect(fireEvent.keyDown(surface, { key: "z", ctrlKey: true })).toBe(true);
});

const loseCapture = (surface: Element, pointerId: number) => act(() => { surface.dispatchEvent(new PointerEvent("lostpointercapture", { bubbles: true, pointerId })); });
for (const tool of ["addShape", "addText"] as const) for (const foreign of ["down", "cancel", "lost"] as const) it(`${tool} retains its pointer through another pointer ${foreign}`, () => {
  const { surface, dispatch } = mounted(tool);
  fireEvent.pointerDown(surface, { pointerId: 1, button: 0, clientX: fixture.press[0], clientY: fixture.press[1] });
  if (foreign === "down") fireEvent.pointerDown(surface, { pointerId: 2, button: 0, clientX: 90, clientY: 90 });
  if (foreign === "cancel") fireEvent.pointerCancel(surface, { pointerId: 2 });
  if (foreign === "lost") loseCapture(surface, 2);
  fireEvent.pointerUp(surface, { pointerId: 1, clientX: fixture.release[0], clientY: fixture.release[1] });
  loseCapture(surface, 1);
  if (tool === "addText") expect(dispatch).toHaveBeenCalledExactlyOnceWith("beginTextEdit", { id: "new:10,10" });
  else {
    const inverse = mat2d.fromTranslation(mat2d.create(), [-fixture.viewSize[0]! / 2, -fixture.viewSize[1]! / 2]);
    const a = vec2.transformMat2d(vec2.create(), fixture.press as [number, number], inverse), b = vec2.transformMat2d(vec2.create(), fixture.release as [number, number], inverse);
    expect(dispatch).toHaveBeenCalledExactlyOnceWith("addShapeLayer", { shape: "rectangle", x1: a[0], y1: a[1], x2: b[0], y2: b[1], xs: [], ys: [] });
  }
});
for (const kind of ["cancel", "lost"] as const) it(`owner ${kind} cancels placement`, () => {
  const { surface, dispatch } = mounted();
  fireEvent.pointerDown(surface, { pointerId: 1, button: 0, clientX: fixture.press[0], clientY: fixture.press[1] });
  if (kind === "cancel") fireEvent.pointerCancel(surface, { pointerId: 1 });
  else loseCapture(surface, 1);
  fireEvent.pointerUp(surface, { pointerId: 1, clientX: fixture.release[0], clientY: fixture.release[1] });
  expect(dispatch).not.toHaveBeenCalled();
});
