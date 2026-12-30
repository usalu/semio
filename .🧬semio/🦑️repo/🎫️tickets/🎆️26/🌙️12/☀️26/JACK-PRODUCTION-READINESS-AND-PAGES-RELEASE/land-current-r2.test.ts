import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import cases from "./land-current-r2-cases.json";
import { requireSingleLandedBatchV1 } from "./release-run-cut";

test("landing receipt requires a committed result", () => {
  const db = new Database(":memory:");
  try { for (const row of cases) {
    const report = { version: 1, status: row.status, landed: row.status === "landed" ? ["mb"] : [], left: [], results: [{ id: "mb", status: row.status, mode: "land", landings: row.landings, rollback: "rollback", entries: [{ path: "test", op: "write", base: null, after: "a" }] }] };
    const log = JSON.stringify(report, null, 2);
    const oracle = db.query("SELECT ?1='landed' AND ?2=1 AS ok").get(row.status, row.landings ? 1 : 0) as { ok: number };
    expect(Boolean(oracle.ok)).toBe(row.valid);
    if (row.valid) expect(requireSingleLandedBatchV1(log, "mb").id).toBe("mb");
    else expect(() => requireSingleLandedBatchV1(log, "mb")).toThrow();
  } } finally { db.close(); }
});

test("r2 landing retains assembler and source comparison and fences publication", () => {
  const original = readFileSync(new URL("./land-current-jack-release.ts", import.meta.url), "utf8");
  const candidate = readFileSync(new URL("./land-current-jack-r2.ts", import.meta.url), "utf8");
  const cut = (source: string) => {const s=source.replace('join(generated,"mb7"),tests=join(generated,"nt7")','join(generated,"mb"),tests=join(generated,"nt")');return s.slice(s.indexOf(' const stage=join(generated,"mb"'), s.indexOf(' await run(["land",stage]') < 0 ? s.indexOf(' hold.verify();\n assert.equal(JSON.stringify(await verifyR2PreparationSelectionV1') : s.indexOf(' await run(["land",stage]'));};
  expect(cut(candidate)).toBe(cut(original));
  expect(candidate).toContain('preparePersistentPhysicalLockV1(join(generated,"jack-current-landing-dispatch.l"))');
  expect(candidate).toContain('requireManagedR2SourceCut(await readFile');
  expect(candidate).toContain('requireSingleLandedBatchV1(landingLog,manifest.id)');
  expect(candidate.indexOf('assert.deepEqual(ordered(committed.entries),ordered(expected))')).toBeLessThan(candidate.indexOf('console.log(releaseRunCutLine(cut))'));
});
