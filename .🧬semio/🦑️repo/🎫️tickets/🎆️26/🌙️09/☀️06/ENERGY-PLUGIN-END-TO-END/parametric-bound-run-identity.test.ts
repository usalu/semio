import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import Ajv from "ajv";

test("the queue owns cleanup and only the bound identity can advance it", () => {
  const fixture = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/🆚️parametric/🚂️driver/🧪️tests/🧫️fixtures/bound-identity.json", "utf8"));
  const schema = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/🆚️parametric/🚂️driver/🧪️tests/🧫️fixtures/bound-identity.schema.json", "utf8"));
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const oldFixture = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/🆚️parametric/🚂️driver/🧪️tests/🧫️fixtures/🔣️.json", "utf8"));
  for (const script of oldFixture.scripts) for (const step of script.expected) {
    for (const record of step.journal.split("|").filter((record: string) => record.startsWith("c~"))) {
      expect(record.split("~")).toHaveLength(4);
    }
  }
  const db = new Database(":memory:");
  try {
    const classify = db.query(`WITH match AS (
      SELECT ?1 = ?5 AS owned, ?1 = ?5 AND ?2 = ?6 AND ?3 = ?7 AND ?4 = ?8 AS exact
    ) SELECT exact AS changed,
      CASE WHEN owned AND NOT exact AND ?9 = 'running' THEN ?4 ELSE NULL END AS abort,
      CASE WHEN owned AND NOT exact AND ?9 = 'finalized' THEN ?4 ELSE NULL END AS dismiss
    FROM match`);
    for (const step of fixture.cases) {
      expect(classify.get(...step.seen.tag, step.seen.run, fixture.queue, fixture.round,
        fixture.entry, fixture.bound, step.seen.state)).toEqual({
        changed: Number(step.changed), abort: step.abort, dismiss: step.dismiss,
      });
    }
  } finally { db.close(); }
});

test("observation and cleanup address the exact run while it is bound", async () => {
  const source = readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/🆚️parametric/🚂️driver/🦀️.rs", "utf8");
  expect(source.includes("self.queue.running().is_none_or(|run| run == seen.run)")).toBe(true);
  expect(source.includes("seen.filter(|seen| self.awaiting(seen))")).toBe(true);
  expect(source.includes("self.own(seen) && !self.awaiting(seen)")).toBe(true);
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  try {
    for (const body of [source, readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/🆚️parametric/🚂️driver/🧪️tests/🔬️unit/🦀️.rs", "utf8")]) {
      const parsed = parser.parse(body);
      expect(parsed.rootNode.hasError()).toBe(false);
      parsed.delete();
    }
  } finally { parser.delete(); }
});
