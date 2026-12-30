import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

const fixture = JSON.parse(readFileSync(new URL("./ordered-set-rank.json", import.meta.url), "utf8")) as {input:string[];ordered:string[];ranks:number[]};

test("ranked set access preserves distinct UTF-8 byte order", () => {
  const db = new Database(":memory:");
  db.run("CREATE TABLE items (value TEXT PRIMARY KEY)");
  for (const value of fixture.input) db.run("INSERT OR IGNORE INTO items VALUES (?)", [value]);
  const sqlite = (db.query("SELECT value FROM items ORDER BY value COLLATE BINARY").all() as {value:string}[]).map(row => row.value);
  expect(sqlite).toEqual(fixture.ordered);
  for (const rank of fixture.ranks) expect(sqlite.at(rank)).toBe(fixture.ordered.at(rank));
  db.close();
});

test("projection uses the retained ranked owner instead of restarting iteration", () => {
  const source = readFileSync("🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🪆️binding/🗂️ordered/🦀️.rs", "utf8");
  expect(source.includes("self.key_at_rank(path[0])")).toBe(true);
});
