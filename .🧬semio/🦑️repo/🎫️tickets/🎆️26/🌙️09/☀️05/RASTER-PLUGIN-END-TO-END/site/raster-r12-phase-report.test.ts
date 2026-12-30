/** 🧮️ The comparison accepts only complete bounded pair records from the pinned R12 site. */
import { expect, test } from "bun:test";
import { RASTER_LARGE_PHASES_V1 } from "./raster-r12-phases.ts";
import { compareRasterR12LogV1 } from "./raster-r12-phase-report.ts";

const identity = "RASTER_R12_IDENTITY_V1 " + JSON.stringify({ receiptSha256: "0f2414c33d07274a7bb36d866bc4d5fcb134a016b418fb16f0e22ee56d5d18d9" });
const row = (command: string, factor: number) => "RASTER_PHASE_V1 " + JSON.stringify({ version: 1, command, complete: true, marks: RASTER_LARGE_PHASES_V1.map((name, index) => [name, index * factor]) });
const log = [identity, row("Flatten Image", 2), row("Merge Down", 3), identity].join("\n");

test("compares independent phase differences in milliseconds", () => {
  const result = compareRasterR12LogV1(log);
  expect(result.flatten.restoreMs).toBe(2);
  expect(result.merge.restoreMs).toBe(3);
  expect(result.difference.restoreMs).toBe(1);
  expect(result.flatten.firstRevisionWaitMs).toBe(2);
});

test("rejects incomplete or duplicate records and wrong identity", () => {
  expect(() => compareRasterR12LogV1(log.replace("\"complete\":true", "\"complete\":false"))).toThrow();
  expect(() => compareRasterR12LogV1(log + "\n" + row("Flatten Image", 2))).toThrow();
  expect(() => compareRasterR12LogV1(log.replaceAll("0f2414c33d07274a7bb36d866bc4d5fcb134a016b418fb16f0e22ee56d5d18d9", "wrong"))).toThrow();
});
