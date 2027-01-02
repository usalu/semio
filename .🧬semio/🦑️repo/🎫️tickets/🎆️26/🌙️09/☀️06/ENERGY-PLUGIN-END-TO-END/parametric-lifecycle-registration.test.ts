import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import cases from "./parametric-lifecycle-registration.fixture.json";
import schema from "./parametric-lifecycle-registration.schema.json";

test("registration and terminal delivery have one exact owner", () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  const db = new Database(":memory:");
  try {
    const oracle = db.query(`select case
      when ?1 != ?2 then ?3
      when ?4 = 'register' and ?3 = 'new' then case when ?5 = 0 then 'refused' when ?6 = 1 then 'delivered' else 'registered' end
      when ?4 = 'complete' and ?3 = 'registered' then 'delivered'
      when ?4 = 'cancel' and ?3 = 'registered' then 'cancelled'
      else ?3 end as state`);
    for (const row of cases) {
      const keys = ["instance", "window", "revision", "queue", "round", "entry", "run", "generation"] as const;
      const bound = keys.map(key => row.bound[key]).join(":");
      const seen = keys.map(key => row.seen[key]).join(":");
      const result = oracle.get(bound, seen, row.state, row.event, Number(row.paid), Number(row.terminal));
      expect(result).toEqual({state: row.expected});
    }
  } finally { db.close(); }
});

test("staged native law parses as Rust", async () => {
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  try {
    const parsed = parser.parse(readFileSync(new URL("./parametric-lifecycle-registration-native.rs", import.meta.url), "utf8"));
    expect(parsed.rootNode.hasError()).toBe(false);
    parsed.delete();
  } finally { parser.delete(); }
});
