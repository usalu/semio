import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import fc from "fast-check";
import fixture from "./🔣️.json";
import schema from "./🧬️schema.json";

/** 🧮️ Independent model of one fill run: it dispatches its commit only from the step that finishes it, and a closed run takes no further step. */
function run(cells: number, closeAfter: number, turns: number): { dispatched: number; held: number } {
  let decided = 0;
  let held = cells;
  let dispatched = 0;
  let closed = false;
  for (let turn = 0; turn < turns; turn += 1) {
    if (turn === closeAfter) {
      closed = true;
      held = 0;
    }
    if (closed || decided === cells) continue;
    decided += 1;
    if (decided === cells) dispatched += 1;
  }
  return { dispatched, held };
}

describe("close during a fill run", () => {
  test("🧬️ the cases match their schema", () => {
    const validate = new Ajv().compile(schema);
    expect(validate(fixture)).toBe(true);
    expect(new Set(fixture.cases.map((entry) => entry.id)).size).toBe(fixture.cases.length);
  });

  test("🚪️ a run closed before it finishes dispatches nothing and holds nothing", () => {
    for (const entry of fixture.cases) {
      fc.assert(
        fc.property(fc.integer({ min: 2, max: 64 }), fc.integer({ min: 1, max: 128 }), (cells, extra) => {
          const closeAfter = entry.closeAt === "beforeFirstStep" ? 0 : 1;
          expect(run(cells, closeAfter, closeAfter + extra)).toEqual({ dispatched: entry.dispatched, held: 0 });
        }),
      );
    }
  });
});
