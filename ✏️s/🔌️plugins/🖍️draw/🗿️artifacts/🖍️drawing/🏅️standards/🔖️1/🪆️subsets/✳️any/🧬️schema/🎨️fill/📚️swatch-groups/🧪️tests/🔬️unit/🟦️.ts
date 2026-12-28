/** 🧪️ Group edits, refusals, bounds and the paints they change against the shared cases; moves are cross-checked with lodash. */
import { describe, expect, test } from "bun:test";
import { without } from "lodash";
import fixture from "../🧫️fixtures/🔣️.json";
import { applySwatchOperation, PAINT_LINK_CAPACITY, resolveSwatch, settlePaint, settlePaints, SWATCH_CAPACITY, SWATCH_GROUP_CAPACITY, type LinkedPaint, type SwatchGroup, type SwatchOperation } from "../../🟦️";

const start = fixture.start as unknown as SwatchGroup[];
const paints = fixture.paints as unknown as LinkedPaint[];
const applied = (groups: readonly SwatchGroup[], operation: SwatchOperation): SwatchGroup[] => {
  const result = applySwatchOperation(groups, operation);
  if ("refusal" in result) throw new Error(result.refusal);
  return result.groups;
};

describe("swatch groups", () => {
  test("shared operations", () => {
    for (const row of fixture.operations) {
      const operation = row.operation as unknown as SwatchOperation;
      const result = applySwatchOperation(start, operation);
      if (row.refusal) {
        expect(result, JSON.stringify(row)).toEqual({ refusal: row.refusal } as never);
        continue;
      }
      const groups = applied(start, operation);
      expect(groups.map(group => `${group.id}:${group.swatches.map(swatch => swatch.id).join()}`), JSON.stringify(row)).toEqual(row.ids!);
      expect(groups.map(group => group.name)).toEqual(row.names!);
      if (row.added) expect(groups[0]!.swatches.at(-1)!.name).toBe(row.added);
      expect(settlePaints(groups, paints)).toEqual({ updates: row.updates } as never);
    }
    expect(start[0]!.swatches.map(swatch => swatch.id)).toEqual(["red", "ink"]);
  });
  test("moving keeps the others in order", () => {
    const moved = applied(start, { kind: "moveSwatch", id: "red", group: "brand", index: 1 });
    expect(moved[0]!.swatches.map(swatch => swatch.id)).toEqual([...without(["red", "ink"], "red"), "red"]);
  });
  test("concurrent swatch and paint events settle alike in both orders", () => {
    for (const row of fixture.concurrent) {
      const paint = row.paint as unknown as LinkedPaint;
      const after = (row.swatch as unknown as SwatchOperation[]).reduce<readonly SwatchGroup[]>(applied, start);
      expect(settlePaint(after, paint), `${row.name}: swatch first`).toEqual(row.settled as never);
      let groups: readonly SwatchGroup[] = start;
      let shown = settlePaint(groups, paint);
      for (const operation of row.swatch as unknown as SwatchOperation[]) {
        groups = applied(groups, operation);
        const result = settlePaints(groups, [shown]);
        if ("updates" in result) shown = result.updates[0] ?? shown;
      }
      expect(shown, `${row.name}: paint first`).toEqual(row.settled as never);
    }
  });
  test("references and bounds", () => {
    expect(resolveSwatch(start, "paper")!.name).toBe("Paper");
    expect(resolveSwatch(start, "gone")).toBeUndefined();
    let groups: SwatchGroup[] = [];
    for (let index = 0; index < SWATCH_GROUP_CAPACITY; index++) groups = applied(groups, { kind: "addGroup", id: `g${index}`, name: "G" });
    expect(applySwatchOperation(groups, { kind: "addGroup", id: "more", name: "G" })).toEqual({ refusal: "groupsFull" });
    const colours = Array.from({ length: SWATCH_CAPACITY }, (_, index) => [`s${index}`, [(index % 256) / 255, Math.floor(index / 256) / 255, 0, 1]] as const);
    groups = applied(groups, { kind: "addColours", group: "g0", colours });
    expect(applySwatchOperation(groups, { kind: "addColours", group: "g1", colours: [["over", [0, 0, 1, 1]]] })).toEqual({ refusal: "swatchesFull" });
    expect(settlePaints(start, Array.from({ length: PAINT_LINK_CAPACITY + 1 }, () => paints[0]!))).toEqual({ refusal: "tooManyLinks" });
  });
});
