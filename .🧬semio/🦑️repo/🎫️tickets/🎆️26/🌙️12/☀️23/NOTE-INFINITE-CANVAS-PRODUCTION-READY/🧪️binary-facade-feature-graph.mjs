/** 🧬️ Check rooted package and feature expectations for a Cargo capture plan. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

const readFixture = (path) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const contract = readFixture("./🧫️binary-facade-feature-graph.json");
const validate = new Ajv().compile(readFixture("./🧬️binary-facade-feature-graph.schema.json"));
assert.ok(validate(contract), JSON.stringify(validate.errors));

const [capturePath, scenarioName] = process.argv.slice(2);
const scenario = contract.cases.find(({ name }) => name === scenarioName);
assert.ok(capturePath && scenario, "Provide one Cargo capture path and a known graph scenario.");
const capture = JSON.parse(readFileSync(capturePath, "utf8"));
assert.equal(capture.schema, "semio.cargo.capture/v1");
const { roots, units } = capture.graph;
const byId = new Map(units.map((unit) => [unit.id, unit]));
assert.equal(byId.size, units.length, "Duplicate planned unit ID");
assert.ok(roots.length && roots.every((id) => byId.get(id)?.packageName === scenario.root), "Wrong Cargo plan root");
const edges = units.flatMap(({ id, dependencies }) => dependencies.map(({ unit }) => [id, unit]));
assert.ok(edges.every(([, target]) => byId.has(target)), "Missing planned dependency");

const database = new Database(":memory:", { strict: true });
try {
  const reachable = database.query(`
    WITH RECURSIVE edges AS (
      SELECT json_extract(value, '$[0]') AS source, json_extract(value, '$[1]') AS target
      FROM json_each($edges)
    ), closure(id) AS (
      SELECT value FROM json_each($roots)
      UNION
      SELECT edges.target FROM edges JOIN closure ON edges.source = closure.id
    )
    SELECT id FROM closure ORDER BY id
  `).all({ roots: JSON.stringify(roots), edges: JSON.stringify(edges) });
  const selected = reachable.map(({ id }) => byId.get(id));
  const packages = new Set(selected.map(({ packageName }) => packageName));
  const problems = [];
  for (const required of scenario.requires) if (!packages.has(required)) problems.push(`Missing ${required}`);
  for (const excluded of scenario.excludes) if (packages.has(excluded)) problems.push(`Unexpected ${excluded}`);
  const registration = selected.some(({ packageName, features }) => packageName === contract.facade && features.includes(contract.feature));
  if (registration !== scenario.registration) problems.push(`Expected registration feature to be ${scenario.registration ? "enabled" : "disabled"}`);
  assert.equal(problems.join("\n"), "", "Binary facade feature graph contract");
  console.log(`Graph scenario ${scenarioName} passed with ${selected.length} rooted units`);
} finally {
  database.close();
}
