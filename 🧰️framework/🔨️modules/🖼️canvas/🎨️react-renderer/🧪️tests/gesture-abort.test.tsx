import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import React, { createElement } from "react";
import Ajv from "ajv";
import { DatabaseSync } from "node:sqlite";
import touchRelease from "./touch-release-travel.json" with { type: "json" };
import touchReleaseSchema from "./touch-release-travel.schema.json" with { type: "json" };
import horizontalWheel from "./horizontal-wheel.json" with { type: "json" };
import horizontalWheelSchema from "./horizontal-wheel.schema.json" with { type: "json" };
import fixture from "./hover-keyboard.json" with { type: "json" };
import schema from "./hover-keyboard.schema.json" with { type: "json" };
import contextCase from "./context-loss-two.json" with { type: "json" };
import contextSchema from "./context-loss-two.schema.json" with { type: "json" };
import handoff from "./keyboard-pointer-handoff.json" with { type: "json" };
import handoffSchema from "./keyboard-pointer-handoff.schema.json" with { type: "json" };
import physicalOwner from "./physical-keyboard-owner.json" with { type: "json" };
import physicalOwnerSchema from "./physical-keyboard-owner.schema.json" with { type: "json" };
import keyPinch from "./keyboard-pinch.json" with { type: "json" };
import keyPinchSchema from "./keyboard-pinch.schema.json" with { type: "json" };
import keyContext from "./context-keyboard.json" with { type: "json" };
import keyContextSchema from "./context-keyboard.schema.json" with { type: "json" };
import penPreemption from "./pen-preemption.json" with { type: "json" };
import penPreemptionReentry from "./pen-preemption-reentry.json" with { type: "json" };
import penPreemptionMissingUp from "./pen-preemption-missing-up.json" with { type: "json" };
import penPreemptionSchema from "./pen-preemption.schema.json" with { type: "json" };
import { useCanvasKeyboardCursorV1 } from "../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎯️keyboard-cursor/🟦️.tsx";
import { observedCameraRefV1 } from "../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import { JsonLayersCanvasSession } from "../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts";
import { afterEach, expect, it, vi } from "vitest";
import { WasmCanvas } from "../🟦️.tsx";

afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });

it.each([["another palm lands",penPreemption],["the preempted touch id is reused",penPreemptionReentry],["the old touch has no terminal event",penPreemptionMissingUp]] as const)("keeps pen ownership and re-entry when %s", async (_name,fixture) => {
  expect(new Ajv().validate(penPreemptionSchema,fixture)).toBe(true);
  vi.stubGlobal("ResizeObserver",class {observe(){} disconnect(){} unobserve(){}});
  vi.spyOn(Element.prototype,"getBoundingClientRect").mockReturnValue({x:0,y:0,left:0,top:0,right:100,bottom:100,width:100,height:100,toJSON(){}} as DOMRect);
  const calls:Array<{action:string;args:Record<string,unknown>}> = [];
  const session=new JsonLayersCanvasSession(()=>JSON.stringify([{role:"meta",utility:"pencil"}]),{x:0,y:0,zoom:1},()=>{},(action,args={})=>{calls.push({action,args});});
  vi.spyOn(session,"attachCanvas").mockResolvedValue(undefined);vi.spyOn(session,"renderFrame").mockImplementation(()=>{});
  const down=vi.spyOn(session,"pointerDown"),move=vi.spyOn(session,"pointerMove"),up=vi.spyOn(session,"pointerUp"),pinch=vi.spyOn(session,"pinch");
  const view=render(createElement(WasmCanvas,{sessionFactory:()=>session})),canvas=view.container.querySelector("canvas")!;
  await new Promise(resolve=>setTimeout(resolve,0));canvas.setPointerCapture=()=>{};canvas.hasPointerCapture=()=>false;
  for(const event of fixture.events){
    await act(async()=>{const dispatched=Object.assign(new Event(event.type,{bubbles:true}),{pointerId:event.id,pointerType:event.kind,clientX:event.x,clientY:30,button:0,buttons:event.type==="pointerup"?0:1,shiftKey:false,ctrlKey:false,metaKey:false,altKey:false,pressure:0.5});Object.defineProperty(dispatched,"timeStamp",{value:event.at});("target" in event?window:canvas).dispatchEvent(dispatched);await new Promise(resolve=>setTimeout(resolve,10));});
  }
  expect(down.mock.calls.map(args=>args.at(-1))).toEqual(fixture.downs);
  expect(move.mock.calls.map(args=>args.at(-1))).toEqual(fixture.moves);
  expect(up.mock.calls.map(args=>args.at(-1))).toEqual(fixture.ups);
  expect(pinch).not.toHaveBeenCalled();
  await vi.waitFor(()=>expect(calls.filter(call=>call.action==="canvasPointerUp")).toHaveLength(fixture.cancelled+fixture.completed));
  using sqlite=new DatabaseSync(":memory:");const expected=sqlite.prepare("select json_array_length(?) - json_array_length(?) as cancelled, json_array_length(?) as completed").get(JSON.stringify(fixture.downs),JSON.stringify(fixture.ups),JSON.stringify(fixture.ups)) as {cancelled:number;completed:number};
  expect(expected).toEqual({cancelled:fixture.cancelled,completed:fixture.completed});
  expect(calls.filter(call=>call.action==="canvasPointerUp"&&call.args.cancelled===true)).toHaveLength(expected.cancelled);
  expect(calls.filter(call=>call.action==="canvasPointerUp"&&call.args.cancelled===false)).toHaveLength(expected.completed);
});

