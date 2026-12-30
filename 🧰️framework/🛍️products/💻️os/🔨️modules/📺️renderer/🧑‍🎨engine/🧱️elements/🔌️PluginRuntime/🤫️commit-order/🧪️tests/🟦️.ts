/** 🤫️ Law: nothing is admitted between a commit and the end of its follow-up, nothing waits without a commit, and a
 * program that keeps polling does not hold the next input for ever; each instance is ordered for itself. */
import { expect, test } from "bun:test";
import { COMMIT_CALM_TURNS_V1, COMMIT_FOLLOW_UP_POLLS_V1, createCalmAfterLoadV1, createCommitOrderV1, followUpUnitsV1 } from "../🟦️.ts";
import calmCases from "./🔣️.json" with { type: "json" };

test("shorter crossings of a waiting program release the next input no sooner than whole slices did", () => {
  const until = (crossingMs: number) => { let polls = 0, units = 0; while (units < COMMIT_FOLLOW_UP_POLLS_V1) { polls += 1; units += followUpUnitsV1(false, crossingMs, 100); } return polls * crossingMs; };
  for (const crossingMs of [5, 14, 100, 105]) expect(until(crossingMs)).toBeGreaterThanOrEqual(until(100));
  expect(followUpUnitsV1(true, 1, 100)).toBe(1);
});

const program = () => {
  const state = { busy: false, polls: 0, turns: 0, wake: [] as (() => void)[] };
  const order = createCommitOrderV1({
    busy: () => state.busy,
    polls: () => state.polls,
    changed: () => new Promise<void>((resolve) => state.wake.push(resolve)),
    turn: async () => { state.turns++; },
  });
  const poll = async (busy: boolean) => {
    state.polls++;
    state.busy = busy;
    for (const wake of state.wake.splice(0)) wake();
    for (let tick = 0; tick < 32; tick++) await Promise.resolve();
  };
  return { state, order, poll };
};

const watched = (wait: Promise<void>) => {
  const seen = { done: false };
  void wait.then(() => { seen.done = true; });
  return seen;
};

test("the next operation waits until the follow-up of the commit is over", async () => {
  const { state, order, poll } = program();
  state.busy = true;
  order.committed(1);
  const next = watched(order.settled(1));
  await poll(true);
  await poll(true);
  expect(next.done).toBe(false);
  await poll(false);
  expect(next.done).toBe(true);
  expect(state.turns).toBe(COMMIT_CALM_TURNS_V1);
});

test("without a commit, and for another instance, nothing waits", async () => {
  const { state, order, poll } = program();
  state.busy = true;
  const free = watched(order.settled(1));
  order.committed(2);
  const other = watched(order.settled(1));
  await poll(true);
  expect([free.done, other.done, state.turns]).toEqual([true, true, 0]);
});

test("a program that keeps polling releases the next input after the follow-up bound", async () => {
  const { state, order, poll } = program();
  state.busy = true;
  order.committed(1);
  const next = watched(order.settled(1));
  for (let step = 0; step < COMMIT_FOLLOW_UP_POLLS_V1; step++) await poll(true);
  expect(next.done).toBe(true);
});

test("ten commits in a row keep their order", async () => {
  const { order } = program();
  const admitted: number[] = [];
  for (let gesture = 0; gesture < 10; gesture++) {
    await order.settled(1);
    admitted.push(gesture);
    order.committed(1);
  }
  expect(admitted).toEqual([0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
});

test("a committing input holds the order from before its admission until its follow-up is over", async () => {
  const { state, order, poll } = program();
  const release = await order.hold(1, true);
  const given: string[] = [];
  void order.turn(1).then(() => given.push("move"));
  const second = order.hold(1, true).then((open) => { given.push("press"); return open; });
  void order.turn(1).then(() => given.push("later move"));
  await poll(false);
  expect(given).toEqual([]);
  state.busy = true;
  release();
  await poll(true);
  expect(given).toEqual([]);
  await poll(false);
  expect(given).toEqual(["move", "press"]);
  (await second)();
  await poll(false);
  expect(given).toEqual(["move", "press", "later move"]);
});

test("a follow-up sent by the program is not queued behind the input that waits for it", async () => {
  const { order, poll } = program();
  const outer = await order.hold(1, true);
  const inner = await order.hold(1, false);
  const next = watched(order.turn(1));
  outer();
  await poll(false);
  expect(next.done).toBe(false);
  inner();
  await poll(false);
  expect(next.done).toBe(true);
});

test("inputs of different instances do not wait for each other", async () => {
  const { order, poll } = program();
  await order.hold(1, true);
  const other = watched(order.turn(2));
  await poll(false);
  expect(other.done).toBe(true);
});

const pause = (milliseconds: number) => new Promise<void>((resolve) => setTimeout(resolve, milliseconds));

for (const scenario of calmCases.cases) test(`calm after load: ${scenario.name}`, async () => {
  let held = scenario.holder > 0, draining = false, polls = 0, asked = 0;
  const released = held ? pause(scenario.holder).then(() => { held = false; }) : Promise.resolve();
  const calmAfterLoad = createCalmAfterLoadV1({
    busy: () => (asked++, held || draining),
    changed: () => (held ? released : pause(1)),
    drain: async () => {
      draining = true;
      await pause(1);
      draining = false;
      polls++;
      return { moreWork: false };
    },
    now: () => performance.now(),
    turn: () => pause(0),
    wait: (milliseconds, signal) => new Promise<void>((resolve) => { const timer = setTimeout(resolve, milliseconds); signal.addEventListener("abort", () => { clearTimeout(timer); resolve(); }, { once: true }); }),
  });
  const calm = await Promise.all(Array.from({ length: scenario.waiters }, () => calmAfterLoad(1, 500)));
  expect(calm).toEqual(Array(scenario.waiters).fill(scenario.calm));
  expect(polls).toBeLessThanOrEqual(scenario.mostPolls);
  expect(asked).toBeLessThan(20);
});
