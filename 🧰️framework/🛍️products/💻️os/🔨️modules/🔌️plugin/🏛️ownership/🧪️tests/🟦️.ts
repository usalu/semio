import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

test("occupied registry order follows its capacity and cursor", () => {
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE slots (slot INTEGER)");
    const fixture = readFileSync(new URL("../🧪️registry-order.csv", import.meta.url), "utf8");
    for (const row of fixture.trimEnd().split("\n")) {
      const [capacity, cursor, slots, expected] = row.split(",");
      db.run("DELETE FROM slots");
      for (const slot of slots.split(";").filter(Boolean)) db.run("INSERT INTO slots VALUES (?)", [Number(slot)]);
      const result = db.query("SELECT slot FROM slots ORDER BY (slot - ? + ?) % ?").all(Number(cursor) % Number(capacity), Number(capacity), Number(capacity)) as { slot: number }[];
      expect(result.map(({ slot }) => slot).join(";")).toBe(expected);
    }
  } finally { db.close(); }
});

test("small registry preserves full ring cursor order", () => {
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE slots (slot INTEGER)");
    const fixture = readFileSync(new URL("../🧪️registry-ring.csv", import.meta.url), "utf8");
    for (const row of fixture.trimEnd().split("\n")) {
      const [, cursor, slots, expected] = row.split(",");
      db.run("DELETE FROM slots");
      for (const slot of slots.split(";").filter(Boolean)) db.run("INSERT INTO slots VALUES (?)", [Number(slot)]);
      const result = db.query("SELECT slot FROM slots ORDER BY (slot - ? + 64) % 64").all(Number(cursor) % 64) as { slot: number }[];
      expect(result.map(({ slot }) => slot).join(";")).toBe(expected);
    }
  } finally { db.close(); }
});
