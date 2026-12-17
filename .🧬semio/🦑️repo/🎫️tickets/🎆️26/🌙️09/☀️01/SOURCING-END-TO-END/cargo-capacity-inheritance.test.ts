import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { inheritedBuildCapacityEnvironmentV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧲️inheritance/🟦️.ts";
import { hostBootAtV1, holderStartV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import cases from "./cargo-capacity-inheritance-vectors.json" with { type: "json" };

test("only a matching live grant and plan reach Cargo", () => {
  using db = new Database(":memory:");
  const oracle = db.query<{ trusted: number }, [string | null, string | null, number]>("select coalesce(? = ?, 0) and ? as trusted");
  const home = mkdtempSync(join(import.meta.dir, "🗑️generated/cargo-inherit-"));
  try {
    mkdirSync(join(home, "grants"));
    for (const row of cases) {
      const plan = row.planGrant === null ? undefined : JSON.stringify({ version: 1, id: row.planGrant, jobs: 1, cpu: 1, memoryMegabytes: 512, fixedMegabytes: 200, floorMegabytes: 900 });
      if (row.live) {
        const at = Date.now();
        writeFileSync(join(home, "grants", row.grant! + ".json"), JSON.stringify({ id: row.grant, operation: "cargo", jobs: 1, cpu: 1, reservedMegabytes: 712, admittedAtMs: at, observedMegabytes: null, pid: process.pid, ...holderStartV1(process.pid), bootAtMs: hostBootAtV1(home, at) }));
      }
      const result = inheritedBuildCapacityEnvironmentV1({ SEMIO_HOST_CAPACITY_GRANT: row.grant ?? undefined, SEMIO_HOST_CAPACITY_PLAN: plan, SEMIO_HOST_CAPACITY_DIRECTORY: home, EXCLUDED: "caller-data" });
      expect(Boolean(oracle.get(row.grant, row.planGrant, Number(row.live))?.trusted)).toBe(row.expected);
      expect(result.SEMIO_HOST_CAPACITY_GRANT).toBe(row.expected ? row.grant! : undefined);
      expect(result.SEMIO_HOST_CAPACITY_PLAN).toBe(row.expected ? plan : undefined);
      expect(result.SEMIO_HOST_CAPACITY_DIRECTORY).toBe(row.expected ? home : undefined);
      expect(result).not.toHaveProperty("EXCLUDED");
    }
  } finally { rmSync(home, { recursive: true, force: true }); }
});
