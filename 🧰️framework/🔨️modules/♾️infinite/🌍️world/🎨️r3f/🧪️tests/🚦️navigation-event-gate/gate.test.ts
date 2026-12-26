import { describe, expect, test } from "bun:test";
import { createWorldNavigationEventGate } from "../../🎬️canvas/🟦️.tsx";

const harness = (enabled = true) => {
  const state = { enabled, writes: [] as boolean[] };
  const gate = createWorldNavigationEventGate(() => state.enabled, (next) => { state.enabled = next; state.writes.push(next); });
  return { state, gate };
};

describe("navigation event gate", () => {
  test("a click (no camera change) never touches the scene events", () => {
    const { state, gate } = harness();
    gate.start();
    gate.end();
    expect(state.writes).toEqual([]);
  });

  test("a wheel notch (one change) never touches the scene events", () => {
    const { state, gate } = harness();
    gate.start();
    gate.change();
    gate.end();
    expect(state.writes).toEqual([]);
  });

  test("a drag turns the events off once and gives them back at its end", () => {
    const { state, gate } = harness();
    gate.start();
    for (let move = 0; move < 30; move += 1) gate.change();
    expect(state.writes).toEqual([false]);
    gate.end();
    expect(state.writes).toEqual([false, true]);
    expect(state.enabled).toBe(true);
  });

  test("camera changes outside a gesture never hold the events", () => {
    const { state, gate } = harness();
    gate.start();
    gate.end();
    for (let pose = 0; pose < 3; pose += 1) gate.change();
    expect(state.writes).toEqual([]);
  });

  test("events somebody else switched off stay off", () => {
    const { state, gate } = harness(false);
    gate.start();
    gate.change();
    gate.change();
    gate.end();
    expect(state.writes).toEqual([]);
    expect(state.enabled).toBe(false);
  });

  test("the next gesture counts from zero again", () => {
    const { state, gate } = harness();
    gate.start();
    gate.change();
    gate.end();
    gate.start();
    gate.change();
    gate.end();
    expect(state.writes).toEqual([]);
  });
});
