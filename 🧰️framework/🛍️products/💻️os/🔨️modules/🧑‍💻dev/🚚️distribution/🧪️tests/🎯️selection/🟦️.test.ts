import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { fileURLToPath } from "node:url";
import ts from "typescript";
import fixture from "./🔣️.json" with { type: "json" };
import { distributionSelectionV1, distributionStaticSiteV1 } from "../../📜️script.ts";

test("distribution selection matches the Original", () => {
  const db = new Database(":memory:");
  try {
    for (const row of fixture.cases) {
      const valid = db.query("select json_array_length(?1)=3 and json_extract(?1,'$[0]') in ('draw','bim','gis2d','gis3d') and json_extract(?1,'$[1]')='react' and json_extract(?1,'$[2]')=?2 and ?3 as accepted").get(JSON.stringify(row.args), row.actual, Number(row.workspace)) as { accepted: number };
      expect(Boolean(valid.accepted)).toBe(row.accepted);
      if (row.accepted) expect(distributionSelectionV1(row.args,row.actual,row.workspace)).toEqual({ variant: row.args[0], renderer: row.args[1], profile: row.actual });
      else expect(() => distributionSelectionV1(row.args,row.actual,row.workspace)).toThrow();
    }
  } finally { db.close(); }
});

test("distribution build references only bound shorthand values", () => {
  const script = fileURLToPath(new URL("../../📜️script.ts", import.meta.url));
  const program = ts.createProgram([script], { noLib: true, noResolve: true, noEmit: true });
  const unbound = program.getSemanticDiagnostics().filter(diagnostic => diagnostic.code === 18004);
  expect(unbound.map(diagnostic => ts.flattenDiagnosticMessageText(diagnostic.messageText, "\n"))).toEqual([]);
});

test("distribution preserves an explicit static-site request outside the local bundle route", () => {
  using db = new Database(":memory:");
  const selection = db.query(`
    SELECT json_extract(?1, '$.localBundle') = 0 AND
      (json_type(?1, '$.site') IS NOT NULL OR coalesce(json_extract(?1, '$.requested') = '1', 0))
      AS enabled
  `);
  for (const row of fixture.staticCases) {
    const oracle = selection.get(JSON.stringify(row)) as { enabled: number };
    expect(Boolean(oracle.enabled)).toBe(row.enabled);
    expect(distributionStaticSiteV1(row.site, row.requested, row.localBundle)).toBe(row.enabled ? "1" : undefined);
  }
});
