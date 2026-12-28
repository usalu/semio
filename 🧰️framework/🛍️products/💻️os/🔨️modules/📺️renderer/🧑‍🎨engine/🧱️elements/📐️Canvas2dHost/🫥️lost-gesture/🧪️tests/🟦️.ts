/** 🫥️ Law: a watched release is silent only when the history holds it. */
import { expect, test } from "bun:test";
import { GESTURE_ANSWER_BOUND_MS_V1, createLostGesturesV1, drawsOnDragV1 } from "../🟦️.ts";

const setup = () => {
  const timers = new Map<number, () => void>();
  let next = 0, said = 0;
  const gestures = createLostGesturesV1({ setTimer: (run) => (timers.set(++next, run), next), clearTimer: (handle) => void timers.delete(handle as number) });
  gestures.subscribe(() => { said += 1; });
  return { gestures, elapse: () => { for (const [id, run] of [...timers]) { timers.delete(id); run(); } }, said: () => said };
};

test("kept is silent; refused, unanswered and answered without an entry are said once", () => {
  const cases: readonly (readonly [(watch: ReturnType<ReturnType<typeof setup>["gestures"]["watch"]>) => void, number])[] = [
    [(watch) => watch.kept(), 0],
    [(watch) => watch.lost(), 1],
    [() => {}, 1],
    [(watch) => watch.answered(() => true), 0],
    [(watch) => watch.answered(() => false), 1],
    [(watch) => { watch.lost(); watch.lost(); watch.answered(() => false); }, 1],
  ];
  for (const [act, expected] of cases) {
    const run = setup();
    act(run.gestures.watch());
    run.elapse();
    expect(run.said()).toBe(expected);
  }
  expect([GESTURE_ANSWER_BOUND_MS_V1 > 0, ["pencil", "brush", "shapeRect", "selectDirect", "eraser", "pen", "text"].filter(drawsOnDragV1)]).toEqual([true, ["pencil", "brush", "shapeRect"]]);
});

test("a release queued behind a slow one is given the whole bound anew once the earlier one is answered", () => {
  const timers = new Map<number, () => void>();
  let next = 0;
  const gestures = createLostGesturesV1({ setTimer: (run) => (timers.set(++next, run), next), clearTimer: (handle) => void timers.delete(handle as number) });
  const first = gestures.watch();
  gestures.watch();
  const before = [...timers.keys()];
  first.kept();
  expect([before.length, timers.size, before.includes([...timers.keys()][0]!)]).toEqual([2, 1, false]);
});
