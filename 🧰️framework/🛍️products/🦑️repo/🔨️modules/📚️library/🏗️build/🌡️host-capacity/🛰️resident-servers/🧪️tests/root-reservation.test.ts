/** 📏️ A resident root learns its measured grant even when its policy omits the phase ceiling. */
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { readHostCapacityPolicyV1, type HostEstimateStoreV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import buildPolicy from "../../../🔣️policy.json" with { type: "json" };
import { residentRootLineageV1, residentRootReservationV1, type ResidentServerTableV1 } from "../🟦️.ts";
import cases from "./root-reservation.json" with { type: "json" };

const args = ["dev", "playground", "fixture"];
const now = 100_000;
const policy = readHostCapacityPolicyV1(buildPolicy.hostCapacity);
const { maximumPhaseMegabytes: _maximum, ...uncapped } = policy.estimates;
const rows: ResidentServerTableV1 = {
  version: 1,
  rows: [{ segments: args, priorMegabytes: 1024 }],
  learning: { stepMegabytes: 256 },
  level: { marginMegabytes: 0 },
  messages: { en: { background: "{label}" }, de: { background: "{label}" } },
};

test("the learned resident reservation agrees with SQLite with or without a phase ceiling", () => {
  using database = new Database(":memory:");
  const estimate = database.query<{ megabytes: number }, [number | null, number | null, number]>(`
    SELECT CASE WHEN ?1 IS NULL THEN 1024 ELSE
      min(coalesce(?2, max(1024, ?3, ((?1 + 255) / 256) * 256)),
          max(1024, ?3, ((?1 + 255) / 256) * 256)) END AS megabytes
  `);
  for (const row of cases) {
    const estimates = { ...uncapped, minimumSamples: 1, marginBasisPoints: 0, ...(row.maximum === null ? {} : { maximumPhaseMegabytes: row.maximum }) };
    const samples = row.peak === null ? [] : [{ atMs: now, ratioBasisPoints: 10_000, activeMilliseconds: 1000, peakMegabytes: row.peak }];
    const store: HostEstimateStoreV1 = { version: 1, classes: { [residentRootLineageV1(args).at(-1)!]: { samples } } };
    expect(estimate.get(row.peak, row.maximum, estimates.minimumMegabytes)?.megabytes, row.name).toBe(row.expected);
    expect(residentRootReservationV1(args, { ...policy, estimates }, store, now, rows), row.name).toBe(row.expected);
  }
});
