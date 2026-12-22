/** 🪜️ Contract: before it refuses, the gate retires the stale component runs no live owner and no current generation holds, grows the image while the host has room, and only then refuses, saying what it tried.
 * @see ../🧬️schema/🔣️.json */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdirSync, mkdtempSync, readdirSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { hostname, tmpdir } from "node:os";
import { join } from "node:path";
import { admitPassStorageV1, NativeBuildStorageShortfallV1 } from "../🟦️.ts";
import { retireStaleRunsV1, staleRunActionsV1 } from "../🧹️stale-runs/🟦️.ts";
import { writeRunOwnerV1 } from "../../🏃️run-owner/🟦️.ts";
import fixtures from "./🧫️fixtures/reclaim-ladder.json" with { type: "json" };

const MiB = 1024 ** 2;

for (const row of fixtures.ladder) {
  test(`ladder: ${row.name}`, async () => {
    using db = new Database(":memory:");
    let headroom = row.headroomMiB * MiB, retires = 0, grows = 0;
    const attempt = admitPassStorageV1({
      pass: "prototype-00-lean", predictedBytes: row.predictedMiB * MiB, measured: true, reserveBytes: row.reserveMiB * MiB,
      headroom: () => headroom, running: () => [], settled: () => [], check: () => {}, log: () => {}, now: () => 0, sleep: async () => {},
      retire: async () => { retires++; headroom += row.retiredMiB * MiB; return { runs: row.retiredRuns, freedBytes: row.retiredMiB * MiB }; },
      grow: async () => { grows++; headroom += row.grownMiB * MiB; return { grownBytes: row.grownMiB * MiB, detail: row.growDetail }; },
    });
    const reference = db.query("SELECT ?1 + ?2 + ?3 >= ?4 + ?5 AS admitted").get(row.headroomMiB, row.retiredMiB, row.grownMiB, row.predictedMiB, row.reserveMiB) as { admitted: number };
    expect(Number(row.admitted)).toBe(reference.admitted);
    if (row.admitted) expect((await attempt).admitted).toBe(true);
    else {
      const failure = await attempt.then(() => undefined, (error: unknown) => error);
      expect(failure).toBeInstanceOf(NativeBuildStorageShortfallV1);
      for (const text of row.tried) expect((failure as Error).message).toContain(text);
      expect((failure as Error).message).toContain(" / Speicher des Native-Builds abgelehnt");
    }
    expect(retires).toBe(row.headroomMiB >= row.predictedMiB + row.reserveMiB ? 0 : 1);
    expect(grows).toBe(row.grows);
  });
}

test("without a retire or grow port the refusal says no growth is available", async () => {
  const failure = await admitPassStorageV1({ pass: "p", predictedBytes: 10 * MiB, measured: true, reserveBytes: 0, headroom: () => 0, running: () => [], settled: () => [], check: () => {}, log: () => {}, now: () => 0, sleep: async () => {} }).then(() => undefined, (error: unknown) => error);
  expect((failure as Error).message).toContain("no image growth is available for this mount");
  expect((failure as Error).message).toContain("für diesen Mount ist kein Image-Wachstum verfügbar");
});

test("a failing grow port is reported as refused with its reason and cancellation still wins", async () => {
  const base = { pass: "p", predictedBytes: 10 * MiB, measured: true, reserveBytes: 0, headroom: () => 0, running: () => [], settled: () => [], log: () => {}, now: () => 0, sleep: async () => {}, grow: async () => { throw Error("image busy"); } };
  const failure = await admitPassStorageV1({ ...base, check: () => {} }).then(() => undefined, (error: unknown) => error);
  expect((failure as Error).message).toContain("growing the image was refused (image busy)");
  await expect(admitPassStorageV1({ ...base, check: () => { throw Error("cancelled"); } })).rejects.toThrow("cancelled");
});

for (const row of fixtures.runs) {
  test(`stale runs: ${row.name}`, () => {
    const actions = staleRunActionsV1([{ name: row.run, ageMs: row.ageMs, state: row.state as "live" | "settled" | "unknown" }], new Set(row.current === true ? [row.run] : []));
    expect(actions.map((entry) => entry.action)[0] ?? null).toBe(row.action);
  });
}

test("the neutral owner-state cases agree with independent SQLite retirement policy", () => {
  using db = new Database(":memory:");
  const query = db.query("select case when ?1='settled' and ?2>=600000 and ?3=0 and length(?4)=7 and substr(?4,1,1)='w' and substr(?4,2) not glob '*[^A-Za-z0-9]*' then 'trim' else null end action");
  for (const row of fixtures.runs) expect((query.get(row.state,row.ageMs,row.current===true?1:0,row.run) as {action:string|null}).action).toBe(row.action);
});

test("retiring preserves unknown runs, trims the dead one to its report and leaves live, current and young runs", async () => {
  const root = mkdtempSync(join(tmpdir(), "semio-stale-runs-")), now = Date.now(), old = new Date(now - 3_600_000);
  try {
    const make = (name: string, owner: "none" | "live" | "ended" | "foreign") => {
      const path = join(root, name);
      for (const folder of ["w", "l", "r"]) { mkdirSync(join(path, folder), { recursive: true }); writeFileSync(join(path, folder, "x"), "x".repeat(4096)); }
      if (owner === "live") writeRunOwnerV1(path);
      if (owner === "foreign") writeFileSync(join(path, "owner.json"), JSON.stringify({ version: 1, pid: 1, startMs: 0, host: "other-host" }));
      if (owner === "ended") writeFileSync(join(path, "owner.json"), JSON.stringify({ version: 1, pid: 1, startMs: 0, host: hostname(), endedMs: 1 }));
      return path;
    };
    const stale = make("wStale1", "none"), live = make("wLive01", "live"), current = make("wCurr01", "none"), ended = make("wEnded1", "ended"), young = make("wYoung1", "none"), foreign = make("wForeig", "foreign");
    for (const path of [stale, current, ended, live, foreign]) for (const target of [path, ...["w", "l", "r", "owner.json"].map((entry) => join(path, entry)), ...["w", "l", "r"].map((entry) => join(path, entry, "x"))]) { try { utimesSync(target, old, old); } catch { continue; } }
    const outcome = await retireStaleRunsV1(root, ["wCurr01"], now);
    expect(readdirSync(root).sort()).toEqual(["wCurr01", "wEnded1", "wForeig", "wLive01", "wStale1", "wYoung1"]);
    expect(readdirSync(stale).sort()).toEqual(["l", "r", "w"]);
    expect(readdirSync(foreign).sort()).toEqual(["l", "owner.json", "r", "w"]);
    expect(readdirSync(ended).sort()).toEqual(["owner.json", "r"]);
    expect(readdirSync(live).sort()).toEqual(["l", "owner.json", "r", "w"]);
    expect(readdirSync(current).sort()).toEqual(["l", "r", "w"]);
    expect(readdirSync(young).sort()).toEqual(["l", "r", "w"]);
    expect(outcome.runs).toBe(1);
    expect(outcome.freedBytes).toBeGreaterThan(0);
    await expect(retireStaleRunsV1(join(root, "absent"), [], now)).resolves.toEqual({ runs: 0, freedBytes: 0 });
    await expect(retireStaleRunsV1(root, [], now, AbortSignal.abort(Error("cancelled")))).rejects.toThrow("cancelled");
  } finally { rmSync(root, { recursive: true, force: true }); }
});
