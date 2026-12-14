import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🔣️.json" with { type: "json" };
import { describeHostWaitReportV1, hostWaitReportsV1 } from "../🟦️.ts";
import decisionFixture from "../../../🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import { readHostCapacityPolicyV1, type HostDecisionV1, type HostGrantV1, type HostSampleV1 } from "../../🟦️.ts";

test("the wait report follows the evaluator and keeps unobserved timing unknown", () => {
  const nowMs = 20_000, admittedAtMs = 2_000, policy = readHostCapacityPolicyV1(decisionFixture.policy);
  const host = { atMs: nowMs, availableMegabytes: 2048, totalMegabytes: 8192 } as HostSampleV1;
  const database = new Database(":memory:");
  try {
    const oracle = database.query<{ eta: number | null; basis: string | null; short: number }, [string]>(`
      SELECT CASE WHEN json_extract(?1, '$.verdict')='admit' THEN NULL
                  WHEN json_extract(?1, '$.reason')='memory' AND json_extract(?1, '$.finishMs') > 20000 THEN json_extract(?1, '$.finishMs') - 20000 END AS eta,
             CASE WHEN json_extract(?1, '$.verdict')='admit' THEN NULL
                  WHEN json_extract(?1, '$.reason') IN ('swap','files','warden-held') THEN 'host'
                  WHEN json_extract(?1, '$.reason')='memory' AND json_extract(?1, '$.finishMs') > 20000 THEN 'grant-ends'
                  ELSE 'unknown' END AS basis,
             CASE WHEN json_extract(?1, '$.verdict')='admit' THEN 0 ELSE 512 END AS short
    `);
    for (const row of fixture) {
      const holder: HostGrantV1 = { id: "holding", label: "Build", operation: "cargo", jobs: 1, cpu: 1, observedMegabytes: 1024, reservedMegabytes: 1200, pid: 44, admittedAtMs, startMs: 1_000, bootAtMs: 0,
        ...(row.finishMs === null ? {} : { expectedMilliseconds: row.finishMs - admittedAtMs }) };
      const decision = { id: row.id, verdict: row.verdict, reason: row.reason, jobs: 0, reservedMegabytes: 0 } as HostDecisionV1;
      const request = { id: row.id, priority: "batch" as const, operation: "test", minimumJobs: 1, preferredJobs: 1, fixedMegabytes: 512, perJobMegabytes: 1024, cpuPerJob: 1 };
      const [report] = hostWaitReportsV1(policy, host, [holder], [{ request, arrivedAtMs: 10_000, pid: 50, startMs: 9000 }],
        { floorMegabytes: 0, unrealizedMegabytes: 0, headroomMegabytes: 1024, binding: "available", loadRoom: null, reachableMegabytes: 2048, decisions: [decision] }, nowMs);
      if (row.verdict === "admit") { expect(report, "an admitted request waits for nothing (see wait-eta)").toBeUndefined(); continue; }
      expect(report).toBeDefined();
      const value = { eta: report!.etaMilliseconds, basis: report!.basis, short: report!.shortMegabytes };
      expect(value as unknown).toEqual({ eta: row.eta, basis: row.basis, short: row.short });
      expect(value as unknown).toEqual(oracle.get(JSON.stringify(row))!);
      for (const language of ["en", "de"] as const) {
        const description = describeHostWaitReportV1(language, report!);
        expect(description).toContain(row.id);
        expect(description).not.toMatch(/\{[a-z]+\}/u);
        if (row.basis === "grant-ends") expect(description).toContain("Build");
      }
    }
  } finally {
    database.close();
  }
});