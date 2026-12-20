import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { join } from "node:path";
import { tryStageMcpCatalogV1 } from "../mcp-catalog-stage.ts";
import cases from "./mcp-catalog-stage.json" with { type: "json" };

test.each(cases)("$name", async row => {
  using db = new Database(":memory:");
  const oracle = db.query(`
    WITH screen AS (
      SELECT :configured = 'exact' AND :target = 'exact' AND :mode = 'prototype'
        AND NOT :held AND :interruption <> 'before' AS lookups
    ), prepared AS (
      SELECT lookups, lookups AND :provider = 'exact' AND :interruption <> 'provider' AS stages FROM screen
    )
    SELECT lookups, stages, CASE
      WHEN :interruption = 'before' OR (lookups AND :interruption = 'provider') OR (stages AND :interruption = 'stage') THEN 'aborted'
      WHEN stages AND :interruption = 'wrong-root' THEN 'different'
      WHEN stages THEN 'true'
      ELSE 'false'
    END AS result FROM prepared
  `);
  expect(oracle.get({
    ":configured": row.configured, ":target": row.target, ":provider": row.provider, ":mode": row.mode,
    ":held": +row.held, ":interruption": row.interruption,
  })).toEqual({ lookups: row.lookups, stages: row.stages, result: String(row.result) });

  const workspace = process.cwd(), publication = join(workspace, "catalogue");
  const project = "@semio/example", generateTarget = "generate", declared = `${project}:${generateTarget}`;
  const configured = row.configured === "none" ? undefined : row.configured === "relative" ? "catalogue" : publication;
  const catalogTarget = row.target === "missing" ? undefined : declared;
  const target = `${row.target === "other" ? "unrelated" : declared}:${row.mode}`;
  const controller = new AbortController();
  if (row.interruption === "before") controller.abort();
  let lookups = 0, stages = 0;
  let result: boolean | string;
  try {
    result = await tryStageMcpCatalogV1({ workspace, configured, target, catalogTarget, mode: row.mode, held: row.held, signal: controller.signal }, {
      provider: async (ownerWorkspace, ownerPublication) => {
        lookups++;
        expect([ownerWorkspace, ownerPublication]).toEqual([workspace, publication]);
        if (row.interruption === "provider") controller.abort();
        if (row.provider === "missing") return undefined;
        return { project, generateTarget: row.provider === "other-target" ? "elsewhere" : generateTarget, publication: { outputRoot: row.provider === "other-root" ? "other" : "catalogue" } };
      },
      stage: async () => {
        stages++;
        if (row.interruption === "stage") controller.abort();
        return row.interruption === "wrong-root" ? join(workspace, "other") : publication;
      },
    });
  } catch (error) {
    if (error === controller.signal.reason) result = "aborted";
    else {
      expect((error as Error).message).toContain("different publication");
      result = "different";
    }
  }
  expect({ result, lookups, stages }).toEqual({ result: row.result, lookups: row.lookups, stages: row.stages });
});
