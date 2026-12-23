// 📏️ Independent oracle: which solves keep a saved state, which are refused, and which refusal each runner message names.
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/📏️large-documents/🔣️.json";

const header = 8 + 24 * 8 + 8;
const stateAtLeast = (nodes: number, patterns: number) => header + nodes * (Math.ceil(patterns / 64) + 2) * 8;
const stateAtMost = (nodes: number, patterns: number) => stateAtLeast(nodes, patterns) + nodes * patterns * 8 + nodes * 48 + nodes * 8;

test("saved state and commit refusal follow from the document size", () => {
  for (const row of fixture.solves) {
    if (row.state === "saved") expect(stateAtMost(row.nodes, row.patterns)).toBeLessThanOrEqual(fixture.checkpointBytes);
    else expect(stateAtLeast(row.nodes, row.patterns)).toBeGreaterThan(fixture.checkpointBytes);
    expect({ name: row.name, refused: row.nodes > fixture.commitCells }).toEqual({ name: row.name, refused: row.fault !== null });
  }
});

const refusal = (message: string) => (/deadline/.test(message) ? "wfc-solve-deadline-exceeded" : /exhausted|exceeded/.test(message) ? "wfc-solve-budget-exhausted" : "wfc-solve-host-refused");

test("runner messages name one refusal each", () => {
  for (const row of fixture.headless) expect({ message: row.message, code: refusal(row.message) }).toEqual(row);
});
