/** ✋️ Law: a gesture the system takes away never vanishes without a word: a stroke is kept and said, a shape and a move are dropped and said; what the person cancels, and the pen's draft, stay silent. */
import { expect, test } from "bun:test";
import { JsonLayersCanvasSession } from "../../../🗂️layers-session/🟦️.ts";
import { lostGesturesV1 } from "../../🟦️.ts";

async function drag(utility: string, end: "pointerInterrupted" | "pointerCancel" | "cancelGesture", extra: object = {}) {
  const calls: string[] = [], said: string[] = [];
  const session = new JsonLayersCanvasSession(() => JSON.stringify([{ id: "meta:utility", role: "meta", utility, ...extra }]), { x: 0, y: 0, zoom: 1 }, () => {}, async (action, args) => void calls.push(args.cancelled === true ? "cancel" : action));
  const silence = lostGesturesV1.subscribe((notice) => said.push(notice));
  session.pointerDown(10, 10, 0, false);
  session.pointerMove(60, 60);
  session[end]();
  session.pointerUp(60, 60);
  for (let turn = 0; turn < 8; turn += 1) await new Promise((resolve) => setTimeout(resolve, 0));
  silence();
  return { sent: calls.filter((action) => action !== "canvasPointerMove"), said };
}

test("a stroke is released once where it stopped and said to have ended early", async () => {
  for (const utility of ["pencil", "brush", "eraser"]) expect(await drag(utility, "pointerInterrupted")).toEqual({ sent: ["canvasPointerDown", "canvasPointerUp"], said: ["stroke-interrupted"] });
});

test("a shape and a move are dropped and said", async () => {
  expect((await drag("shapeRect", "pointerInterrupted")).said).toEqual(["shape-interrupted"]);
  expect((await drag("selectDirect", "pointerInterrupted")).said).toEqual(["move-interrupted"]);
  for (const utility of ["shapeRect", "selectDirect"]) expect((await drag(utility, "pointerInterrupted")).sent).toEqual(["canvasPointerDown", "cancel"]);
});

test("the pen's draft, a second finger and Escape stay silent", async () => {
  expect((await drag("pen", "pointerInterrupted")).said).toEqual([]);
  for (const end of ["pointerCancel", "cancelGesture"] as const) for (const utility of ["pencil", "shapeRect", "selectDirect"]) {
    const outcome = await drag(utility, end);
    expect(outcome).toEqual({ sent: ["canvasPointerDown", "cancel"], said: [] });
  }
});


test("detaching an interrupted stroke retains its queued samples and releases the hold", async () => {
  const calls: Array<{ action: string; args: Record<string, unknown> }> = [];
  const first = Promise.withResolvers<void>();
  const session = new JsonLayersCanvasSession(() => JSON.stringify([{ id: "meta:utility", role: "meta", utility: "pencil" }]), { x: 0, y: 0, zoom: 1 }, () => {}, (action, args = {}) => {
    calls.push({ action, args });
    if (action === "canvasPointerDown") return first.promise;
  });
  session.pointerDown(10, 10, 0, false);
  session.pointerMove(30, 30);
  session.pointerMove(60, 60);
  const lane = session.gestureLane()!;
  const held = lane.held()!;
  session.pointerInterrupted();
  session.detachGpu();
  await held;
  expect(lane.held()).toBeNull();
  expect(calls.map((call) => call.action)).toEqual(["canvasPointerDown"]);
  first.resolve();
  for (let turn = 0; turn < 8; turn += 1) await new Promise((resolve) => setTimeout(resolve, 0));
  expect(calls.map((call) => call.action)).toEqual(["canvasPointerDown", "canvasPointerMove", "canvasPointerUp"]);
  expect(calls[1].args.samples).toEqual([[30, 30], [60, 60]]);
  expect([calls[2].args.x, calls[2].args.y, calls[2].args.cancelled]).toEqual([60, 60, false]);
  expect(lane.pending()).toBe(false);
});


test("an interrupted stroke retains its sampled world position after a resize", async () => {
  const calls: Array<{ action: string; args: Record<string, unknown> }> = [];
  const session = new JsonLayersCanvasSession(() => JSON.stringify([{ id: "meta:utility", role: "meta", utility: "pencil" }]), { x: 0, y: 0, zoom: 1 }, () => {}, (action, args = {}) => { calls.push({ action, args }); });
  session.setSize(100, 100, 1);
  session.pointerDown(20, 20, 0, false);
  session.pointerMove(60, 60);
  session.setSize(200, 200, 2);
  session.pointerInterrupted();
  const move = calls.find((call) => call.action === "canvasPointerMove")!;
  const end = calls.find((call) => call.action === "canvasPointerUp")!;
  expect([end.args.worldX, end.args.worldY]).toEqual([move.args.worldX, move.args.worldY]);
  expect([end.args.width, end.args.height]).toEqual([100, 100]);
});


test("a real release uses its current viewport after a resize", () => {
  const calls: Array<{ action: string; args: Record<string, unknown> }> = [];
  const session = new JsonLayersCanvasSession(() => JSON.stringify([{ id: "meta:utility", role: "meta", utility: "pencil" }]), { x: 0, y: 0, zoom: 1 }, () => {}, (action, args = {}) => { calls.push({ action, args }); });
  session.setSize(100, 100, 1);
  session.pointerDown(20, 20, 0, false);
  session.pointerMove(60, 60);
  session.setSize(200, 200, 2);
  session.pointerUp(70, 70);
  const end = calls.find((call) => call.action === "canvasPointerUp")!;
  expect([end.args.worldX, end.args.worldY]).toEqual([-30, -30]);
});


test("queued stroke samples retain their viewport across resize", async () => {
  const calls: Array<{ action: string; args: Record<string, unknown> }> = [];
  const first = Promise.withResolvers<void>();
  const session = new JsonLayersCanvasSession(() => JSON.stringify([{ id: "meta:utility", role: "meta", utility: "pencil" }]), { x: 0, y: 0, zoom: 1 }, () => {}, (action, args = {}) => {
    calls.push({ action, args });
    if (action === "canvasPointerDown") return first.promise;
  });
  session.setSize(100, 100, 1);
  session.pointerDown(20, 20, 0, false);
  session.pointerMove(60, 60, { shift: false, ctrl: false, meta: false, alt: false, pointerType: "pen", pressure: 0.25 });
  session.setSize(200, 200, 2);
  session.pointerMove(70, 70, { shift: false, ctrl: false, meta: false, alt: false, pointerType: "pen", pressure: 0.75 });
  session.pointerUp(80, 80);
  first.resolve();
  for (let turn = 0; turn < 8; turn += 1) await new Promise((resolve) => setTimeout(resolve, 0));
  const moves = calls.filter((call) => call.action === "canvasPointerMove");
  expect(moves.map(({ args }) => [args.width, args.height, args.samples])).toEqual([[100, 100, [[60, 60]]], [200, 200, [[70, 70]]]]);
  expect(moves.map(({ args }) => args.pressures)).toEqual([[0.25], [0.75]]);
  expect(calls.map(({ action }) => action)).toEqual(["canvasPointerDown", "canvasPointerMove", "canvasPointerMove", "canvasPointerUp"]);
});