it("ends a running gesture when the window loses focus and ignores a palm beside the pen", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 100, bottom: 100, width: 100, height: 100, toJSON() {} } as DOMRect);
  const session = { attachCanvas: async () => {}, setSize() {}, renderFrame() {}, pointerDown: vi.fn(), pointerMove: vi.fn(), pointerUp: vi.fn(), pointerCancel: vi.fn() };
  const view = render(createElement(WasmCanvas, { sessionFactory: () => session }));
  const canvas = view.container.querySelector("canvas")!;
  await new Promise((resolve) => setTimeout(resolve, 0));
  canvas.setPointerCapture = () => {};
  canvas.hasPointerCapture = () => false;
  const event = (type: string, pointerId: number, pointerType = "mouse", buttons = 1) => {
    const e = new Event(type, { bubbles: true });
    Object.assign(e, { pointerId, pointerType, buttons, clientX: 20, clientY: 30, button: 0, shiftKey: false, ctrlKey: false, metaKey: false, altKey: false });
    canvas.dispatchEvent(e);
  };
  event("pointerdown", 1);
  window.dispatchEvent(new Event("blur"));
  event("pointerup", 1);
  expect(session.pointerCancel.mock.calls.map((call) => call.at(-1))).toEqual([1]);
  expect(session.pointerUp).not.toHaveBeenCalled();
  event("pointermove", 1, "mouse", 0);
  expect(session.pointerMove).toHaveBeenCalledTimes(1);
  event("pointerdown", 2, "pen");
  event("pointerdown", 3, "touch");
  event("pointerup", 3, "touch");
  event("pointerup", 2, "pen");
  expect(session.pointerDown.mock.calls.map((call) => call.at(-1))).toEqual([1, 2]);
  expect(session.pointerUp.mock.calls.map((call) => call.at(-1))).toEqual([2]);
});

it("tells a gesture the system takes away from one a second finger ends", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 100, bottom: 100, width: 100, height: 100, toJSON() {} } as DOMRect);
  const session = { attachCanvas: async () => {}, setSize() {}, renderFrame() {}, pointerDown: vi.fn(), pointerMove: vi.fn(), pointerUp: vi.fn(), pointerCancel: vi.fn(), pointerInterrupted: vi.fn() };
  const view = render(createElement(WasmCanvas, { sessionFactory: () => session }));
  const canvas = view.container.querySelector("canvas")!;
  await new Promise((resolve) => setTimeout(resolve, 0));
  canvas.setPointerCapture = () => {};
  canvas.hasPointerCapture = () => false;
  const event = (type: string, pointerId: number, pointerType = "mouse") => {
    const e = new Event(type, { bubbles: true });
    Object.assign(e, { pointerId, pointerType, buttons: 1, clientX: 20 + pointerId, clientY: 30, button: 0, shiftKey: false, ctrlKey: false, metaKey: false, altKey: false });
    canvas.dispatchEvent(e);
  };
  event("pointerdown", 1);
  event("pointercancel", 1);
  expect([session.pointerInterrupted.mock.calls.length, session.pointerCancel.mock.calls.length]).toEqual([1, 0]);
  event("pointerdown", 2, "touch");
  event("pointerdown", 3, "touch");
  expect([session.pointerInterrupted.mock.calls.length, session.pointerCancel.mock.calls.length]).toEqual([1, 1]);
});

it("interrupts a held gesture once before detaching its replaced session", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 100, bottom: 100, width: 100, height: 100, toJSON() {} } as DOMRect);
  const calls: string[] = [];
  const session = { attachCanvas: async () => {}, setSize() {}, renderFrame() {}, pointerDown: vi.fn(), pointerMove: vi.fn(), pointerUp: vi.fn(), pointerInterrupted: vi.fn((id) => calls.push(`interrupt:${id}`)), detachGpu: vi.fn(() => calls.push("detach")) };
  const next = { attachCanvas: async () => {}, setSize() {}, renderFrame() {}, pointerInterrupted: vi.fn(), detachGpu: vi.fn() };
  const view = render(createElement(WasmCanvas, { sessionFactory: () => session }));
  const canvas = view.container.querySelector("canvas")!;
  await new Promise((resolve) => setTimeout(resolve, 0));
  canvas.setPointerCapture = () => {};
  canvas.hasPointerCapture = () => false;
  const event = (type: string, x: number) => {
    const e = new Event(type, { bubbles: true });
    Object.assign(e, { pointerId: 7, pointerType: "mouse", buttons: type === "pointerup" ? 0 : 1, clientX: x, clientY: 30, button: 0, shiftKey: false, ctrlKey: false, metaKey: false, altKey: false });
    canvas.dispatchEvent(e);
  };
  event("pointerdown", 20);
  event("pointermove", 40);
  view.rerender(createElement(WasmCanvas, { sessionFactory: () => next }));
  event("pointerup", 40);
  expect(session.pointerMove).toHaveBeenCalledTimes(1);
  expect(calls).toEqual(["interrupt:7", "detach"]);
  expect(session.pointerUp).not.toHaveBeenCalled();
  view.unmount();
  expect(next.pointerInterrupted).not.toHaveBeenCalled();
  expect(next.detachGpu).toHaveBeenCalledTimes(1);
});

