import { expect, test } from "bun:test";
import vectors from "./📋️path-vectors.json";
import { GESTURE_LANE_MAX_BATCH_V1 } from "../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { createCanvasPointerGestureLane, createFrameCoalescer, localDragPath, pointerSample } from "./🟦️.ts";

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
