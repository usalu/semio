import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import fixture from "./raster-default-cut.json" with { type: "json" };
import { defaultPlaygroundSourceCutArgumentsV1, sourceCutResumeArgumentsV1 } from "../📸️cut-flag/🟦️.ts";
import { rootDevPlaygroundRequestV1 } from "../📨️playground-request/🟦️.ts";

test("the bare Raster WGPU prototype request owns the prepared cut by default", () => {
  const db = new Database(":memory:");
  try {
    for (const row of fixture.cases) {
      const a = row.argv;
      const sql = db.query("select ?1=5 and ?2=\"dev\" and ?3=\"playground\" and ?4=\"raster\" and ?5=\"wgpu\" and ?6=\"prototype\" yes").get(a.length, ...a.slice(0, 5)) as { yes: number };
      expect(Boolean(sql.yes)).toBe(row.default);
      const actual = defaultPlaygroundSourceCutArgumentsV1(a);
      expect(actual).toEqual(row.default ? [...a, "--source-cut"] : a);
      if (row.default) {
        expect(rootDevPlaygroundRequestV1(actual)?.sourceCut).toBe(true);
        expect(sourceCutResumeArgumentsV1(actual, "a".repeat(64))?.at(-1)).toBe("--source-cut=" + "a".repeat(64));
      }
    }
  } finally { db.close(); }
});

test("root canonicalizes before capability issuance and received-cut routing", () => {
  const source = readFileSync("📜️script.ts", "utf8");
  const canonical = source.indexOf("const args = defaultPlaygroundSourceCutArgumentsV1(process.argv.slice(2))");
  expect(canonical).toBeGreaterThan(-1);
  expect(source.indexOf("rootCommandFreshCapabilitiesV1(WORKSPACE_ROOT,args", canonical)).toBeGreaterThan(canonical);
  expect(source.indexOf("sourceCutOptionV1(args.at(-1))", canonical)).toBeGreaterThan(canonical);
});