it("does not interrupt an idle session during Strict Mode effect replay", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 100, bottom: 100, width: 100, height: 100, toJSON() {} } as DOMRect);
  const sessions: Array<{ pointerInterrupted: ReturnType<typeof vi.fn>; detachGpu: ReturnType<typeof vi.fn> }> = [];
  const sessionFactory = () => {
    const session = { attachCanvas: async () => {}, setSize() {}, renderFrame() {}, pointerInterrupted: vi.fn(), detachGpu: vi.fn() };
    sessions.push(session);
    return session;
  };
  const view = render(createElement(React.StrictMode, null, createElement(WasmCanvas, { sessionFactory })));
  await new Promise((resolve) => setTimeout(resolve, 0));
  view.unmount();
  expect(sessions.length).toBe(2);
  for (const session of sessions) {
    expect(session.pointerInterrupted).not.toHaveBeenCalled();
    expect(session.detachGpu).toHaveBeenCalledTimes(1);
  }
});

it("discards a touch press that loses capture before the next pen stroke", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 100, bottom: 100, width: 100, height: 100, toJSON() {} } as DOMRect);
  const session = { attachCanvas: async () => {}, setSize() {}, renderFrame() {}, pointerDown: vi.fn(), pointerMove: vi.fn(), pointerUp: vi.fn(), pointerInterrupted: vi.fn() };
  const view = render(createElement(WasmCanvas, { sessionFactory: () => session }));
  const canvas = view.container.querySelector("canvas")!;
  await new Promise(resolve => setTimeout(resolve, 0));
  canvas.setPointerCapture = () => {};
  canvas.hasPointerCapture = () => false;
  const event = (type: string, pointerId: number, pointerType: string, clientX: number) => {
    canvas.dispatchEvent(Object.assign(new Event(type, { bubbles: true }), { pointerId, pointerType, clientX, clientY: 30, buttons: type === "pointerup" ? 0 : 1, button: 0 }));
  };
  event("pointerdown", 1, "touch", 20);
  event("lostpointercapture", 1, "touch", 20);
  event("pointerdown", 2, "pen", 50);
  event("pointermove", 2, "pen", 51);
  event("pointerup", 2, "pen", 60);
  expect(session.pointerDown.mock.calls.map(args => args.at(-1))).toEqual([2]);
  expect(session.pointerMove.mock.calls.map(args => args.at(-1))).toEqual([2]);
  expect(session.pointerUp.mock.calls.map(args => args.at(-1))).toEqual([2]);
});

it("does not interrupt a keyboard stroke when a hovering mouse leaves", async () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 100, bottom: 100, width: 100, height: 100, toJSON() {} } as DOMRect);
  const calls: Array<{ action: string; args: Record<string, unknown> }> = [];
  const session = new JsonLayersCanvasSession(() => JSON.stringify([{ role: "meta", utility: "pencil" }]), { x: 0, y: 0, zoom: 1 }, () => {}, (action, args = {}) => { calls.push({ action, args }); });
  vi.spyOn(session, "attachCanvas").mockResolvedValue(undefined); vi.spyOn(session, "renderFrame").mockImplementation(() => {});
  const view = render(createElement(WasmCanvas, { sessionFactory: () => session })); const canvas = view.container.querySelector("canvas")!;
  await new Promise(resolve => setTimeout(resolve, 0)); canvas.hasPointerCapture = () => false;
  session.pointerDown(fixture.start[0]!, fixture.start[1]!, 0, false); session.pointerMove(fixture.end[0]!, fixture.end[1]!);
  const lane = session.gestureLane()!; expect(lane.held()).not.toBeNull();
  canvas.dispatchEvent(Object.assign(new Event("pointerleave", { bubbles: true }), { pointerId: fixture.mouseId, pointerType: "mouse", buttons: 0, clientX: 120, clientY: 30 }));
  expect(lane.held()).not.toBeNull(); expect(calls.filter(call => call.action === "canvasPointerUp")).toHaveLength(0);
  session.pointerUp(fixture.end[0]!, fixture.end[1]!); expect(lane.held()).toBeNull();
  using sqlite = new DatabaseSync(":memory:"); const expected = sqlite.prepare("select ? as count").get(fixture.expectedUps) as { count: number };
  expect(calls.filter(call => call.action === "canvasPointerUp")).toHaveLength(expected.count);
});

