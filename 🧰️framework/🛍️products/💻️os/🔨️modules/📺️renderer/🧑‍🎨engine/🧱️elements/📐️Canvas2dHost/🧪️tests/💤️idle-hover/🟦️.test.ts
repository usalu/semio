/** 💤️ Idle pointer moves reach the app only when it can use them; a press always carries its moves and keeps their order. */
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import rows from "../🧫️fixtures/💤️idle-hover.json";

const none = { shift: false, ctrl: false, meta: false, alt: false };
const vote = new Database(":memory:").query("SELECT coalesce(json_extract(?1,'$.hover'),1) OR coalesce(json_extract(?1,'$.gesture'),0) OR json_extract(?1,'$.utility') NOT LIKE 'select%' AS idle");

for (const row of rows) test(row.name, async () => {
  const sent: string[] = [];
  const session = new JsonLayersCanvasSession(() => JSON.stringify([{ role: "meta", ...row.meta }]), { x: 0, y: 0, zoom: 1 }, () => {}, (action) => { sent.push(action); return Promise.resolve(); });
  session.setSize(640, 480, 1);
  session.pointerMove(10, 10, none);
  expect(Boolean((vote.get(JSON.stringify(row.meta)) as { idle: number }).idle)).toBe(row.idle);
  expect(sent).toEqual(row.idle ? ["canvasPointerMove"] : []);
  sent.length = 0;
  await Promise.resolve();
  session.pointerDown(20, 20, 0, false, none);
  session.pointerMove(30, 30, none);
  session.pointerUp(30, 30, none);
  for (let turn = 0; turn < 8; turn += 1) await Promise.resolve();
  expect(sent).toEqual(["canvasPointerDown", "canvasPointerMove", "canvasPointerUp"]);
});

test("an app that leaves hover to the host gets the highlight without a call", () => {
  globalThis.requestAnimationFrame = () => 0;
  const sent: string[] = [];
  const layers = [{ role: "meta", utility: "select", hover: false }, { id: "wall", kind: "line", x0: -50, y0: 0, x1: 50, y1: 0 }];
  const session = new JsonLayersCanvasSession(() => JSON.stringify(layers), { x: 0, y: 0, zoom: 1 }, () => {}, (action) => { sent.push(action); return Promise.resolve(); });
  session.setSize(640, 480, 1);
  session.pointerMove(320, 243, none);
  session.pointerMove(320, 243, none);
  expect(session.localHoverId()).toBe("wall");
  session.pointerMove(320, 300, none);
  expect(session.localHoverId()).toBeNull();
  session.pointerMove(320, 240, none);
  session.pointerCancel();
  expect(session.localHoverId()).toBeNull();
  expect(sent).toEqual([]);
});
