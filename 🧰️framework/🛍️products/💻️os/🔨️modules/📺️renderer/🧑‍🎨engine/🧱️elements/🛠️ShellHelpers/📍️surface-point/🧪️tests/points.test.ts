import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { fireEvent } from "@testing-library/react";
import { pasteSurfacePointV1, registerSurfacePointV1, surfacePointV1 } from "../🟦️.ts";
import cases from "./owners.json";

beforeEach(() => vi.stubGlobal("PointerEvent", MouseEvent));
afterEach(() => { document.body.replaceChildren(); vi.unstubAllGlobals(); });

function mount(shell: object, view: typeof cases.views[number]) {
  const element = document.createElement("div");
  element.dataset.drawingSurface = "";
  element.dataset.windowInstanceId = cases.windowId;
  element.getBoundingClientRect = () => new DOMRect(0, 0, view.width, view.height);
  document.body.append(element);
  const release = registerSurfacePointV1(element, (x, y) => ({ x: view.origin + x, y }), shell, cases.windowId);
  return { element, release };
}

it("uses the addressed shell's pointer or its own camera centre and retires each mapper", () => {
  const owners = [{}, {}];
  const [first, second] = cases.views.map((view, index) => mount(owners[index]!, view));
  const read = (index: number) => pasteSurfacePointV1(owners[index]!, cases.windowId);
  try {
    fireEvent.pointerMove(second!.element, { clientX: cases.point.x, clientY: cases.point.y });
    expect(read(1)).toEqual(cases.pointInSecond);
    expect(read(0)).toEqual(cases.views[0]!.center);
    expect(pasteSurfacePointV1(owners[1]!, undefined)).toBeUndefined();
    expect(pasteSurfacePointV1(owners[1]!, "unmounted")).toBeUndefined();
    fireEvent.pointerLeave(second!.element);
    expect(read(1)).toEqual(cases.views[1]!.center);
    second!.release();
    expect(read(1)).toBeUndefined();
    expect(surfacePointV1(second!.element, 0, 0)).toBeUndefined();
  } finally {
    first!.release();
    second!.release();
  }
});

it("keeps a successor when a previous registration releases the same element", () => {
  const owner = {};
  const old = mount(owner, cases.views[0]!);
  const clear = registerSurfacePointV1(old.element, () => cases.point, owner, cases.windowId);
  old.release();
  expect(pasteSurfacePointV1(owner, cases.windowId)).toEqual(cases.point);
  clear();
  expect(pasteSurfacePointV1(owner, cases.windowId)).toBeUndefined();
});

it("requires focus only while multiple canvases are visible in the addressed pane", () => {
  const owner = {};
  const first = mount(owner, cases.views[0]!);
  const second = mount(owner, cases.views[1]!);
  const read = () => pasteSurfacePointV1(owner, cases.windowId);
  try {
    expect(read()).toBeUndefined();
    second.element.tabIndex = 0;
    second.element.focus();
    fireEvent.pointerDown(second.element, { clientX: cases.point.x, clientY: cases.point.y });
    expect(read()).toEqual(cases.pointInSecond);
    fireEvent.pointerCancel(second.element);
    expect(read()).toEqual(cases.views[1]!.center);
    second.element.getBoundingClientRect = () => new DOMRect();
    expect(read()).toEqual(cases.views[0]!.center);
    second.element.remove();
    expect(read()).toEqual(cases.views[0]!.center);
    first.element.remove();
    expect(read()).toBeUndefined();
  } finally {
    first.release();
    second.release();
  }
});