it("interrupts and repaints only the canvas whose context was lost", async () => {
  expect(new Ajv().validate(contextSchema, contextCase)).toBe(true);
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 100, bottom: 100, width: 100, height: 100, toJSON() {} } as DOMRect);
  const make = () => ({ attachCanvas: async () => {}, setSize() {}, renderFrame: vi.fn(), pointerDown: vi.fn(), pointerMove: vi.fn(), pointerUp: vi.fn(), pointerInterrupted: vi.fn() });
  const first = make(), second = make();
  const view = render(createElement(React.Fragment, null, createElement(WasmCanvas, { sessionFactory: () => first }), createElement(WasmCanvas, { sessionFactory: () => second })));
  const [a, b] = Array.from(view.container.querySelectorAll("canvas")); await new Promise(resolve => setTimeout(resolve, 0));
  for (const canvas of [a!, b!]) { canvas.setPointerCapture = () => {}; canvas.hasPointerCapture = () => false; }
  const send = (canvas: HTMLCanvasElement, type: string, id: number, x: number, y: number) => canvas.dispatchEvent(Object.assign(new Event(type, { bubbles: true }), { pointerId: id, pointerType: "touch", clientX: x, clientY: y, buttons: type === "pointerup" ? 0 : 1, button: 0 }));
  send(a!, "pointerdown", contextCase.first, ...contextCase.firstPosition as [number, number]); send(a!, "pointermove", contextCase.first, contextCase.firstPosition[0]! + contextCase.travel, contextCase.firstPosition[1]!);
  send(b!, "pointerdown", contextCase.second, ...contextCase.secondPosition as [number, number]); send(b!, "pointermove", contextCase.second, contextCase.secondPosition[0]! + contextCase.travel, contextCase.secondPosition[1]!);
  a!.dispatchEvent(new Event("contextlost"));
  using sqlite = new DatabaseSync(":memory:");const expected = sqlite.prepare("select ? as interrupted, ? as released").get(contextCase.firstInterrupted,contextCase.secondReleased) as { interrupted: number; released: number };
  expect(first.pointerInterrupted).toHaveBeenCalledTimes(expected.interrupted); expect(first.pointerInterrupted).toHaveBeenCalledWith(contextCase.first); expect(second.pointerInterrupted).not.toHaveBeenCalled();
  send(a!, "pointerup", contextCase.first, ...contextCase.firstPosition as [number, number]); send(b!, "pointerup", contextCase.second, ...contextCase.secondPosition as [number, number]);
  expect(first.pointerUp).not.toHaveBeenCalled(); expect(second.pointerUp).toHaveBeenCalledTimes(expected.released);
  const before = [first.renderFrame.mock.calls.length, second.renderFrame.mock.calls.length]; a!.dispatchEvent(new Event("contextrestored"));
  expect(first.renderFrame).toHaveBeenCalledTimes(before[0]! + 1); expect(second.renderFrame).toHaveBeenCalledTimes(before[1]!);
  view.unmount(); a!.dispatchEvent(new Event("contextrestored")); expect(first.renderFrame).toHaveBeenCalledTimes(before[0]! + 1);
});

it("repaints a noninteractive canvas after its context is restored", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 100, bottom: 100, width: 100, height: 100, toJSON() {} } as DOMRect);
  const session = { attachCanvas: async () => {}, setSize() {}, renderFrame: vi.fn(), pointerInterrupted: vi.fn() };
  const view = render(createElement(WasmCanvas, { sessionFactory: () => session, enablePointer: false })), canvas = view.container.querySelector("canvas")!;
  await new Promise(resolve => setTimeout(resolve, 0)); const before = session.renderFrame.mock.calls.length;
  canvas.dispatchEvent(new Event("contextlost")); canvas.dispatchEvent(new Event("contextrestored"));
  expect(session.renderFrame).toHaveBeenCalledTimes(before + 1); expect(session.pointerInterrupted).not.toHaveBeenCalled();
});

it("interrupts only the affected keyboard-held session on context loss", async () => {
  expect(new Ajv().validate(keyContextSchema, keyContext)).toBe(true);
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 800, bottom: 600, width: 800, height: 600, toJSON() {} } as DOMRect);
  const meta = JSON.stringify([{ role: "meta", utility: "pencil", keyboardCursor: { mode: "drag", finish: "canvasCommitDraft" } }]), camera = observedCameraRefV1({ x: 0, y: 0, zoom: 1 });
  const calls: Array<{ action: string; args: Record<string, unknown> }> = [];
  const first = new JsonLayersCanvasSession(() => meta, camera.current, () => {}, (action, args = {}) => { calls.push({ action, args }); });
  vi.spyOn(first, "attachCanvas").mockResolvedValue(undefined); vi.spyOn(first, "renderFrame").mockImplementation(() => {}); const interrupted = vi.spyOn(first, "pointerInterrupted");
  const second = { attachCanvas: async () => {}, setSize() {}, renderFrame() {}, pointerDown: vi.fn(), pointerUp: vi.fn(), pointerInterrupted: vi.fn() };
  const factoryA = () => first, factoryB = () => second;
  function First() { const cursor = useCanvasKeyboardCursorV1({ layersJson: meta, camera, pointer: () => first, onFinish: () => {} });
    return createElement("div", { tabIndex: 0, "data-key-surface": "", onKeyDown: cursor.onKeyDown }, createElement(WasmCanvas, { sessionFactory: factoryA, onContextLost: cursor.interruptHeld } as never), cursor.crosshair); }
  const view = render(createElement(React.Fragment, null, createElement(First), createElement(WasmCanvas, { sessionFactory: factoryB })));
  const surface = view.container.querySelector<HTMLElement>("[data-key-surface]")!, [a, b] = Array.from(view.container.querySelectorAll("canvas"));
  await new Promise(resolve => setTimeout(resolve, 0)); for (const canvas of [a!, b!]) { canvas.setPointerCapture = () => {}; canvas.hasPointerCapture = () => false; }
  fireEvent.keyDown(surface, { key: "ArrowRight" }); fireEvent.keyDown(surface, { key: "Enter" }); fireEvent.keyDown(surface, { key: "ArrowRight" });
  expect(first.gestureLane()!.held()).not.toBeNull();
  b!.dispatchEvent(Object.assign(new Event("pointerdown", { bubbles: true }), { pointerId: keyContext.second, pointerType: "mouse", clientX: 20, clientY: 30, buttons: 1, button: 0 }));
  expect(first.gestureLane()!.held()).not.toBeNull();
  act(() => a!.dispatchEvent(new Event("contextlost"))); act(() => a!.dispatchEvent(new Event("contextlost")));
  expect(first.gestureLane()!.held()).toBeNull(); expect(interrupted).toHaveBeenCalledTimes(keyContext.interruptions); expect(second.pointerInterrupted).not.toHaveBeenCalled();
  expect(view.container.querySelector<HTMLElement>("[data-canvas-keyboard-cursor]")!.dataset.canvasKeyboardCursor).toBe("up");
  b!.dispatchEvent(Object.assign(new Event("pointerup", { bubbles: true }), { pointerId: keyContext.second, pointerType: "mouse", clientX: 30, clientY: 30, buttons: 0, button: 0 })); expect(second.pointerUp).toHaveBeenCalledTimes(1);
  await act(async () => { await Promise.resolve(); }); using sqlite = new DatabaseSync(":memory:"); const expected = sqlite.prepare("select ? as count").get(keyContext.ups) as { count: number };
  const ups = calls.filter(call => call.action === "canvasPointerUp"); expect(ups).toHaveLength(expected.count); expect([ups[0]!.args.x, ups[0]!.args.y, ups[0]!.args.cancelled]).toEqual([...keyContext.end, false]);
});

