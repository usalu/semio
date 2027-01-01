import { expect, test } from "bun:test";
import vectors from "./📋️path-vectors.json";
import queueVector from "./📋️queue-vectors.json";
import releaseOutcomes from "./📋️release-outcomes.json";
import { DatabaseSync } from "node:sqlite";
import { RELEASE_MARK_V1 } from "../../🏛️ShellHost/🧰️tool-choice/🟦️.ts";
import { GESTURE_WATCH_V1 } from "../🫥️lost-gesture/🟦️.ts";
import { GESTURE_LANE_MAX_BATCH_V1 } from "../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { createCanvasPointerGestureLane, createFrameCoalescer, keepsGesturePathV1, localDragPath, pointerSample } from "./🟦️.ts";

test("one frame observes the latest state, flushes and cancels", () => {
  const pending = new Map<number, () => void>();
  let serial = 0;
  let sample = 0;
  const rendered: number[] = [];
  const frame = createFrameCoalescer(() => rendered.push(sample), callback => { const id = ++serial; pending.set(id, callback); return id; }, id => { pending.delete(id); });
  sample = 1; frame.request(); sample = 2; frame.request();
  expect(pending.size).toBe(1);
  const first = pending.get(1)!; pending.delete(1); first();
  expect(rendered).toEqual([2]);
  sample = 3; frame.request(); frame.flush();
  expect(rendered).toEqual([2, 3]);
  expect(pending.size).toBe(0);
  sample = 4; frame.request(); frame.cancel();
  expect(pending.size).toBe(0);
  expect(rendered).toEqual([2, 3]);
  frame.flush();
  expect(rendered).toEqual([2, 3, 4]);
});

test("a callback can request the following frame", () => {
  const pending: (() => void)[] = [];
  let count = 0;
  const frame = createFrameCoalescer(() => { if (++count === 1) frame.request(); }, callback => pending.push(callback), () => {});
  frame.request();
  pending.shift()!();
  expect(pending).toHaveLength(1);
  pending.shift()!();
  expect(count).toBe(2);
});

test("committed lasso retains every ordered sample and rectangle retains its corners", () => {
  for (const vector of vectors) expect(localDragPath(vector.shape as "rectangle" | "lasso", vector.points as [number, number][])).toEqual(vector.expected);
  const points = Array.from({ length: 5001 }, (_, index) => [index, index % 17] as const);
  expect(localDragPath("lasso", points)).toEqual(points);
  expect(localDragPath("rectangle", points)).toEqual([points[0], points.at(-1)]);
  expect(localDragPath("lasso", [])).toEqual([]);
});

test("a stalled guest receives the newest captured samples in order", async () => {
  const actions: { name: string; args: Record<string, unknown> }[] = [];
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  const lane = createCanvasPointerGestureLane((name, args) => { actions.push({ name, args: args ?? {} }); return actions.length === 1 ? held : undefined; }, () => ({ width: 100, height: 100 }));
  const sample = (x: number) => pointerSample(x, 0, undefined, { x, y: 0 });
  lane.begin(1, sample(0), { shift: false, ctrl: false, meta: false, alt: false, width: 100, height: 100 });
  for (let x = 1; x <= 600; x++) lane.offer(sample(x));
  lane.end(sample(601), { shift: false, ctrl: false, meta: false, alt: false, width: 100, height: 100 });
  release();
  await held;
  for (let i = 0; i < 10 && lane.inFlight(); i++) await Promise.resolve();
  const captured = actions.filter(action => action.name === "canvasPointerMove").flatMap(action => action.args.samples as number[][]).map(point => point[0]);
  expect(captured).toEqual(Array.from({ length: GESTURE_LANE_MAX_BATCH_V1 }, (_, i) => 601 - GESTURE_LANE_MAX_BATCH_V1 + i));
  expect(actions.at(-1)?.name).toBe("canvasPointerUp");
});

test("a path gesture preserves all samples across full batches", async () => {
  const actions: { name: string; args: Record<string, unknown> }[] = [];
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  const lane = createCanvasPointerGestureLane((name, args) => { actions.push({ name, args: args ?? {} }); return actions.length === 1 ? held : undefined; }, () => ({ width: 100, height: 100 }), () => true);
  const sample = (x: number) => pointerSample(x, 0, undefined, { x, y: 0 });
  const extra = { shift: false, ctrl: false, meta: false, alt: false, width: 100, height: 100 };
  lane.begin(1, sample(0), extra);
  for (let x = 1; x <= 600; x++) lane.offer(sample(x));
  lane.end(sample(601), extra);
  release();
  await held;
  for (let i = 0; i < 10 && lane.inFlight(); i++) await Promise.resolve();
  const captured = actions.filter(action => action.name === "canvasPointerMove").flatMap(action => action.args.samples as number[][]).map(point => point[0]);
  expect(captured).toEqual(Array.from({ length: 600 }, (_, i) => i + 1));
  expect(actions.at(-1)?.name).toBe("canvasPointerUp");
});

test("the strokes and the lasso keep their whole path, a press of any other utility only its newest sample", () => {
  expect(["pencil", "brush", "eraser", "selectLasso"].filter((utility) => !keepsGesturePathV1(utility))).toEqual([]);
  expect(["selectDirect", "editNodes", "pen", "shapeRect", "", null, undefined].filter((utility) => keepsGesturePathV1(utility))).toEqual([]);
});

