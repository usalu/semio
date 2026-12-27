/** 🧭️ A retained describe must never prepare the mutable checkout. */
import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { componentClosureStartV1 } from "../📸️plan/🧭️closure/🟦️.ts";
import { runComponentDescribeV1 } from "../📋️contract/🟦️.ts";
import cases from "./🔣️describe-source.json" with { type: "json" };

test("the real describe entry prepares only live or fresh-capture sources", async () => {
 const source = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
 const entry = "async function describeComponentsV1" + source.split("export async function describeComponentsV1")[1]!.split("\n}\n")[0] + "\n}";
 const code = new Bun.Transpiler({ loader: "ts" }).transformSync(entry);
 const db = new Database(":memory:");
 try {
  for (const row of cases) {
   const calls: string[] = [];
   const expected = db.query("SELECT CASE WHEN (?1 <> '/live' AND ?2 IS NOT NULL AND ?2 <> ?1) OR (?2 IS NOT NULL AND ?2 <> 1 AND NOT ?3) THEN 0 ELSE 1 END AS build, CASE WHEN ?1 = '/live' AND (?2 IS NULL OR ?2 = 1) THEN 1 ELSE 0 END AS prepare").get(row.source, row.snapshot === true ? 1 : row.snapshot, Number(row.managed)) as { build: number; prepare: number };
   expect(Boolean(expected.build), row.name).toBe(row.build);
   expect(Boolean(expected.build && expected.prepare), row.name).toBe(row.prepare);
   const names = ["requireIssuedResourceControlInvocationV1", "readNativeCallerAuthorityV1", "componentsDescribePlanV1", "buildModeEnvironment", "runComponentDescribeV1", "prepareComponentOwnersV1", "runRepositoryComponentDriverV1", "componentsDescribeSummaryV1", "componentClosureStartV1", "checkoutSnapshotOfV1", "lstatSync", "sameCallerCheckoutV1", "console"];
   const run = new Function(...names, code + ";return describeComponentsV1")(
    () => {}, () => ({ original: { buildMode: "release" }, sourceRoot: row.source }),
    () => ({ facet: "model", profile: "release", selected: new Set(["raster"]), plan: {}, snapshotLockScoped: false, snapshotSources: row.snapshot ?? undefined }),
    () => ({}), runComponentDescribeV1, async () => { calls.push("prepare"); },
    async () => { componentClosureStartV1({repoRoot:"/live", authoritySourceRoot:row.source, mode:"release", facet:"model", retainedClaim:false, retainedEmitter:false, emitterHeld:false, emitterPin:false, ...(row.snapshot === null ? {} : {snapshotSources:row.snapshot as true|string}), managed:()=>row.managed}); calls.push("build"); return { staged: [], report: "report" }; }, () => "done", componentClosureStartV1,
    () => row.managed, () => ({ isDirectory: () => true }), () => true, { log: () => {} },
   );
   let failed = false;
   try { await run("/live", { capabilities: {} }, [], {}, {}); } catch (error) { if (row.build) throw error; failed = true; }
   expect(failed, row.name).toBe(!row.build);
   expect(calls.includes("prepare"), row.name).toBe(row.prepare);
   expect(calls.includes("build"), row.name).toBe(row.build);
  }
 } finally { db.close(); }
});