it("does not interrupt the same session twice for overlapping physical and keyboard input", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 800, bottom: 600, width: 800, height: 600, toJSON() {} } as DOMRect);
  const meta = JSON.stringify([{ role: "meta", utility: "pencil", keyboardCursor: { mode: "drag", finish: "canvasCommitDraft" } }]), camera = observedCameraRefV1({ x: 0, y: 0, zoom: 1 });
  const session = { attachCanvas: async () => {}, setSize() {}, renderFrame() {}, pointerDown: vi.fn(), pointerMove: vi.fn(), pointerUp: vi.fn(), pointerInterrupted: vi.fn(), moveCamera: vi.fn() }, factory = () => session;
  function Pane() { const cursor = useCanvasKeyboardCursorV1({ layersJson: meta, camera, pointer: () => session, onFinish: () => {} }); return createElement("div", { tabIndex: 0, "data-key-surface": "", onKeyDown: cursor.onKeyDown }, createElement(WasmCanvas, { sessionFactory: factory, onContextLost: cursor.interruptHeld } as never), cursor.crosshair); }
  const view = render(createElement(Pane)), surface = view.container.querySelector<HTMLElement>("[data-key-surface]")!, canvas = view.container.querySelector("canvas")!;
  await new Promise(resolve => setTimeout(resolve, 0)); canvas.setPointerCapture = () => {}; canvas.hasPointerCapture = () => false;
  fireEvent.keyDown(surface, { key: "ArrowRight" }); fireEvent.keyDown(surface, { key: "Enter" });
  canvas.dispatchEvent(Object.assign(new Event("pointerdown", { bubbles: true }), { pointerId: keyContext.overlapId, pointerType: "mouse", clientX: 20, clientY: 30, buttons: 1, button: 0 }));
  act(() => canvas.dispatchEvent(new Event("contextlost")));
  expect(session.pointerInterrupted).toHaveBeenCalledTimes(keyContext.interruptions); expect(session.pointerInterrupted).toHaveBeenCalledWith(keyContext.overlapId);
  expect(view.container.querySelector<HTMLElement>("[data-canvas-keyboard-cursor]")!.dataset.canvasKeyboardCursor).toBe("up");
});

it.each(["mouse", "pen", "touch"] as const)("finishes a held keyboard stroke before %s starts another", async pointerType => {
  expect(new Ajv().validate(handoffSchema, handoff)).toBe(true);
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 800, bottom: 600, width: 800, height: 600, toJSON() {} } as DOMRect);
  const meta = JSON.stringify([{ role: "meta", utility: "pencil", keyboardCursor: { mode: "drag", finish: "canvasCommitDraft" } }]), camera = observedCameraRefV1({ x: 0, y: 0, zoom: 1 });
  const calls: Array<{ action: string; args: Record<string, unknown> }> = [];
  const session = new JsonLayersCanvasSession(() => meta, camera.current, () => {}, (action, args = {}) => { calls.push({ action, args }); });
  vi.spyOn(session, "attachCanvas").mockResolvedValue(undefined);vi.spyOn(session, "renderFrame").mockImplementation(() => {});const factory = () => session;
  function Pane() { const cursor = useCanvasKeyboardCursorV1({ layersJson: meta, camera, pointer: () => session, onFinish: () => {} });return createElement("div", { tabIndex: 0, "data-key-surface": "", onKeyDown: cursor.onKeyDown }, createElement(WasmCanvas, { sessionFactory: factory, onPointerStart: cursor.interruptHeld } as never), cursor.crosshair); }
  const view = render(createElement(Pane)), surface = view.container.querySelector<HTMLElement>("[data-key-surface]")!, canvas = view.container.querySelector("canvas")!;
  await new Promise(resolve => setTimeout(resolve, 0));canvas.setPointerCapture = () => {};canvas.hasPointerCapture = () => false;
  fireEvent.keyDown(surface, { key: "ArrowRight" });calls.length = 0;fireEvent.keyDown(surface, { key: "Enter" });fireEvent.keyDown(surface, { key: "ArrowRight" });
  for (const type of ["pointerdown", "pointerup"]) canvas.dispatchEvent(Object.assign(new Event(type, { bubbles: true }), { pointerId: handoff.pointerId, pointerType, clientX: handoff.position[0], clientY: handoff.position[1], buttons: type === "pointerdown" ? 1 : 0, button: 0 }));
  await act(async () => { await Promise.resolve(); });expect(calls.map(call => call.action)).toEqual(handoff.actions);
  const ups = calls.filter(call => call.action === "canvasPointerUp");using sqlite = new DatabaseSync(":memory:");const expected = sqlite.prepare("select count(*) as count from json_each(?) where value='canvasPointerUp'").get(JSON.stringify(handoff.actions)) as { count: number };
  expect(ups).toHaveLength(expected.count);expect([ups[0]!.args.x, ups[0]!.args.y]).toEqual(handoff.firstEnd);expect([ups[1]!.args.x, ups[1]!.args.y]).toEqual(handoff.lastEnd);
  expect(view.container.querySelector<HTMLElement>("[data-canvas-keyboard-cursor]")!.dataset.canvasKeyboardCursor).toBe("up");
});

