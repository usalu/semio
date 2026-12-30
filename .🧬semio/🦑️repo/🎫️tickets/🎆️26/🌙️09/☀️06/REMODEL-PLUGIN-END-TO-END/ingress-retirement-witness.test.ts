import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { readFileSync } from "node:fs";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🔌️extension-invocation-and-command-ingress";
const schema = JSON.parse(readFileSync(`${root}/🧾️retirement-schema.json`, "utf8"));
const vectors = readFileSync(`${root}/🧾️retirement-vectors.tsv`, "utf8").trim().split("\n");

test("retirement identity vectors agree with SQLite", () => {
  const valid = new Ajv({ strict: true }).compile(schema);
  const db = new Database(":memory:");
  try {
    for (const vector of vectors) {
      const [id, ...raw] = vector.split("\t");
      const [key, cursor, observedKey, observedCursor, empty, matches, closed, failed] = raw.map(Number);
      const row = { id, key, cursor, observedKey, observedCursor, empty: !!empty, matches: !!matches, closed: !!closed, failed: !!failed };
      expect(valid(row)).toBe(true);
      const actual = db.query("SELECT (? = ? AND ? = ?) AS matches, (? = ? AND ? = ? AND ? AND NOT ?) AS closed").get(key, observedKey, cursor, observedCursor, key, observedKey, cursor, observedCursor, empty, failed) as { matches: number; closed: number };
      expect(actual).toEqual({ matches, closed });
    }
  } finally { db.close(); }
});

test("production lane binds and checks the witness before close", () => {
  const source = readFileSync(`${root}/🦀️.rs`, "utf8");
  const park = source.slice(source.indexOf("pub fn park_retiring_command_ingress"), source.indexOf("pub fn close_command_ingress_step"));
  const step = source.slice(source.indexOf("fn retire_command_slot"), source.indexOf("pub fn retiring_command_ingress_is_free"));
  expect(park).toContain("RetirementWitness::new(key,command_ingress_owner_cursor(value))");
  expect(step.indexOf("witness.matches(&entry.key,&command_ingress_owner_cursor(owner))")).toBeLessThan(step.indexOf("retire_command_ingress(owner,cx)"));
  expect(step.indexOf("entry.state.is_none()")).toBeLessThan(step.indexOf("witness.observe_closed(true)"));
  expect(step).toContain("let had_owner=loan.state().is_some()");
  expect(step.indexOf("retire_command_ingress(owner,cx)?")).toBeLessThan(step.indexOf("witness.observe_closed(true)"));
});
