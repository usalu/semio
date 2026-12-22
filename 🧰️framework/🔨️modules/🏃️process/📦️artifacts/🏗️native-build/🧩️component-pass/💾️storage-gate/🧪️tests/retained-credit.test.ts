import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import { appendFileSync, mkdtempSync, readFileSync, rmSync, symlinkSync, truncateSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { testPythonV1 } from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { mergeRetainedAttemptV1, observeRetainedFileV1, retainedCreditBytesV1, retainedUnitOfV1, type RetainedAttemptV1, type RetainedContextV1, type RetainedObservationV1 } from "../🟦️.ts";

type CreditCase = Readonly<{ name: string; current: RetainedContextV1; attempt: RetainedAttemptV1 | null; charges: readonly { key: string; bytes: number }[]; observed: Readonly<Record<string, { size: number; modifiedNs: string }>>; expectedBytes: number }>;
type MergeCase = Readonly<{ name: string; prior: RetainedAttemptV1 | null; next: RetainedAttemptV1; expected: RetainedAttemptV1 }>;

const oracle = fileURLToPath(new URL("./🐍️oracle/🐍️.py", import.meta.url));
const python = (cases: unknown): unknown[] => { const result = spawnSync(testPythonV1() ?? "python3", ["-I", oracle], { input: JSON.stringify(cases), encoding: "utf8", maxBuffer: 1 << 26 }); expect(result.status, result.stderr).toBe(0); return JSON.parse(result.stdout); };
const fixtures = JSON.parse(readFileSync(new URL("./🧫️fixtures/retained-credit.json", import.meta.url), "utf8")) as { credit: CreditCase[]; merge: MergeCase[] };
const validator = (name: string) => new Ajv({ strict: true }).compile({ ...schema, $ref: `#/definitions/${name}` });

const sqlite = (row: CreditCase): number => {
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE unit(idx INTEGER, key TEXT); CREATE TABLE file(idx INTEGER, path TEXT, size INTEGER, modified TEXT); CREATE TABLE observed(path TEXT, size INTEGER, modified TEXT); CREATE TABLE charge(key TEXT, bytes INTEGER)");
    (row.attempt?.units ?? []).forEach((unit, index) => { db.run("INSERT INTO unit VALUES (?,?)", [index, unit.key]); for (const file of unit.files) db.run("INSERT INTO file VALUES (?,?,?,?)", [index, file.path, file.size, file.modifiedNs]); });
    for (const [path, seen] of Object.entries(row.observed)) db.run("INSERT INTO observed VALUES (?,?,?)", [path, seen.size, seen.modifiedNs]);
    for (const charge of row.charges) db.run("INSERT INTO charge VALUES (?,?)", [charge.key, charge.bytes]);
    const answer = db.query(`
      WITH ck AS (SELECT key, MIN(bytes) AS b, COUNT(*) AS n FROM charge GROUP BY key),
      uk AS (SELECT key, COUNT(*) AS n, MIN(idx) AS idx FROM unit GROUP BY key),
      fp AS (SELECT path, COUNT(*) AS n FROM file GROUP BY path),
      good AS (SELECT u.idx FROM unit u WHERE EXISTS (SELECT 1 FROM file f WHERE f.idx = u.idx)
        AND NOT EXISTS (SELECT 1 FROM file f JOIN fp ON fp.path = f.path LEFT JOIN observed o ON o.path = f.path AND o.size = f.size AND o.modified = f.modified WHERE f.idx = u.idx AND (o.path IS NULL OR fp.n <> 1)))
      SELECT COALESCE(SUM(MIN(ck.b, (SELECT SUM(f.size) FROM file f WHERE f.idx = uk.idx))), 0) AS total
      FROM ck JOIN uk ON uk.key = ck.key
      WHERE ck.n = 1 AND uk.n = 1 AND uk.idx IN (SELECT idx FROM good)
        AND $cl <> '' AND $cs <> '' AND $ct <> '' AND $al = $cl AND $as = $cs AND $at = $ct`).get({ $cl: row.current.lane, $cs: row.current.source, $ct: row.current.toolchain, $al: row.attempt?.lane ?? null, $as: row.attempt?.source ?? null, $at: row.attempt?.toolchain ?? null }) as { total: number };
    return answer.total;
  } finally { db.close(); }
};