it.each([false, true])("settles a keyboard stroke before pinch: first touch delivered=%s", async delivered => {
  expect(new Ajv().validate(keyPinchSchema, keyPinch)).toBe(true);
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 800, bottom: 600, width: 800, height: 600, toJSON() {} } as DOMRect);
  const meta = JSON.stringify([{ role: "meta", utility: "pencil", keyboardCursor: { mode: "drag", finish: "canvasCommitDraft" } }]), camera = observedCameraRefV1({ x: 0, y: 0, zoom: 1 });
  const calls: Array<{ action: string; args: Record<string, unknown> }> = [];
  const session = new JsonLayersCanvasSession(() => meta, camera.current, () => {}, (action, args = {}) => { calls.push({ action, args }); });
  vi.spyOn(session, "attachCanvas").mockResolvedValue(undefined);vi.spyOn(session, "renderFrame").mockImplementation(() => {});const interrupted = vi.spyOn(session, "pointerInterrupted"), pinch = vi.spyOn(session, "pinch"), factory = () => session;
  function Pane() { const cursor = useCanvasKeyboardCursorV1({ layersJson: meta, camera, pointer: () => session, onFinish: () => {} });return createElement("div", { tabIndex: 0, "data-key-surface": "", onKeyDown: cursor.onKeyDown }, createElement(WasmCanvas, { sessionFactory: factory, onPointerStart: cursor.interruptHeld } as never), cursor.crosshair); }
  const view = render(createElement(Pane)), surface = view.container.querySelector<HTMLElement>("[data-key-surface]")!, canvas = view.container.querySelector("canvas")!;
  await new Promise(resolve => setTimeout(resolve, 0));canvas.setPointerCapture = () => {};canvas.hasPointerCapture = () => false;
  fireEvent.keyDown(surface, { key: "ArrowRight" });fireEvent.keyDown(surface, { key: "Enter" });fireEvent.keyDown(surface, { key: "ArrowRight" });
  const send = (type: string, id: number, x: number, y: number) => canvas.dispatchEvent(Object.assign(new Event(type, { bubbles: true }), { pointerId: id, pointerType: "touch", clientX: x, clientY: y, buttons: type === "pointerup" ? 0 : 1, button: 0 }));
  send("pointerdown", keyPinch.firstId, ...keyPinch.first as [number, number]);
  if (delivered) act(() => send("pointermove", keyPinch.firstId, keyPinch.first[0]! + keyPinch.deliveredTravel, keyPinch.first[1]!));
  expect(session.gestureLane()!.held()).not.toBeNull();
  act(() => send("pointerdown", keyPinch.secondId, ...keyPinch.second as [number, number]));
  expect(session.gestureLane()!.held()).toBeNull(); expect(interrupted).toHaveBeenCalledTimes(1);
  expect(view.container.querySelector<HTMLElement>("[data-canvas-keyboard-cursor]")!.dataset.canvasKeyboardCursor).toBe("up");
  send("pointermove", keyPinch.secondId, keyPinch.second[0]! + keyPinch.shift, keyPinch.second[1]!);
  expect(pinch).toHaveBeenCalledTimes(keyPinch.pinchSteps);
  send("pointerup", keyPinch.firstId, ...keyPinch.first as [number, number]);send("pointerup", keyPinch.secondId, ...keyPinch.second as [number, number]);
  await act(async () => { await Promise.resolve(); });using sqlite = new DatabaseSync(":memory:");const expected = sqlite.prepare("select ? as count").get(keyPinch.ups) as { count: number };
  const ups = calls.filter(call => call.action === "canvasPointerUp" && call.args.cancelled !== true), cancelled = calls.filter(call => call.action === "canvasPointerUp" && call.args.cancelled === true);
  expect(ups).toHaveLength(expected.count);expect(cancelled).toHaveLength(delivered ? keyPinch.cancelAfterDelivered : 0);expect([ups[0]!.args.x, ups[0]!.args.y, ups[0]!.args.cancelled]).toEqual([...keyPinch.keyboardEnd, false]);
});

