import { expect, test } from "bun:test";
import { retainedLockIsCurrent, verifyLockRunSequence } from "./bim-lock-resume";
import { Database } from "bun:sqlite";
import vectors from "./bim-lock-resume-vectors.json";

const parent = { startedAtMs: 100, finishedAtMs: 400 };
const rows = [
  { command: "resolve root/a/Cargo.toml", startedAtMs: 110, finishedAtMs: 150, state: "finished", exitCode: 0 },
  { command: "resolve root/b/Cargo.toml", startedAtMs: 151, finishedAtMs: 370, state: "failed", exitCode: 1 },
];

test("only terminal successes from the ordered resolver prefix are reusable", () => {
  const planned = ["a/Cargo.lock", "b/Cargo.lock", "c/Cargo.lock"];
  const resolved = verifyLockRunSequence(parent, planned, planned.slice(0, 2), rows, "resolve root/");
  expect(resolved.map(row => row.path)).toEqual(["a/Cargo.lock"]);
  expect(() => verifyLockRunSequence(parent, planned, planned.slice(0, 2), [...rows].reverse(), "resolve root/")).toThrow();
  expect(() => verifyLockRunSequence(parent, planned, planned.slice(1), rows, "resolve root/")).toThrow();
  expect(() => verifyLockRunSequence(parent, planned, planned.slice(0, 2), [rows[0]!], "resolve root/")).toThrow();
});

test("mtime and base-byte predicates agree with SQLite over the shared vectors", () => {
  const db = new Database(":memory:");
  try {
    const oracle = db.query("SELECT CASE WHEN ?1 > ?3 THEN 0 WHEN ?1 < ?2 THEN ?4 ELSE 1 END AS accepted");
    for (const { mtime, baseMatches, accepted } of vectors.cases) {
      expect(retainedLockIsCurrent(mtime, vectors.run, baseMatches)).toBe(accepted);
      expect(Boolean(oracle.get(mtime, vectors.run.startedAtMs, vectors.run.finishedAtMs, Number(baseMatches))?.accepted)).toBe(accepted);
    }
  } finally { db.close(); }
});
