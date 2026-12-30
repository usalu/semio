/** 🧾️ Compares the launcher's actual nested release receipt selection with SQLite. */
import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const read = name => readFileSync(new URL(name, import.meta.url), "utf8");
const { reservation, runs } = JSON.parse(read("./layout-reservation-records.json"));
const source = read("./retry-layout-after-warden.mjs");
const from = source.indexOf("const followReservation = ");
const to = source.indexOf("\nconst start = ", from);
assert.ok(from >= 0 && to > from);
const make = new Function("assert", "receipt", "readFile", "join", "root", "stop", "delay", "waitForReceipt", source.slice(from, to) + "\nreturn followReservation;");
const terminal = () => ({ ...reservation, state: "failed" });
const rows = new Map([reservation, ...runs].map(row => [row.id, row]));
let log = "";
const proof = make(assert, async id => rows.get(id), async () => log, join, "/repo", {},
  () => { throw Error("Expected a complete fixture"); }, async id => rows.get(id));
const db = new Database(":memory:");
try {
  db.exec("CREATE TABLE run(id TEXT PRIMARY KEY, command TEXT NOT NULL)");
  for (const row of [reservation, ...runs]) db.query("INSERT INTO run VALUES (?, ?)").run(row.id, row.command);
  const expected = db.query("SELECT id FROM run WHERE command LIKE 'repo tools exec --light --language=en bun -- %' AND instr(command, 'stage-layout-catalog.ts publish-layout-release-component') > 0").get();
  log = [reservation, ...runs].map(row => `Run ${row.id}: output and log are kept on this machine`).join("\n");
  const child = await proof(reservation.id);
  assert.equal(child.id, expected.id);
  assert.equal(await child.result, 0);
  await assert.rejects(() => proof(runs[0].id), /AssertionError/u);
  rows.set(reservation.id, terminal());
  log = "";
  await assert.rejects(() => proof(reservation.id), /ended before admitting/u);
  console.log("The reservation, unrelated receipts and an unadmitted terminal run are excluded");
} finally { db.close(); }