test("release metadata stays in the host action and off the guest wire", () => {
  let args: Record<string | symbol, unknown> = {};
  const watch = { kept() {}, lost() {}, answered() {} };
  const lane = createCanvasPointerGestureLane((name, value) => { if (name === "canvasPointerUp") args = { ...value }; }, () => ({ width: 10, height: 10 }));
  const sample = pointerSample(1, 2, undefined, { x: 1, y: 2 });
  const extra = { shift: false, ctrl: false, meta: false, alt: false, width: 10, height: 10 };
  lane.begin(1, sample, extra);
  lane.end(sample, { ...extra, release: 7, watch });
  expect(args[RELEASE_MARK_V1]).toBe(7);
  expect(args[GESTURE_WATCH_V1]).toBe(watch);
  expect(JSON.stringify(args)).not.toContain("gesture-watch");
});

test("an undelivered drawing release reports its own outcome without waiting for silence", async () => {
  using sqlite = new DatabaseSync(":memory:");
  const oracle = sqlite.prepare("select case when json_extract(?1,'$.kind')='superseded' or (json_extract(?1,'$.kind')='refused' and json_extract(?1,'$.reason') <> 'completion-unconfirmed') then 1 else 0 end as notices");
  const extra = { shift: false, ctrl: false, meta: false, alt: false, width: 10, height: 10 };
  const sample = pointerSample(1, 2, undefined, { x: 1, y: 2 });
  for (const {outcome, notices} of releaseOutcomes) {
    const expected = oracle.get(JSON.stringify(outcome)) as {notices:number};
    const release = Promise.withResolvers<unknown>();
    const retired: string[] = [];
    const watch = { kept() {}, answered() {}, lost() { retired.push("lost"); } };
    const lane = createCanvasPointerGestureLane(name => name === "canvasPointerUp" ? release.promise : undefined, () => extra);
    lane.begin(1, sample, extra);
    lane.end(sample, { ...extra, watch });
    expect(retired).toHaveLength(0);
    if (outcome === "rejected-promise") release.reject(new Error("release transport closed"));
    else release.resolve(outcome);
    for (let turn = 0; turn < 10 && lane.pending(); turn++) await Promise.resolve();
    expect(lane.pending()).toBe(false);
    expect(expected.notices).toBe(notices);
    expect(retired).toHaveLength(notices);
  }
});

test("a long stalled path drains ordered batches before one release", async () => {
  const events: { name: string; args: Record<string, unknown> }[] = [];
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  const lane = createCanvasPointerGestureLane((name, args) => {
    events.push({ name, args: args ?? {} });
    return events.length === 1 ? held : undefined;
  }, () => ({ width: queueVector.width, height: queueVector.height }), () => true);
  const sample = (x: number) => pointerSample(x, 0, undefined, { x, y: 0 });
  const extra = { shift: false, ctrl: false, meta: false, alt: false, width: queueVector.width, height: queueVector.height };
  lane.begin(1, sample(0), extra);
  for (let x = 1; x <= queueVector.samples; x++) lane.offer(sample(x));
  lane.end(sample(queueVector.samples + 1), extra);
  release();
  await held;
  for (let i = 0; i < 10 && lane.pending(); i++) await Promise.resolve();
  const moves = events.filter(event => event.name === "canvasPointerMove");
  expect(moves.flatMap(event => event.args.samples as number[][]).map(point => point[0])).toEqual(Array.from({ length: queueVector.samples }, (_, i) => i + 1));
  expect(moves.every(event => (event.args.samples as number[][]).length <= GESTURE_LANE_MAX_BATCH_V1)).toBe(true);
  expect(events.filter(event => event.name === "canvasPointerUp")).toHaveLength(1);
  expect(events.at(-1)?.name).toBe("canvasPointerUp");
  expect(lane.pending()).toBe(false);
  expect(lane.owed()).toBe(0);
});

test("one delivered pointer batch is one move even if the guest is idle", () => {
  const events: { name: string; args: Record<string, unknown> }[] = [];
  const lane = createCanvasPointerGestureLane((name, args) => { events.push({ name, args: args ?? {} }); }, () => ({ width: 100, height: 100 }), () => true);
  const sample = (x: number, y: number, pressure: number) => pointerSample(x, y, { shift: false, ctrl: false, alt: false, meta: false, pressure }, { x: x - 50, y: y - 50 });
  const extra = { shift: false, ctrl: false, meta: false, alt: false, width: 100, height: 100 };
  lane.begin(1, sample(35, 37, 0.1), extra);
  lane.offerBatch([sample(40, 38, 0.2), sample(45, 37, 0.7), sample(47, 42, 0.55)]);
  lane.end(sample(48, 41, 0.55), extra);
  expect(events.map(event => event.name)).toEqual(["canvasPointerDown", "canvasPointerMove", "canvasPointerUp"]);
  expect(events[1]!.args).toMatchObject({
    x: 47, y: 42, worldX: -3, worldY: -8,
    samples: [[40, 38], [45, 37], [47, 42]], worldSamples: [[-10, -12], [-5, -13], [-3, -8]], pressures: [0.2, 0.7, 0.55],
  });
});
