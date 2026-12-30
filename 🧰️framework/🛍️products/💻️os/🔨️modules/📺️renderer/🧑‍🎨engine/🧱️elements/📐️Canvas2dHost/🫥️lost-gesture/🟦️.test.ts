import { expect, test } from "bun:test";
import { createLostGesturesV1, drawsOnDragV1, GESTURE_ANSWER_BOUND_MS_V1, GESTURE_ENTRY_BOUND_MS_V1 } from "./🟦️.ts";

test("each unsuccessful drawing reports once and kept draws stay quiet", () => {
  const timers = new Map<number, { run: () => void; delay: number }>();
  let next = 0;
  const lost = createLostGesturesV1({
    setTimer: (run, delay) => { const id = ++next; timers.set(id, { run, delay }); return id; },
    clearTimer: handle => { timers.delete(handle as number); },
  });
  let notices = 0;
  lost.subscribe(() => notices++);
  const a = lost.watch(); a.kept(); a.lost();
  const b = lost.watch(); b.answered(() => false); b.lost();
  const c = lost.watch(); c.answered(() => true);
  expect([...timers.values()].map(timer => timer.delay)).toEqual([GESTURE_ENTRY_BOUND_MS_V1]);
  const remaining = [...timers.values()]; timers.clear(); remaining.forEach(timer => timer.run());
  expect(notices).toBe(1);
  const d = lost.watch();
  expect([...timers.values()].map(timer => timer.delay)).toEqual([GESTURE_ANSWER_BOUND_MS_V1]);
  const unanswered = [...timers.values()]; timers.clear(); unanswered.forEach(timer => timer.run());
  d.lost();
  expect(notices).toBe(2);
  expect(drawsOnDragV1("shapeRect")).toBe(true);
  expect(drawsOnDragV1("selectDirect")).toBe(false);
  expect(drawsOnDragV1("pen")).toBe(false);
  expect(drawsOnDragV1("shapePolygon")).toBe(false);
});
