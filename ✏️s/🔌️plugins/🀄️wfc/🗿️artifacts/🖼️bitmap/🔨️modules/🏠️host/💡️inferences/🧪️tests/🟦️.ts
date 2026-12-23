/** ⛽️ The headless budgets of the portable cases, recomputed with arbitrary-precision integers. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const fixture = JSON.parse(readFileSync(resolve(import.meta.dir, "🧫️budgets/🔣️.json"), "utf8"));
const refusals = JSON.parse(readFileSync(resolve(import.meta.dir, "🧫️refusals/🔣️.json"), "utf8"));
const smaller = (a: bigint, b: bigint) => (a < b ? a : b);
const larger = (a: bigint, b: bigint) => (a > b ? a : b);

test("the budget grows with output cells times the pattern bound and never drops below the floor", () => {
  for (const row of fixture.cases) {
    const patterns = smaller(BigInt(row.inputWidth) * BigInt(row.inputHeight) * BigInt(row.symmetry), 4096n);
    expect(larger(4n * BigInt(row.outputWidth) * BigInt(row.outputHeight) * patterns, 100_000_000n), row.id).toBe(BigInt(row.budget));
  }
});

test("a runner message is classified by deadline first, then by exhaustion", () => {
  for (const { message, notice } of refusals.cases) {
    const expected = message.startsWith("wfc.") ? message : `wfc.bitmap.solve.${/deadline/.test(message) ? "deadline-exceeded" : /exhausted|exceeded/.test(message) ? "budget-exhausted" : "host-refused"}`;
    expect(notice, message).toBe(expected);
  }
});
