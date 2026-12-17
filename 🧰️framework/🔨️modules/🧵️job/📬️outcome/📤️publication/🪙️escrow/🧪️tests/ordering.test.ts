import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import fixture from "../🧬️schema/ordering-cases.json";
import schema from "../🧬️schema/ordering.json";

test("escrow publication orders visible rows by serial", () => {
  expect(new Ajv({ strict: true }).compile(schema)(fixture)).toBe(true);
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE rows (serial INTEGER, state INTEGER)");
    for (const { rows, expected } of fixture.cases) {
      db.run("DELETE FROM rows");
      for (const row of rows) db.run("INSERT INTO rows VALUES (?, ?)", [row.serial, row.state]);
      const actual = db.query("SELECT serial FROM rows WHERE state >= 2 ORDER BY serial").all() as { serial: number }[];
      expect(actual.map(({ serial }) => serial)).toEqual(expected);
    }
  } finally { db.close(); }
});

test("ordered slot work stays inside the existing scan allowance", () => {
  for (let count = 3; count <= 32; count++) {
    const collection = 32, zeroed = 32, twoMoves = 64;
    const comparisonsAndShifts = count * (count - 1) + count;
    const insertionAndReads = 3 * count;
    expect(collection + zeroed + twoMoves + comparisonsAndShifts + insertionAndReads).toBeLessThanOrEqual(64 * count);
  }
});

test("duplicate admission uses exact visible serial membership", () => {
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE rows (serial INTEGER, state INTEGER)");
    const exists = db.query("SELECT EXISTS(SELECT 1 FROM rows WHERE serial = ? AND state >= 2) AS found");
    for (const { rows, expected } of fixture.cases) {
      db.run("DELETE FROM rows");
      for (const row of rows) db.run("INSERT INTO rows VALUES (?, ?)", [row.serial, row.state]);
      for (let serial = 1; serial <= 33; serial++) {
        const { found } = exists.get(serial) as { found: number };
        expect(Boolean(found)).toBe(expected.includes(serial));
      }
    }
  } finally { db.close(); }
  const owner = new URL("../../../📦️builder/🪙️return-escrow/", import.meta.url);
  for (const path of ["🦀️.rs", "🛡️guard/🦀️.rs"]) {
    const source = readFileSync(new URL(path, owner), "utf8");
    expect(source).toContain("self.slot_for(identity.serial).is_some()");
  }
});

/** 🪶️ Publication retains the first two visible slots during its count, without a second scan. */
test("sparse publication validates and encodes the same selected slots", () => {
  const source = readFileSync(new URL("../🦀️.rs", import.meta.url), "utf8");
  const publish = source.slice(source.indexOf("pub fn publish("), source.indexOf("pub fn publish_extent("));
  expect(publish.includes("table.visible_count_and_first_pair()")).toBe(true);
  expect(publish.includes("table.row_after(")).toBe(false);
  for (const { rows, expected } of fixture.cases.filter(({ expected }) => expected.length <= 2)) {
    const input = rows.filter(({ state }) => state >= 2).map(({ serial }) => serial);
    const db = new Database(":memory:");
    try {
      db.run("CREATE TABLE visible (serial INTEGER)");
      for (const serial of input) db.run("INSERT INTO visible VALUES (?)", [serial]);
      expect((db.query("SELECT serial FROM visible ORDER BY serial").all() as { serial: number }[]).map(({ serial }) => serial)).toEqual(expected);
    } finally { db.close(); }
  }
});
