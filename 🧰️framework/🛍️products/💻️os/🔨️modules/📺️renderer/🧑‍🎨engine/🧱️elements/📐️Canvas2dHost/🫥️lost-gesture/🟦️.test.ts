import { expect, test } from "bun:test";
import { createLostGesturesV1, drawsOnDragV1, GESTURE_ANSWER_BOUND_MS_V1 } from "./🟦️.ts";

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
  const b = lost.watch(); b.lost();
  const c = lost.watch(); c.kept();
  expect(timers.size).toBe(0);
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

test("repeated and expired release replies leave other gesture deadlines alone", () => {
  const timers = new Map<number, () => void>();
  let next = 0;
  let notices = 0;
  const lost = createLostGesturesV1({
    setTimer: run => { timers.set(++next, run); return next; },
    clearTimer: handle => { timers.delete(handle as number); },
  });
  lost.subscribe(() => notices++);
  const first = lost.watch();
  const nextStroke = lost.watch();
  first.lost();
  expect([...timers.keys()]).toEqual([3]);
  first.kept();
  first.lost();
  expect([...timers.keys()]).toEqual([3]);
  const expire = timers.get(3)!;
  timers.delete(3);
  expire();
  const later = lost.watch();
  const deadline = next;
  nextStroke.kept();
  expect([...timers.keys()]).toEqual([deadline]);
  expect(notices).toBe(2);
  later.kept();
  expect(timers.size).toBe(0);
});
