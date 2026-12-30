import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import fixture from "./r2-managed-cut.json";
import { managedR2SourceCutLine, requireManagedR2SourceCut, r2Pins } from "./r2-managed-cut";

const oldRun = "20261229T150327867Z-74312-shonnq", otherRun = "20261229T150327868Z-74313-shonnq";
test("managed r2 proof binds the selected receipt and rejects mismatches", () => {
  const db = new Database(":memory:");
  try {
    for (const row of fixture) {
      const pair = { recordSha256: "a".repeat(64), logSha256: "b".repeat(64) };
      const receipt: any = { schema: "semio.jack.r2-preparation/v1", oldRun, selectedRun: row.same ? oldRun : otherRun, branch: row.branch, ...r2Pins, records: { old: pair, selected: pair } };
      const oracle = db.query("SELECT (?1='adopt' AND ?2=1) OR (?1='replace' AND ?2=0) AS ok").get(row.branch, row.same ? 1 : 0) as { ok: number };
      expect(Boolean(oracle.ok)).toBe(row.valid);
      if (!row.valid) { expect(() => managedR2SourceCutLine(receipt)).toThrow(); continue; }
      const marker = managedR2SourceCutLine(receipt);
      expect(requireManagedR2SourceCut(marker, receipt)).toBe(receipt.selectedRun);
      expect(() => requireManagedR2SourceCut(marker + "\n" + marker, receipt)).toThrow();
      expect(() => requireManagedR2SourceCut(marker, { ...receipt, inventorySha256: "0".repeat(64) })).toThrow();
      expect(() => requireManagedR2SourceCut(marker, { ...receipt, records: { ...receipt.records, selected: { ...pair, logSha256: "c".repeat(64) } } })).toThrow();
    }
  } finally { db.close(); }
});

test("r2 gate retains the complete nq test sequence", () => {
  const original = readFileSync(new URL("./nq-gate.ts", import.meta.url), "utf8");
  const variant = readFileSync(new URL("./nq-r2-gate.ts", import.meta.url), "utf8");
  const sequence = (s: string) => s.slice(s.indexOf('const paths=['), s.indexOf('\nconsole.log('));
  expect(sequence(variant)).toBe(sequence(original));
  expect(variant).toContain('verifyR2PreparationSelectionV1({root,oldRun,selectedRun:preparation})');
  expect(variant).toContain('assert.equal(hash(await readFile(join(generated,"r2/blob",sha))),sha,path)');
});
