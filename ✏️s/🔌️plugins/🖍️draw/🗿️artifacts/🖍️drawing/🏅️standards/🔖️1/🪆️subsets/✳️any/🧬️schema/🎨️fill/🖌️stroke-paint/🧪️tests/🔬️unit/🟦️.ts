/** 🧪️ Stroke paint edits against the shared cases; untouched stroke fields are compared with lodash. */
import { describe, expect, test } from "bun:test";
import { omit } from "lodash";
import fixture from "../🧫️fixtures/🔣️.json";
import type { FillEdit } from "../../../🟦️";
import { editStrokePaint, type PaintedStroke } from "../../🟦️";

describe("stroke paint", () => {
  test("shared cases", () => {
    for (const row of fixture.cases) {
      const stroke = row.stroke as unknown as PaintedStroke;
      const before = structuredClone(stroke);
      const run = () => editStrokePaint(stroke, row.edit as unknown as FillEdit);
      if (row.error) expect(run, row.name).toThrow(row.error);
      else {
        const after = run();
        expect(after, row.name).toEqual(row.after as never);
        expect(omit(after, ["color", "paint"]), row.name).toEqual(omit(before, ["color", "paint"]) as never);
      }
      expect(stroke, row.name).toEqual(before as never);
    }
  });
});
