import { expect, mock, test } from "bun:test";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020";
import schema from "../../🧬️schema/🔣️.json";

const calls: unknown[][] = [];
mock.module(fileURLToPath(new URL("../../../../📡️scan-feed/🌐️all/🟦️.ts", import.meta.url)), () => ({allPlaygroundGeneratedArgumentsV1: async (...args: unknown[]) => { calls.push(["all", ...args]); return [["all-target"]]; }}));
mock.module(fileURLToPath(new URL("../../../../📡️scan-feed/⚛️react/🟦️.ts", import.meta.url)), () => ({reactPlaygroundGeneratedStageV1: async (...args: unknown[]) => { calls.push(["react", ...args]); return [["react-target"]]; }}));

test("generated stages dispatch their schema scan to its own provider", async () => {
  const { runPlaygroundStageV1 } = await import("../🟦️.ts");
  const base = {version: 1 as const, stage: "generated" as const, workspace: "/fixture", variant: "grid2d"};
  const validate = new Ajv2020({strict:true}).compile(schema.definitions.Request);
  const db = new Database(":memory:");
  try {
    for (const scan of ["all", "react"]) {
      expect(validate({...base, scan})).toBe(true);
      expect(db.query("SELECT CASE WHEN ? = ? THEN ? ELSE ? END AS provider").get(scan, "all", "all-target", "react-target")).toEqual({provider: `${scan}-target`});
    }
  } finally { db.close(); }
  expect(await runPlaygroundStageV1({...base, scan: "all"})).toEqual({generated: [["all-target"]]});
  expect(await runPlaygroundStageV1({...base, scan: "react", configured: "catalog"})).toEqual({generated: [["react-target"]]});
  expect(calls).toEqual([["all", "/fixture", undefined], ["react", "/fixture", "grid2d", "catalog", undefined]]);
});
