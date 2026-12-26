import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import schema from "../🧬️schema/🔣️.json";
import cad from "../../../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import empty from "./🧫️fixtures/🫙️empty.json";

const reference = (path: string) => JSON.parse(readFileSync(resolve(process.cwd(), "🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference", path), "utf8"));
const stdio = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets";
const read = (path: string) => JSON.parse(readFileSync(resolve(process.cwd(), stdio, path), "utf8"));

test("spatial typed wire obeys the model and topology schemas and preserves references", () => {
  const validator = new Ajv({ strict: false }).addSchema([
    read("🏛️model/🧬️schema/🔣️.json"),
    read("🧊️brep/🧬️schema/🔣️.json"),
    read("🧊️brep/🧬️schema/📸️snapshot/🔣️.json"),
    read("🧊️brep/🧬️schema/💡️inferences/🔣️.json"),
    read("🖊️drawing/🧬️schema/🔣️.json"),
    read("🖊️drawing/🧬️schema/📸️snapshot/🔣️.json"),
    reference("🔣️.json"),
    reference("🪆️child/🧬️schema/🔣️.json"),
    cad,
  ]);
  expect(validator.validate(schema, fixture)).toBe(true);
  expect(validator.validate(schema, empty)).toBe(true);
  const db = new Database(":memory:");
  try {
    const sql = "SELECT json_extract(m.value,'$.id') AS pane, json_extract(m.value,'$.childId') AS model, json_extract(e.value,'$.id') AS object, json_extract(b.value,'$.childId') AS topology FROM json_each(?1,'$.models') m JOIN json_each(m.value,'$.semioModel.elements') e JOIN json_each(?1,'$.breps') b ON json_extract(e.value,'$.geometry.brepId')=json_extract(b.value,'$.childId')";
    expect(db.query(sql).all(JSON.stringify(fixture))).toEqual([{ pane: "spatial.shape", model: "shape-original", object: "object-a", topology: "topology-a" }]);
    expect(db.query("SELECT (SELECT count(*) FROM json_each(?1,'$.models')) + (SELECT count(*) FROM json_each(?1,'$.breps')) AS members").get(JSON.stringify(empty))).toEqual({ members: 0 });
    const missing = structuredClone(fixture); missing.breps[0]!.childId = "missing";
    expect(db.query(sql).all(JSON.stringify(missing))).toEqual([]);
  } finally { db.close(); }
});

test("SQLite resolves the neutral spatial member and primitive membership cases", () => {
  const cases = JSON.parse(readFileSync(new URL("./🧫️fixtures/🧭️.json", import.meta.url), "utf8"));
  const db = new Database(":memory:");
  try {
    const verdict = db.query(
      "SELECT (SELECT count(*) = count(DISTINCT value) FROM json_each(?1))" +
      " AND (SELECT count(*) = count(DISTINCT value) FROM json_each(?2))" +
      " AND EXISTS (SELECT 1 FROM json_each(?2) WHERE value = ?3)" +
      " AND (?4 IS NULL OR EXISTS (SELECT 1 FROM json_each(?5) WHERE value = ?4)) AS valid"
    );
    for (const row of cases.cases) {
      const prefix = "x".repeat(cases.sharedPrefixBytes);
      const models = row.models.map((id: string) => prefix + id);
      const breps = row.breps.map((id: string) => prefix + id);
      const wanted = row.primitive ? models[0].replace(/-model$/, "") + "-topology" : prefix + row.geometry;
      expect(verdict.get(JSON.stringify(models), JSON.stringify(breps), wanted, row.primitive ? prefix + row.primitive : null, JSON.stringify([prefix + "vertex-a"]))).toEqual({ valid: Number(row.accepted) });
    }
  } finally { db.close(); }
});

test("SQLite derives the typed spatial archive roster in model then topology order", () => {
  const db = new Database(":memory:");
  try {
    expect(db.query(
      "SELECT row_number() OVER (ORDER BY lane, position) - 1 AS ordinal, identity, subset " +
      "FROM (SELECT 0 AS lane, key AS position, json_extract(value,'$.childId') AS identity, 'model' AS subset FROM json_each(?1,'$.models') " +
      "UNION ALL SELECT 1, key, json_extract(value,'$.childId'), 'brep' FROM json_each(?1,'$.breps'))"
    ).all(JSON.stringify(fixture))).toEqual([
      { ordinal: 0, identity: "shape-original", subset: "model" },
      { ordinal: 1, identity: "topology-a", subset: "brep" },
    ]);
  } finally { db.close(); }
});
