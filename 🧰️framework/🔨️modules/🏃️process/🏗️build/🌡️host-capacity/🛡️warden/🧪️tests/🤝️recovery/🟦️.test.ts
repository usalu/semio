import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { recoverHostWardenV1, stageHostWardenRecoveryV1 } from "../../🤝️recovery/🟦️.ts";
import cases from "./recovery.json" with { type: "json" };

test.each(cases)("explicit Warden handover $name", async row => {
  using db = new Database(":memory:");
  expect(Boolean(db.query<{ allow: number }, [number, number, number, number, number, number]>(
    "SELECT ?1 AND ?2 AND ?3 AND ?4 AND ?5 AND NOT ?6 AS allow",
  ).get(+row.fresh, +row.sameOwner, +row.sameSource, +row.ack, +row.armed, +row.moves)!.allow)).toBe(Boolean(row.signal));
  const owner = { pid: 70, start: "original start", code: "a".repeat(16) };
  const expected = "b".repeat(16), successor = { pid: 71, start: "candidate start", code: expected };
  let release = 0, cancelled = 0, wasArmed = false, now = 100;
  const outcome = await recoverHostWardenV1({ owner, code: expected, signal: new AbortController().signal }, {
    now: () => now,
    source: () => row.sameSource ? expected : "c".repeat(16),
    owner: () => {
      if (release) return row.ready ? { ...successor, mode: "enforce" as const } : undefined;
      return row.fresh ? { ...owner, start: row.sameOwner && !(row.moves && wasArmed) ? owner.start : "another owner", mode: "enforce" as const } : undefined;
    },
    stage: async (_request, signal) => {
      signal.addEventListener("abort", () => cancelled++);
      return {
        ...successor, code: row.ack ? expected : "c".repeat(16), alive: () => true,
        arm: async () => { wasArmed = row.armed; return row.armed; },
      };
    },
    release: identity => { expect(identity).toEqual(owner); release++; return true; },
    sleep: async () => { now += 1000; },
  });
  expect(outcome).toBe(row.result);
  expect(release).toBe(row.signal);
  if (outcome === "unready" || row.moves) expect(cancelled).toBe(1);
  if (release) expect(cancelled).toBe(0);
});

test("a synthetic successor proves both phases over the inherited private pipes", async () => {
  if (process.platform !== "darwin" && process.platform !== "linux") return;
  const base = process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir();
  await mkdir(base, { recursive: true });
  const dir = await mkdtemp(join(base, "pipe-")), stop = new AbortController();
  try {
    const script = fileURLToPath(new URL("./ack-fixture.mts", import.meta.url));
    const owner = { pid: 70, start: "fixture start", code: "a".repeat(16) }, code="b".repeat(16);
    const child = await stageHostWardenRecoveryV1({ owner, code, mode:"enforce" }, dir, AbortSignal.any([stop.signal, AbortSignal.timeout(2000)]), script);
    expect(child?.code).toBe(code);
    expect(child?.alive()).toBe(true);
    expect(await child?.arm()).toBe(true);
  } finally { stop.abort(); await rm(dir,{recursive:true,force:true}); }
});