test("a retained unit earns credit only under an exact witness, and the Python model and SQLite agree", () => {
  const valid = validator("RetainedCreditCase");
  const independent = python(fixtures.credit.map((row) => ({ kind: "retained", ...row }))) as number[];
  fixtures.credit.forEach((row, index) => {
    expect(valid(row), row.name).toBe(true);
    const observe = (path: string): RetainedObservationV1 => row.observed[path];
    const result = retainedCreditBytesV1(row.current, row.attempt ?? undefined, row.charges, observe);
    expect(result, row.name).toBe(row.expectedBytes);
    expect(independent[index], row.name).toBe(row.expectedBytes);
    expect(sqlite(row), row.name).toBe(row.expectedBytes);
  });
  expect(fixtures.credit.filter((row) => row.expectedBytes === 0).length).toBeGreaterThanOrEqual(6);
});

test("the witness of earlier attempts merges only under one context, and the Python model agrees", () => {
  const valid = validator("RetainedMergeCase");
  const independent = python(fixtures.merge.map((row) => ({ kind: "merge", ...row })));
  fixtures.merge.forEach((row, index) => {
    expect(valid(row), row.name).toBe(true);
    expect(JSON.parse(JSON.stringify(mergeRetainedAttemptV1(row.prior ?? undefined, row.next))), row.name).toEqual(row.expected);
    expect(independent[index], row.name).toEqual(row.expected);
  });
});

test("real output files are witnessed by size and modification time, and any change ends the credit", () => {
  const root = mkdtempSync(join(tmpdir(), "o26-retained-"));
  try {
    writeFileSync(join(root, "liba-1.rlib"), Buffer.alloc(4096, 1));
    writeFileSync(join(root, "liba-1.rmeta"), Buffer.alloc(512, 2));
    symlinkSync(join(root, "liba-1.rlib"), join(root, "link"));
    const unit = retainedUnitOfV1("a@a|wasm32-wasip2|release|lib", root, ["liba-1.rlib", "liba-1.rmeta"])!;
    expect(unit.files.map((row) => row.size)).toEqual([4096, 512]);
    expect(retainedUnitOfV1("a", root, ["liba-1.rlib", "missing"])).toBeUndefined();
    expect(retainedUnitOfV1("a", root, ["link"])).toBeUndefined();
    expect(retainedUnitOfV1("a", root, [])).toBeUndefined();
    const current = { lane: root, source: "snap", toolchain: "tc" }, attempt = { ...current, units: [unit] }, charges = [{ key: unit.key, bytes: 10_000 }];
    const credit = () => retainedCreditBytesV1(current, attempt, charges, observeRetainedFileV1);
    expect(credit()).toBe(4608);
    appendFileSync(join(root, "liba-1.rmeta"), "x");
    expect(credit()).toBe(0);
    rmSync(join(root, "liba-1.rmeta"));
    writeFileSync(join(root, "liba-1.rmeta"), Buffer.alloc(512, 2));
    expect(credit()).toBe(0);
    const again = retainedUnitOfV1(unit.key, root, ["liba-1.rlib", "liba-1.rmeta"])!, stable = { ...current, units: [again] };
    expect(retainedCreditBytesV1(current, stable, charges, observeRetainedFileV1)).toBe(4608);
    utimesSync(join(root, "liba-1.rlib"), new Date(1_000), new Date(1_000));
    expect(retainedCreditBytesV1(current, stable, charges, observeRetainedFileV1)).toBe(0);
    const settled = retainedUnitOfV1(unit.key, root, ["liba-1.rlib"])!;
    truncateSync(join(root, "liba-1.rlib"), 100);
    expect(retainedCreditBytesV1(current, { ...current, units: [settled] }, charges, observeRetainedFileV1)).toBe(0);
    rmSync(join(root, "liba-1.rlib"));
    expect(retainedCreditBytesV1(current, { ...current, units: [settled] }, charges, observeRetainedFileV1)).toBe(0);
  } finally { rmSync(root, { recursive: true, force: true }); }
});
