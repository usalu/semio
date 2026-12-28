/** 🧪️ Swatch events against the shared cases; every inverse must restore the start, compared with lodash. */
import { describe, expect, test } from "bun:test";
import { isEqual } from "lodash";
import fixture from "../🧫️fixtures/🔣️.json";
import type { SwatchGroup } from "../../../🟦️";
import { applySwatchEvent, inverseSwatchEvent, type SwatchEvent } from "../../🟦️";

const start = fixture.start as unknown as SwatchGroup[];
const applied = (groups: readonly SwatchGroup[], event: SwatchEvent): readonly SwatchGroup[] => {
  const result = applySwatchEvent(groups, event);
  if (!("groups" in result)) throw new Error(JSON.stringify(result));
  return result.groups;
};

describe("swatch events", () => {
  test("shared events and their inverses", () => {
    for (const row of fixture.rows) {
      const event = row.event as unknown as SwatchEvent;
      const after = applied(start, event);
      expect(after.map(group => `${group.id}:${group.swatches.map(swatch => swatch.id).join()}`), JSON.stringify(event)).toEqual(row.ids);
      const restored = inverseSwatchEvent(start, event).reduce(applied, after);
      expect(isEqual(restored, start), JSON.stringify(event)).toBe(true);
    }
  });

  test("events that change nothing have no inverse", () => {
    for (const event of fixture.unchanged as unknown as SwatchEvent[]) {
      expect(applySwatchEvent(start, event), JSON.stringify(event)).toEqual({ unchanged: true } as never);
      expect(inverseSwatchEvent(start, event)).toEqual([]);
    }
  });

  test("every inverse is at most one event", () => {
    for (const row of fixture.rows) expect(inverseSwatchEvent(start, row.event as unknown as SwatchEvent).length).toBe(1);
  });

  test("two events of one edit keep both changes, and undo them newest first", () => {
    for (const edit of fixture.edits) {
      let groups: readonly SwatchGroup[] = start;
      const undo: SwatchEvent[] = [];
      for (const event of edit.events as unknown as SwatchEvent[]) {
        undo.push(...inverseSwatchEvent(groups, event));
        groups = applied(groups, event);
      }
      expect(groups.map(group => `${group.id}:${group.swatches.map(swatch => swatch.id).join()}`), edit.name).toEqual(edit.ids);
      expect(isEqual(undo.reduceRight(applied, groups), start), edit.name).toBe(true);
    }
  });

  test("shared refusals", () => {
    for (const row of fixture.refused) expect(applySwatchEvent(start, row.event as unknown as SwatchEvent), JSON.stringify(row)).toEqual({ refusal: row.refusal } as never);
  });
});
