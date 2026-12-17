import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import cases from "./🧫️fixtures/platform-projection.json" with { type: "json" };
import policy from "../🔣️policy.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import existing from "./🧫️fixtures/existing-partitions.json" with { type: "json" };

test("authored platform projections agree with an independent SQLite ledger", () => {
 const validate = new Ajv({ strict: false }).compile(schema);
 expect(validate(policy), JSON.stringify(validate.errors)).toBe(true);
 const db = new Database(":memory:");
 try {
  db.run("create table partitions (id text primary key, bytes integer not null)");
  for (const [id, row] of Object.entries(policy.partitions)) db.run("insert into partitions values (?, ?)", [id, row.capacityBytes]);
  const baseline = db.query("select count(*) as count, sum(bytes) as bytes from partitions where id != 'darwinCompilerParent'").get() as { count: number; bytes: number };
  for (const row of cases) {
   const actual = db.query("select count(*) as count, sum(bytes) as bytes from partitions where id != 'darwinCompilerParent' or ? = 'macos'").get(row.platform) as { count: number; bytes: number };
   expect(actual.count, row.platform).toBe(row.partitionCount);
   expect(actual.bytes - baseline.bytes, row.platform).toBe(row.extraBytes);
   expect(policy.maximumBytes - policy.maximumControlBytes - actual.bytes, row.platform).toBeGreaterThanOrEqual(0);
  }
  const rust = readFileSync(new URL("../🦀️.rs", import.meta.url), "utf8");
  expect(rust).toContain("partition_applies(id, platform)");
  expect(rust).toContain("partition_applies(id, std::env::consts::OS)");
  expect(rust).toContain("partition_directories_for_platform(std::env::consts::OS)");
 } finally { db.close(); }
});

test("opposing observed capacity changes retain both rows", () => {
 const db = new Database(":memory:");
 try {
  db.run("create table partitions (id text primary key, bytes integer not null)");
  for (const [id, row] of Object.entries(existing.policy.partitions)) db.run("insert into partitions values (?, ?)", [id, row.capacityBytes]);
  const before = db.query("select sum(bytes) as bytes from partitions").get() as { bytes: number };
  for (const [id, bytes] of Object.entries(existing.observed)) db.run("update partitions set bytes = ? where id = ?", [bytes, id]);
  const after = db.query("select sum(bytes) as bytes from partitions").get() as { bytes: number };
  expect(after.bytes).toBe(before.bytes);
  expect(after.bytes).toBe(existing.expected.partitionBytes);
  for (const [id, bytes] of Object.entries(existing.expected.capacities)) expect((db.query("select bytes from partitions where id = ?").get(id) as { bytes: number }).bytes).toBe(bytes);
 } finally { db.close(); }
});
