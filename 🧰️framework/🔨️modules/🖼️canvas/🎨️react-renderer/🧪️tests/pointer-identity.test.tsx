import { cleanup, render } from "@semio-tech/ui-react/test";
import { createElement } from "react";
import Ajv from "ajv";
import { DatabaseSync } from "node:sqlite";
import tapCases from "./tap-interruption.json" with { type: "json" };
import tapSchema from "./tap-interruption.schema.json" with { type: "json" };
import { afterEach, expect, it, vi } from "vitest";
import fixture from "./pointer-identity.json" with { type: "json" };
import { CANVAS_TOUCH_SLOP_PX, WasmCanvas } from "../🟦️.tsx";

afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });

it("carries the captured pointer through release and cancellation", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 100, bottom: 100, width: 100, height: 100, toJSON() {} } as DOMRect);
  const session = { attachCanvas: async () => {}, setSize() {}, renderFrame() {}, pointerDown: vi.fn(), pointerMove: vi.fn(), pointerUp: vi.fn(), pointerCancel: vi.fn() };
  const view = render(createElement(WasmCanvas, { sessionFactory: () => session }));
  const canvas = view.container.querySelector("canvas")!;
  await new Promise((resolve) => setTimeout(resolve, 0));
  const captured = new Set<number>();
  canvas.setPointerCapture = (id) => { captured.add(id); };
  canvas.hasPointerCapture = (id) => captured.has(id);
  canvas.releasePointerCapture = (id) => { captured.delete(id); };
  const event = (type: string, pointerId: number) => {
    const e = new Event(type, { bubbles: true });
    Object.assign(e, { pointerId, clientX: 20, clientY: 30, button: 0, shiftKey: false, ctrlKey: false, metaKey: false, altKey: false });
    canvas.dispatchEvent(e);
  };
  event("pointerdown", fixture.down);
  event("pointermove", fixture.foreign);
  event("pointerup", fixture.foreign);
  event("pointermove", fixture.release);
  event("pointerup", fixture.release);
  event("pointerdown", fixture.cancel);
  event("pointercancel", fixture.cancel);
  expect(session.pointerDown.mock.calls.map((call) => call.at(-1))).toEqual([fixture.down, fixture.cancel]);
  expect(session.pointerMove.mock.calls.map((call) => call.at(-1))).toEqual([fixture.release]);
  expect(session.pointerUp.mock.calls.map((call) => call.at(-1))).toEqual([fixture.release]);
  expect(session.pointerCancel.mock.calls.map((call) => call.at(-1))).toEqual([fixture.cancel]);
});

it("passes coalesced pen positions and pressure without replaying the parent move", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 10, y: 20, left: 10, top: 20, right: 110, bottom: 120, width: 100, height: 100, toJSON() {} } as DOMRect);
  const session = {
    attachCanvas: async () => {}, setSize() {}, renderFrame() {},
    pointerDown: vi.fn(), pointerMove: vi.fn(), pointerMoveBatch: vi.fn(() => true), pointerUp: vi.fn(),
  };
  const view = render(createElement(WasmCanvas, { sessionFactory: () => session }));
  const canvas = view.container.querySelector("canvas")!;
  await new Promise(resolve => setTimeout(resolve, 0));
  canvas.setPointerCapture = vi.fn();
  canvas.hasPointerCapture = () => true;
  canvas.releasePointerCapture = vi.fn();
  const point = ([clientX, clientY, pressure]: readonly number[], pointerId: number) => ({
    clientX, clientY, pressure, pointerId, pointerType: "pen", buttons: 1, button: 0,
    shiftKey: true, ctrlKey: false, altKey: false, metaKey: false,
  });
  const send = (type: string, pointerId: number, values: readonly number[], samples: readonly (readonly number[])[] = []) => {
    canvas.dispatchEvent(Object.assign(new Event(type, { bubbles: true }), point(values, pointerId), {
      getCoalescedEvents: () => samples.map(sample => point(sample, pointerId)),
    }));
  };
  const { parent, points } = fixture.coalesced;
  send("pointerdown", fixture.down, [20, 30, 0.1]);
  send("pointermove", fixture.foreign, parent, points);
  send("pointermove", fixture.down, parent, points);
  expect(session.pointerMoveBatch).toHaveBeenCalledTimes(1);
  expect(session.pointerMoveBatch).toHaveBeenCalledWith(points.map(([x, y, pressure]) => ({
    x: x! - 10, y: y! - 20, modifiers: { pressure, pointerType: "pen", shift: true, ctrl: false, alt: false, meta: false },
  })));
  expect(session.pointerMove).not.toHaveBeenCalled();
  send("pointermove", fixture.down, parent);
  session.pointerMoveBatch.mockReturnValue(false);
  send("pointermove", fixture.down, parent, points);
  expect(session.pointerMove.mock.calls.map(args => args.slice(0, 2))).toEqual([[30, 15], [30, 15]]);
  send("pointerup", fixture.down, parent);
  expect(session.pointerUp).toHaveBeenCalledTimes(1);
});

it.each(tapCases.cases)("does not join taps across $name", async ({ events, doubleClicks, touchTaps }) => {
  expect(new Ajv().validate(tapSchema, tapCases)).toBe(true);
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 100, bottom: 100, width: 100, height: 100, toJSON() {} } as DOMRect);
  const session = { attachCanvas: async () => {}, setSize() {}, renderFrame() {}, pointerDown: vi.fn(), pointerUp: vi.fn(), pointerCancel: vi.fn(), pointerInterrupted: vi.fn(), doubleClick: vi.fn() };
  const onTouchTap = vi.fn();
  const view = render(createElement(WasmCanvas, { sessionFactory: () => session, onTouchTap })), canvas = view.container.querySelector("canvas")!;
  await new Promise(resolve => setTimeout(resolve, 0)); canvas.setPointerCapture = () => {}; canvas.hasPointerCapture = () => false;
  for (const [type, id, time, x] of events) {
    const event = Object.assign(new Event(type as string, { bubbles: true }), { pointerId: id, pointerType: "touch", clientX: x, clientY: 30, buttons: type === "pointerdown" ? 1 : 0, button: 0 });
    Object.defineProperty(event, "timeStamp", { value: time }); canvas.dispatchEvent(event);
  }
  using sqlite = new DatabaseSync(":memory:"); const expected = sqlite.prepare("select ? as count").get(doubleClicks) as { count: number };
  expect(session.doubleClick).toHaveBeenCalledTimes(expected.count);
  const taps = sqlite.prepare(`
    with events as (
      select value ->> 0 as kind, value ->> 1 as pointer, value ->> 2 as at, value ->> 3 as x from json_each(?)
    ), contacts as (
      select d.pointer, d.at as began, e.at as ended, d.x as startX, e.x as endX, e.kind
      from events d join events e on d.pointer = e.pointer and d.at < e.at
      where d.kind = 'pointerdown' and e.kind in ('pointerup', 'pointercancel')
    )
    select tap.endX as x from contacts tap
    where tap.kind = 'pointerup' and abs(tap.endX - tap.startX) < ?
      and not exists (
        select 1 from contacts other where other.pointer != tap.pointer
          and other.began < tap.ended and other.ended > tap.began
      )
    order by tap.ended
  `).all(JSON.stringify(events), CANVAS_TOUCH_SLOP_PX) as {x: number}[];
  expect(taps.map(({x}) => [x, 30])).toEqual(touchTaps);
  expect(onTouchTap.mock.calls).toEqual(touchTaps);
});
