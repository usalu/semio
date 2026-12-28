/** 🧪️ The outgoing instance against the shared cases, whose phases are worked out by hand from the bounds; no library covers them. */
import { describe, expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🔣️.json";
import { cancelledOnLeaving, firstSaveStep, step, unsaved, type Event, type Outgoing } from "../../🟦️.ts";

describe("outgoing instance", () => {
  for (const row of fixture.cases) test(row.name, () => {
    let state: readonly Outgoing[] = [];
    for (const expected of row.steps) {
      const next = step(state, expected.event as Event);
      state = next.state;
      expect(next.effects.map((effect) => `${effect.kind}:${effect.key}`)).toEqual(expected.effects);
      expect(state.map((entry) => `${entry.key}:${entry.phase}`)).toEqual(expected.phases);
      expect(unsaved(state)).toBe(expected.unsaved);
    }
  });
  for (const row of fixture.firstSave) test(row.name, () => {
    for (const each of row.steps) expect<string>(firstSaveStep(each.busy, each.cancelled)).toBe(each.expected);
  });
  for (const row of fixture.leaving) test(row.name, () => {
    expect<string[]>(row.operations.filter((each) => cancelledOnLeaving(each.abandonable, row.repeating)).map((each) => each.name)).toEqual(row.cancelled);
  });
});