it.each(["mouse", "pen", "touch"] as const)("keeps keyboard input out of a held %s gesture", async pointerType => {
  expect(new Ajv().validate(physicalOwnerSchema, physicalOwner)).toBe(true);
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 800, bottom: 600, width: 800, height: 600, toJSON() {} } as DOMRect);
  const meta = JSON.stringify([{ role: "meta", utility: "pencil", keyboardCursor: { mode: "drag", finish: "canvasCommitDraft" } }]), camera = observedCameraRefV1({ x: 0, y: 0, zoom: 1 }), contact = { held: false };
  const calls: Array<{ action: string; args: Record<string, unknown> }> = [];
  const session = new JsonLayersCanvasSession(() => meta, camera.current, () => {}, (action, args = {}) => { calls.push({ action, args }); });
  vi.spyOn(session, "attachCanvas").mockResolvedValue(undefined);vi.spyOn(session, "renderFrame").mockImplementation(() => {});const factory = () => session;
  function Pane() { const cursor = useCanvasKeyboardCursorV1({ layersJson: meta, camera, pointer: () => session, onFinish: () => {}, pointerBlocked: () => contact.held } as never);return createElement("div", { tabIndex: 0, "data-key-surface": "", onKeyDown: cursor.onKeyDown }, createElement(WasmCanvas, { sessionFactory: factory, onPointerStart: cursor.interruptHeld, onPhysicalContactChange: (held: boolean) => { contact.held = held; } } as never), cursor.crosshair); }
  const view = render(createElement(Pane)), surface = view.container.querySelector<HTMLElement>("[data-key-surface]")!, canvas = view.container.querySelector("canvas")!;
  await new Promise(resolve => setTimeout(resolve, 0));canvas.setPointerCapture = () => {};canvas.hasPointerCapture = () => false;
  const send = (type: string) => canvas.dispatchEvent(Object.assign(new Event(type, { bubbles: true }), { pointerId: physicalOwner.pointerId, pointerType, clientX: physicalOwner.position[0], clientY: physicalOwner.position[1], buttons: type === "pointerdown" ? 1 : 0, button: 0 }));
  send("pointerdown"); const before = calls.map(call => call.action);
  for (const key of physicalOwner.keys) expect(fireEvent.keyDown(surface, { key })).toBe(false);
  expect(calls.map(call => call.action)).toEqual(before);expect(view.container.querySelector("[data-canvas-keyboard-cursor]")).toBeNull();
  send("pointerup");expect(calls.filter(call => call.action === "canvasPointerDown")).toHaveLength(physicalOwner.physicalDowns);
  for (const key of physicalOwner.keys) fireEvent.keyDown(surface, { key });
  using sqlite = new DatabaseSync(":memory:");const expected = sqlite.prepare("select ? as count").get(physicalOwner.totalDowns) as { count: number };
  expect(calls.filter(call => call.action === "canvasPointerDown")).toHaveLength(expected.count);
});

it("holds physical ownership through pinch and releases it on cancellation or teardown", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 800, bottom: 600, width: 800, height: 600, toJSON() {} } as DOMRect);
  const states: boolean[] = [], session = { attachCanvas: async () => {}, setSize() {}, renderFrame() {}, pointerDown: vi.fn(), pointerUp: vi.fn(), pointerCancel: vi.fn(), pointerInterrupted: vi.fn() };
  const view = render(createElement(WasmCanvas, { sessionFactory: () => session, onPhysicalContactChange: held => states.push(held) })), canvas = view.container.querySelector("canvas")!;
  await new Promise(resolve => setTimeout(resolve, 0));canvas.setPointerCapture = () => {};canvas.hasPointerCapture = () => false;
  const send = (type: string, id: number) => canvas.dispatchEvent(Object.assign(new Event(type, { bubbles: true }), { pointerId: id, pointerType: "touch", clientX: id * 10, clientY: 30, buttons: type === "pointerdown" ? 1 : 0, button: 0 }));
  send("pointerdown", 1);send("pointerdown", 2);send("pointerup", 1);expect(states).toEqual([true]);send("pointerup", 2);expect(states).toEqual([true, false]);
  send("pointerdown", 3);send("pointercancel", 3);expect(states).toEqual([true, false, true, false]);
  send("pointerdown", 4);canvas.dispatchEvent(new Event("contextlost"));expect(states).toEqual([true, false, true, false, true, false]);
  send("pointerdown", 5);view.unmount();expect(states).toEqual([true, false, true, false, true, false, true, false]);
});

it("does not block a keyboard cursor in a different canvas", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} unobserve() {} });
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 800, bottom: 600, width: 800, height: 600, toJSON() {} } as DOMRect);
  const meta = JSON.stringify([{ role: "meta", utility: "pencil", keyboardCursor: { mode: "drag", finish: "canvasCommitDraft" } }]), camera = observedCameraRefV1({ x: 0, y: 0, zoom: 1 }), contacts = [{ held: false }, { held: false }];
  const make = () => ({ attachCanvas: async () => {}, setSize() {}, renderFrame() {}, pointerDown: vi.fn(), pointerMove: vi.fn(), pointerUp: vi.fn(), pointerInterrupted: vi.fn(), moveCamera: vi.fn() });
  const first = make(), second = make(), factoryA = () => first, factoryB = () => second;
  function First() { const cursor = useCanvasKeyboardCursorV1({ layersJson: meta, camera, pointer: () => first, pointerBlocked: () => contacts[0]!.held, onFinish: () => {} });return createElement("div", { tabIndex: 0, "data-key-surface": "", onKeyDown: cursor.onKeyDown }, createElement(WasmCanvas, { sessionFactory: factoryA, onPhysicalContactChange: held => { contacts[0]!.held = held; } }), cursor.crosshair); }
  const view = render(createElement(React.Fragment, null, createElement(First), createElement(WasmCanvas, { sessionFactory: factoryB, onPhysicalContactChange: held => { contacts[1]!.held = held; } })));
  const surface = view.container.querySelector<HTMLElement>("[data-key-surface]")!, [a, b] = Array.from(view.container.querySelectorAll("canvas"));
  await new Promise(resolve => setTimeout(resolve, 0));for (const canvas of [a!, b!]) { canvas.setPointerCapture = () => {};canvas.hasPointerCapture = () => false; }
  b!.dispatchEvent(Object.assign(new Event("pointerdown", { bubbles: true }), { pointerId: 71, pointerType: "mouse", clientX: 20, clientY: 30, buttons: 1, button: 0 }));
  expect(contacts.map(row => row.held)).toEqual([false, true]);fireEvent.keyDown(surface, { key: "ArrowRight" });fireEvent.keyDown(surface, { key: "Enter" });
  expect(first.pointerDown).toHaveBeenCalledTimes(1);expect(second.pointerDown).toHaveBeenCalledTimes(1);
});

