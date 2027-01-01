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

test("a held move clears hover without reading a replaced picture", async () => {
  const held = rows.find(row => "held" in row)!.held!;
  const callbacks: FrameRequestCallback[] = [];
  const previous = globalThis.requestAnimationFrame;
  const previousCancel = globalThis.cancelAnimationFrame;
  globalThis.requestAnimationFrame = callback => { callbacks.push(callback); return callbacks.length; };
  globalThis.cancelAnimationFrame = () => {};
  try {
    let picture = JSON.stringify([{ role: "meta", utility: "select", hover: false }, held.initial]);
    let reads = 0;
    const sent: string[] = [];
    const session = new JsonLayersCanvasSession(() => { reads++; return picture; }, { x: 0, y: 0, zoom: 1 }, () => {}, action => { sent.push(action); return Promise.resolve(); });
    session.setSize(640, 480, 1);
    session.pointerMove(320, 240, none);
    expect(session.localHoverId()).toBe(held.initial.id);
    callbacks.shift()!(0);
    session.pointerDown(320, 240, 0, false, none);
    picture = JSON.stringify([{ role: "meta", utility: "select", hover: false }, held.replacement, ...Array.from({ length: held.fillerCount }, (_, id) => ({ id: "filler-" + id, kind: "line", x0: 10000, y0: id, x1: 10001, y1: id }))]);
    reads = 0;
    session.pointerMove(321, 240, none);
    expect(reads).toBe(0);
    expect(session.localHoverId()).toBeNull();
    expect(callbacks).toHaveLength(1);
    session.pointerMove(322, 240, none);
    expect(reads).toBe(0);
    expect(callbacks).toHaveLength(1);
    session.pointerUp(322, 240, none);
    for (let turn = 0; turn < 8; turn++) await Promise.resolve();
    expect(sent).toEqual(["canvasPointerDown", "canvasPointerMove", "canvasPointerUp"]);
    session.pointerMove(320, 240, none);
    expect(session.localHoverId()).toBe(held.replacement.id);
  } finally {
    globalThis.requestAnimationFrame = previous;
    globalThis.cancelAnimationFrame = previousCancel;
  }
});

test("a coalesced path counts travel even if its last position returns to the press", () => {
  const events: { action: string; args: Record<string, unknown> | undefined }[] = [];
  const session = new JsonLayersCanvasSession(
    () => JSON.stringify([{ role: "meta", utility: "eraser", releaseAfterMove: true }]),
    { x: 0, y: 0, zoom: 1 }, () => {}, (action, args) => { events.push({ action, args }); },
  );
  session.setSize(100, 100, 1);
  const samples = [
    { x: 42, y: 45, modifiers: { ...none, pressure: 0.3 } },
    { x: 55, y: 63, modifiers: { ...none, pressure: 0.8 } },
    { x: 42, y: 45, modifiers: { ...none, pressure: 0.5 } },
  ];
  expect(session.pointerMoveBatch(samples)).toBe(false);
  session.pointerDown(42, 45, 0, false, none);
  expect(session.pointerMoveBatch(samples)).toBe(true);
  session.pointerUp(42, 45, none);
  expect(events.map(event => event.action)).toEqual(["canvasPointerDown", "canvasPointerMove", "canvasPointerUp"]);
  expect(events[1]!.args).toMatchObject({
    samples: [[42, 45], [55, 63], [42, 45]], worldSamples: [[-8, -5], [5, 13], [-8, -5]], pressures: [0.3, 0.8, 0.5],
  });
});


