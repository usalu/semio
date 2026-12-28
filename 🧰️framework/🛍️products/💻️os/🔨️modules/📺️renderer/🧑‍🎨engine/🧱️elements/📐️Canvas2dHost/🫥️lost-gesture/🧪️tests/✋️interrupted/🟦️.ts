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