it("does not zoom for horizontal line wheels through the mounted session",async()=>{
 expect(new Ajv().validate(horizontalWheelSchema,horizontalWheel)).toBe(true);
 vi.stubGlobal("ResizeObserver",class {observe(){} disconnect(){} unobserve(){}});
 vi.spyOn(Element.prototype,"getBoundingClientRect").mockReturnValue({x:0,y:0,left:0,top:0,right:100,bottom:100,width:100,height:100,toJSON(){}} as DOMRect);
 const changes=vi.fn();const session=new JsonLayersCanvasSession(()=>JSON.stringify([{role:"meta",utility:"pencil"}]),{x:0,y:0,zoom:1},changes);
 vi.spyOn(session,"attachCanvas").mockResolvedValue(undefined);vi.spyOn(session,"renderFrame").mockImplementation(()=>{});
 const view=render(createElement(WasmCanvas,{sessionFactory:()=>session})),canvas=view.container.querySelector("canvas")!;
 await new Promise(resolve=>setTimeout(resolve,0));
 for(const row of horizontalWheel.cases) canvas.dispatchEvent(new WheelEvent("wheel",{bubbles:true,cancelable:true,clientX:50,clientY:50,deltaX:row.dx,deltaY:0,deltaMode:row.mode,ctrlKey:row.ctrl}));
 using sqlite=new DatabaseSync(":memory:");const expected=sqlite.prepare("select 0 as count").get() as {count:number};expect(changes).toHaveBeenCalledTimes(expected.count);
 canvas.dispatchEvent(new WheelEvent("wheel",{bubbles:true,cancelable:true,clientX:50,clientY:50,deltaY:horizontalWheel.vertical.dy,deltaMode:horizontalWheel.vertical.mode}));
 expect(changes).toHaveBeenCalledTimes(1);expect(changes.mock.calls[0]![0].zoom).toBeLessThan(1);
});

it("does not double tap when a touch travels only at release",async()=>{
 expect(new Ajv().validate(touchReleaseSchema,touchRelease)).toBe(true);
 vi.stubGlobal("ResizeObserver",class {observe(){} disconnect(){} unobserve(){}});
 vi.spyOn(Element.prototype,"getBoundingClientRect").mockReturnValue({x:0,y:0,left:0,top:0,right:100,bottom:100,width:100,height:100,toJSON(){}} as DOMRect);
 const calls:string[]=[];const session={attachCanvas:async()=>{},setSize(){},renderFrame(){},pointerDown:vi.fn(()=>calls.push("down")),pointerMove:vi.fn(()=>calls.push("move")),pointerUp:vi.fn(()=>calls.push("up")),doubleClick:vi.fn()};
 const view=render(createElement(WasmCanvas,{sessionFactory:()=>session})),canvas=view.container.querySelector("canvas")!;await new Promise(resolve=>setTimeout(resolve,0));canvas.setPointerCapture=()=>{};canvas.hasPointerCapture=()=>false;
 const send=(type:string,id:number,point:number[])=>canvas.dispatchEvent(Object.assign(new Event(type,{bubbles:true}),{pointerId:id,pointerType:"touch",button:0,buttons:type==="pointerup"?0:1,clientX:point[0],clientY:point[1]}));
 send("pointerdown",1,touchRelease.first);send("pointerup",1,touchRelease.first);send("pointerdown",2,touchRelease.start);send("pointerup",2,touchRelease.end);
 using sqlite=new DatabaseSync(":memory:");const expected=sqlite.prepare("select ? as ups, ? as doubles").get(touchRelease.ups,touchRelease.doubleClicks) as {ups:number;doubles:number};
 expect(session.pointerUp).toHaveBeenCalledTimes(expected.ups);expect(session.doubleClick).toHaveBeenCalledTimes(expected.doubles);expect(calls).toEqual(["down","up","down","move","up"]);
});

it("settles a release-only touch shape through the real session",async()=>{
 vi.stubGlobal("ResizeObserver",class {observe(){} disconnect(){} unobserve(){}});
 vi.spyOn(Element.prototype,"getBoundingClientRect").mockReturnValue({x:0,y:0,left:0,top:0,right:100,bottom:100,width:100,height:100,toJSON(){}} as DOMRect);
 const calls:string[]=[];const session=new JsonLayersCanvasSession(()=>JSON.stringify([{role:"meta",utility:"shapeRect",releaseAfterMove:true}]),{x:0,y:0,zoom:1},()=>{},action=>{calls.push(action);});
 vi.spyOn(session,"attachCanvas").mockResolvedValue(undefined);vi.spyOn(session,"renderFrame").mockImplementation(()=>{});
 const view=render(createElement(WasmCanvas,{sessionFactory:()=>session})),canvas=view.container.querySelector("canvas")!;await new Promise(resolve=>setTimeout(resolve,0));canvas.setPointerCapture=()=>{};canvas.hasPointerCapture=()=>false;
 const send=(type:string,point:number[])=>canvas.dispatchEvent(Object.assign(new Event(type,{bubbles:true}),{pointerId:5,pointerType:"touch",button:0,buttons:type==="pointerup"?0:1,clientX:point[0],clientY:point[1]}));
 send("pointerdown",touchRelease.start);send("pointerup",touchRelease.end);
 await vi.waitFor(()=>expect(calls).toContain("canvasPointerUp"));
});
