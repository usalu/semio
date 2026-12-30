/** 📱 Checks that receipt-pinned promotion requires the mobile workbook lifecycle in both locales. */
import assert from "node:assert/strict";
import { expectedLanes, verifyReadinessMatrix } from "./site-publisher-1224/readiness-plan.ts";
import fixture from "./xlsx-touch-release-lanes.json";

const receipt = "a".repeat(64);
const desktopOnly = [...fixture.desktop, ...fixture.menus];
const lanes = [...fixture.desktop, ...fixture.touch, ...fixture.menus];
const matrix = (names: readonly string[]) => ({
  receiptSha256: receipt,
  complete: true,
  receiptVerified: true,
  passed: true,
  results: names.map(name => ({ name, exitCode: 0, signal: null }))
});
assert.deepEqual(expectedLanes, lanes);
assert.doesNotThrow(() => verifyReadinessMatrix(matrix(lanes), receipt));
assert.throws(() => verifyReadinessMatrix(matrix(desktopOnly), receipt));
const incorrect = matrix(lanes);
incorrect.results[fixture.desktop.length]!.exitCode = 1;
assert.throws(() => verifyReadinessMatrix(incorrect, receipt));
console.log("Touch release matrix cases passed");
