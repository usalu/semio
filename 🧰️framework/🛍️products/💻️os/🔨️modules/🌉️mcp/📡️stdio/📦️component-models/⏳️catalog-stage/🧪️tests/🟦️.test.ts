import { Database } from "bun:sqlite";
import { describe, expect, test } from "bun:test";
import { createMcpCatalogStageGateV1 } from "../🟦️.ts";
import cases from "./⏱️settlement.json";

describe("MCP catalog stage", () => {
  for (const [index, fixture] of cases.entries()) {
    test(`matches SQL settlement for vector ${index}`, async () => {
      const db = new Database(":memory:");
      try {
        const actual = db.query(`
          SELECT CASE WHEN ?1 THEN 'cancelled'
                      WHEN (SELECT value FROM json_each(?2) ORDER BY key LIMIT 1) = 0 THEN 'ready'
                      ELSE 'failed' END AS outcome
        `).get(fixture.aborted, JSON.stringify(fixture.statuses));
        expect(actual).toEqual({ outcome: fixture.outcome });
      } finally {
        db.close();
      }
      const gate = createMcpCatalogStageGateV1();
      const controller = new AbortController();
      const waiting = gate.wait(controller.signal).then(
        () => "ready",
        error => error === controller.signal.reason ? "cancelled" : "failed",
      );
      if (fixture.aborted) controller.abort();
      for (const status of fixture.statuses) gate.settle(status);
      expect(await waiting).toBe(fixture.outcome);
      if (fixture.aborted) await expect(gate.wait(new AbortController().signal)).resolves.toBeUndefined();
    });
  }
});
