import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { FleetPlacementFailedErrorV1, runPassesInJobSlotsV1 } from "../../🧵️job-slots/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { retainedBatchBytesV1, retainRunUnitsV1, storageGateV1, type RetainedLedgerV1 } from "../🟦️.ts";

const MiB = 1024 ** 2;
type Group = Readonly<{ name: string; units: number; unitKiB: number; earlier: boolean; run: "none" | "restored" | "compiled" }>;
type Case = Readonly<{ name: string; fate: "kept" | "removed" | "failed" | "superseded" | "restored-twice"; neededMiB: number; admitted: boolean }>;
const fixture = JSON.parse(readFileSync(new URL("./🧫️fixtures/ledger-before-admission.json", import.meta.url), "utf8")) as { headroomMiB: number; reserveMiB: number; context: { lane: string; source: string; toolchain: string }; groups: Group[]; cases: Case[] };
const lane = fixture.context.lane;
const units = fixture.groups.flatMap((group) => Array.from({ length: group.units }, (_, index) => ({ group, key: `${group.name}-${index}`, artifact: join(lane, `${group.name}-${index}`), path: join(lane, `${group.name}-${index}.rlib`), bytes: group.unitKiB * 1024 })));
const batch = { bytes: units.reduce((sum, unit) => sum + unit.bytes, 0), charges: units.map((unit) => ({ key: unit.key, bytes: unit.bytes })) };

/** 🧮️ The same requirement as SQLite derives it: the newest record of each output decides, a superseded key loses its earlier witness. */
function sqlite(row: Case): number {
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE unit(key TEXT PRIMARY KEY, bytes INTEGER, earlier INTEGER, disk INTEGER); CREATE TABLE record(seq INTEGER PRIMARY KEY, key TEXT, exit INTEGER, superseded INTEGER)");
    db.transaction(() => {
      for (const unit of units) {
        const built = unit.group.run !== "none", restored = unit.group.run === "restored";
        db.run("INSERT INTO unit VALUES (?,?,?,?)", [unit.key, unit.bytes, unit.group.earlier ? 1 : null, row.fate === "removed" && restored ? null : built ? 2 : unit.group.earlier ? 1 : null]);
        if (built) db.run("INSERT INTO record(key,exit,superseded) VALUES (?,0,?)", [unit.key, row.fate === "superseded" && restored ? 1 : 0]);
        if (restored && row.fate === "failed") db.run("INSERT INTO record(key,exit,superseded) VALUES (?,1,0)", [unit.key]);
        if (restored && row.fate === "restored-twice") db.run("INSERT INTO record(key,exit,superseded) VALUES (?,0,0)", [unit.key]);
      }
    })();
    const { credit } = db.query(`
      WITH newest AS (SELECT * FROM record WHERE seq IN (SELECT MAX(seq) FROM record GROUP BY key))
      SELECT COALESCE(SUM(u.bytes), 0) AS credit FROM unit u LEFT JOIN newest n ON n.key = u.key
      WHERE COALESCE(n.superseded, 0) = 0 AND u.disk = CASE WHEN n.exit = 0 THEN u.disk ELSE u.earlier END`).get() as { credit: number };
    return Math.ceil((batch.bytes - credit) / MiB) + fixture.reserveMiB;
  } finally { db.close(); }
}

/** 🎭️ Plays one run: an earlier attempt left its witness, the pass restores and compiles on a fleet slot, its final cannot be placed, and the job slots admit it again on the local one. */
async function play(row: Case, retain: boolean): Promise<Readonly<{ neededMiB: number; admitted: boolean }>> {
  const disk = new Map(units.filter((unit) => unit.group.earlier).map((unit) => [unit.path, "1"]));
  const sizes = new Map(units.map((unit) => [unit.path, unit.bytes]));
  const observe = (path: string) => disk.has(path) ? { size: sizes.get(path)!, modifiedNs: disk.get(path)! } : undefined;
  const list = (directory: string) => [...disk.keys()].filter((path) => dirname(path) === directory).map((path) => path.slice(directory.length + 1));
  const ledger: RetainedLedgerV1 = { attempt: { ...fixture.context, units: units.filter((unit) => unit.group.earlier).map((unit) => ({ key: unit.key, files: [{ path: unit.path, size: unit.bytes, modifiedNs: "1" }] })) } };
  const records: { key: string; artifact: string; exit: number }[] = [], superseded = new Set<object>();
  const admit = () => {
    if (retain) retainRunUnitsV1(ledger, fixture.context, records, superseded, list, observe);
    const net = retainedBatchBytesV1(batch, fixture.context, ledger.attempt, observe);
    const gate = storageGateV1({ headroomBytes: fixture.headroomMiB * MiB, reserveBytes: fixture.reserveMiB * MiB, predictedBytes: net.bytes, running: [] });
    return { neededMiB: Math.ceil(gate.neededBytes / MiB), admitted: gate.admitted };
  };
  const build = () => {
    for (const unit of units.filter((one) => one.group.run !== "none")) {
      disk.set(unit.path, "2");
      records.push({ key: unit.key, artifact: unit.artifact, exit: 0 });
    }
  };
  let release = (): void => undefined, first: ReturnType<typeof admit> | undefined, second: ReturnType<typeof admit> | undefined;
  const held = new Promise<void>((accept) => { release = accept; });
  await runPassesInJobSlotsV1([{ id: "holder", target: "wasm32-wasip2" }, { id: "final", target: "wasm32-wasip2" }], {
    jobs: 3, check: () => undefined,
    local: { maximum: 1, floorMegabytes: 0, peak: () => 1, sample: async () => ({ availableMegabytes: 100_000, ownedMegabytes: 0, pressure: "normal" }), pollMilliseconds: 1, progressMilliseconds: 0 },
    fleet: { maximum: 1, slots: async () => 1, footprintMegabytes: 1, floorMegabytes: 0, sample: async () => ({ availableMegabytes: 100_000, ownedMegabytes: 0, pressure: "normal" }), pollMilliseconds: 1, progressMilliseconds: 0 },
    run: async (pass, slot) => {
      if (pass.id === "holder") return held;
      if (slot === "fleet") {
        first = admit();
        build();
        release();
        throw new FleetPlacementFailedErrorV1("final: no worker took it");
      }
      if (row.fate === "restored-twice") { admit(); build(); }
      for (const unit of units) {
        if (unit.group.run !== "restored") continue;
        if (row.fate === "removed") disk.delete(unit.path);
        if (row.fate === "failed") { disk.set(unit.path, "3"); records.push({ key: unit.key, artifact: unit.artifact, exit: 1 }); }
        if (row.fate === "superseded") superseded.add(records.find((record) => record.key === unit.key)!);
      }
      second = admit();
      const witness = JSON.stringify(ledger.attempt);
      admit();
      expect(JSON.stringify(ledger.attempt), row.name).toBe(witness);
    },
  });
  expect(first?.admitted, row.name).toBe(true);
  return second!;
}

test("a requeued pass is admitted on what its run already built, SQLite agrees, and a lane that lacks room is still refused", async () => {
  expect(new Ajv({ strict: true }).validate({ ...schema, $ref: "#/definitions/RetainedRunFixture" }, fixture)).toBe(true);
  for (const row of fixture.cases) {
    const expected = { neededMiB: row.neededMiB, admitted: row.admitted };
    expect(sqlite(row), row.name).toBe(row.neededMiB);
    expect(await play(row, true), row.name).toEqual(expected);
  }
  expect((await play(fixture.cases[0]!, false)).admitted, "the ledger merged only when the driver ends refuses the real run").toBe(false);
});