test("leave follows queued hover and precedes re-entry without ending a gesture", async () => {
  const cases = (await import("../🧫️fixtures/hover-leave.json")).default;
  const db = new Database(":memory:");
  for (const row of cases) {
    const sent: string[] = [];
    let release!: () => void;
    const gate = new Promise<void>(resolve => { release = resolve; });
    const session = new JsonLayersCanvasSession(() => JSON.stringify([{ role: "meta", utility: "select", hover: row.hover }]), { x: 0, y: 0, zoom: 1 }, () => {}, action => { sent.push(action); return sent.length === 1 ? gate : Promise.resolve(); });
    session.setSize(640, 480, 1);
    session.pointerMove(10, 10, none);
    session.pointerHoverLeave();
    session.pointerMove(20, 20, none);
    release();
    for (let turn = 0; turn < 20; turn++) await Promise.resolve();
    const expected = db.query("SELECT CASE WHEN ? THEN json_array(?, ?, ?) ELSE json_array() END AS value").get(row.hover ? 1 : 0, "canvasPointerMove", "canvasPointerLeave", "canvasPointerMove") as { value: string };
    expect(JSON.parse(expected.value)).toEqual(row.expected);
    expect(sent).toEqual(row.expected);
  }
  db.close();
});

test("hover leave does not release an active gesture", async () => {
  const sent: string[] = [];
  const session = new JsonLayersCanvasSession(() => JSON.stringify([{ role: "meta", utility: "select", hover: true }]), { x: 0, y: 0, zoom: 1 }, () => {}, action => { sent.push(action); });
  session.setSize(640, 480, 1);
  session.pointerDown(20, 20, 0, false, none);
  session.pointerHoverLeave();
  session.pointerUp(30, 30, none);
  expect(sent).not.toContain("canvasPointerLeave");
  expect(sent).toContain("canvasPointerUp");
});


test("stationary local hover follows moving layer frames and stays cleared after leave", async () => {
  const cases = (await import("../🧫️fixtures/hover-moving.json")).default;
  const db = new Database(":memory:");
  const previous = globalThis.requestAnimationFrame;
  globalThis.requestAnimationFrame = () => 0;
  try {
    for (const row of cases) {
      let frame = row.frames[0]!;
      const session = new JsonLayersCanvasSession(() => JSON.stringify([{ role: "meta", utility: "select", hover: false }, { id: "wall", kind: "line", ...frame, y0: 0, y1: 0 }]), { x: 0, y: 0, zoom: 1 }, () => {});
      session.setSize(640, 480, 1);
      session.pointerMove(row.pointer[0]!, row.pointer[1]!, none);
      for (frame of row.frames) {
        session.syncLayersJson();
        const oracle = db.query("SELECT CASE WHEN ? BETWEEN ? AND ? THEN ? ELSE NULL END AS hit").get(0, frame.x0, frame.x1, "wall") as { hit: string | null };
        expect(oracle.hit).toBe(frame.expected);
        expect(session.localHoverId()).toBe(frame.expected);
      }
      session.pointerHoverLeave();
      session.syncLayersJson();
      expect(session.localHoverId()).toBeNull();
    }
  } finally {
    globalThis.requestAnimationFrame = previous;
    db.close();
  }
});


test("layer sync never invents hover without an idle pointer or during a press", () => {
  const previous = globalThis.requestAnimationFrame;
  globalThis.requestAnimationFrame = () => 0;
  try {
    const picture = JSON.stringify([{ role: "meta", utility: "select", hover: false }, { id: "wall", kind: "line", x0: -50, y0: 0, x1: 50, y1: 0 }]);
    const session = new JsonLayersCanvasSession(() => picture, { x: 0, y: 0, zoom: 1 }, () => {});
    session.setSize(640, 480, 1);
    session.syncLayersJson();
    expect(session.localHoverId()).toBeNull();
    session.pointerMove(320, 240, none);
    expect(session.localHoverId()).toBe("wall");
    session.pointerDown(320, 240, 0, false, none);
    session.pointerMove(330, 240, none);
    session.syncLayersJson();
    expect(session.localHoverId()).toBeNull();
    session.pointerCancel();
    session.syncLayersJson();
    expect(session.localHoverId()).toBeNull();
  } finally {
    globalThis.requestAnimationFrame = previous;
  }
});
