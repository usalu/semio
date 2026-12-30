// @vitest-environment jsdom
/** 🔍️ Interrupting a Zoom-tool pan settles its visible camera exactly once. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createRef } from "react";
import { vec2 } from "gl-matrix";
import { afterEach, expect, it, vi } from "vitest";
import { ZoomOverlay } from "../🟦️.tsx";
import { observedCameraRefV1 } from "../../../../📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import fixture from "./🔣️cancel.json";

vi.mock("@semio-tech/ui-react", async original => ({ ...(await original<typeof import("@semio-tech/ui-react")>()), useTranslation: () => ({ i18n: { resolvedLanguage: "en" } }) }));
afterEach(() => { cleanup(); vi.restoreAllMocks(); });

function mounted() {
  const [x,y,zoom] = fixture.start;
  const camera = observedCameraRefV1({ x:x!, y:y!, zoom:zoom! });
  const container = createRef<HTMLDivElement>();
  const change = vi.fn((next: { x:number; y:number; zoom:number }, _ended:boolean) => { camera.current = next; });
  const view = render(<div ref={container}><ZoomOverlay camera={camera} container={container} onCameraChange={change} onWheel={() => {}} /></div>);
  container.current!.getBoundingClientRect = () => ({ left:0, top:0, width:100, height:100 } as DOMRect);
  const surface = view.getByRole("application", { name:"Zoom" });
  surface.setPointerCapture = () => {}; surface.releasePointerCapture = () => {}; surface.hasPointerCapture = () => true;
  return { view, surface, camera, change };
}
function startPan(surface: HTMLElement) {
  fireEvent.pointerDown(surface, { pointerId:1, button:1, clientX:fixture.press[0], clientY:fixture.press[1] });
  fireEvent.pointerMove(surface, { pointerId:1, clientX:fixture.move[0], clientY:fixture.move[1] });
}

for (const interruption of fixture.interruptions) it(`settles a pan once on ${interruption}`, () => {
  const { view, surface, change } = mounted();
  startPan(surface);
  const delta = vec2.subtract(vec2.create(), fixture.move as [number,number], fixture.press as [number,number]);
  const oracle = vec2.scale(vec2.create(), delta, -1 / fixture.start[2]!);
  expect([oracle[0],oracle[1],fixture.start[2]]).toEqual(fixture.expected);
  expect(change.mock.calls).toEqual([[{ x:fixture.expected[0],y:fixture.expected[1],zoom:fixture.expected[2] },false]]);
  if(interruption === "pointercancel") fireEvent.pointerCancel(surface, { pointerId:1 });
  else if(interruption === "lostpointercapture") act(() => { surface.dispatchEvent(new PointerEvent("lostpointercapture", { bubbles:true, pointerId:1 })); });
  else if(interruption === "escape") fireEvent.keyDown(surface, { key:"Escape" });
  else if(interruption === "blur") fireEvent.blur(surface);
  else view.unmount();
  const expected = [[{ x:fixture.expected[0],y:fixture.expected[1],zoom:fixture.expected[2] },false],[{ x:fixture.expected[0],y:fixture.expected[1],zoom:fixture.expected[2] },true]];
  expect(change.mock.calls).toEqual(expected);
  if(interruption !== "unmount") fireEvent.pointerUp(surface, { pointerId:1,clientX:fixture.move[0],clientY:fixture.move[1] });
  expect(change.mock.calls).toEqual(expected);
});

for (const interruption of ["pointercancel", "lostpointercapture", "pointerdown"]) it(`ignores ${interruption} from a different pointer`, () => {
  const { surface, change } = mounted();
  startPan(surface);
  if(interruption === "pointercancel") fireEvent.pointerCancel(surface, { pointerId:2 });
  else if(interruption === "lostpointercapture") act(() => { surface.dispatchEvent(new PointerEvent("lostpointercapture", { bubbles:true, pointerId:2 })); });
  else fireEvent.pointerDown(surface, { pointerId:2,button:1,clientX:40,clientY:40 });
  fireEvent.pointerUp(surface, { pointerId:1,clientX:fixture.move[0],clientY:fixture.move[1] });
  expect(change.mock.calls.at(-1)).toEqual([{ x:fixture.expected[0],y:fixture.expected[1],zoom:fixture.expected[2] },true]);
});

it("drops a cancelled zoom rectangle without changing the camera", () => {
  const { surface, change, view } = mounted();
  fireEvent.pointerDown(surface, { pointerId:1, button:0, clientX:20, clientY:30 });
  fireEvent.pointerMove(surface, { pointerId:1, clientX:40, clientY:50 });
  fireEvent.pointerCancel(surface, { pointerId:1 });
  fireEvent.pointerUp(surface, { pointerId:1, clientX:40, clientY:50 });
  view.unmount();
  expect(change).not.toHaveBeenCalled();
});
