import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import test from "node:test";

const app = resolve("✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic");
const simulation = resolve("✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust");
const facets = resolve("✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🚪️room", "🧬️schema");
const read = (file) => JSON.parse(readFileSync(file, "utf8"));
const require = createRequire(import.meta.url);
const Ajv = require("ajv");
const ajv = new Ajv()
  .addSchema(read(resolve(app, "scene.schema.json")))
  .addSchema(read(resolve(simulation, "journal.schema.json")));
const validate = (facet) => ajv.compile(read(resolve(facets, facet, "🔣️.json")));
const snapshot = validate("📸️snapshot");
const mutation = validate("🎮️mutation");
const diff = validate("🔀️diff");
const { applyRoomEvent } = await import(pathToFileURL(resolve(app, "room-domain.mjs")).href);
const fixture = read(resolve(simulation, "journal.fixture.json"));

test("the native codec schemas admit the shared room replay fixture", () => {
  let state = { revision: fixture.initialRevision, scene: fixture.initialScene };
  assert.equal(snapshot(state), true);
  const edits = [];
  for (const { command, event } of fixture.steps) {
    assert.equal(mutation(command), true);
    const after = applyRoomEvent(state, event);
    assert.equal(snapshot(after), true);
    edits.push({ before: state, after });
    state = after;
  }
  assert.equal(diff({ edits }), true);
  assert.equal(state.revision, fixture.expected.revision);
  assert.equal(diff({ edits: [{ before: edits[0].before }] }), false);
  assert.equal(snapshot({ ...state, revision: Number.MAX_SAFE_INTEGER + 1 }), false);
  assert.equal(mutation({ expected_revision: 0, change: fixture.steps[0].command.change }), false);
});


test("validates the named scene, journal, analysis and analysis-report schema documents", async () => {
  const declaration = readFileSync(resolve(facets, "..", "🗿️room-artifact.rs"), "utf8");
  const descriptors = new Map(
    Array.from(declaration.matchAll(/SchemaExport \{ id: "([^"]+)", leaves: facet\("", "", ([A-Z_]+)\) \}/g),
      ([, id, constant]) => [id, constant])
  );
  for (const id of ["scene", "journal", "analysis", "analysis-report"]) assert.ok(descriptors.has(id), id);
  const { simulate } = await import(pathToFileURL(resolve(app, "engine.mjs")).href);
  const analysis = simulate(fixture.initialScene);
  const { csvParse } = await import("d3-dsv");
  const csv = readFileSync(resolve(app, "analysis-report.fixture.csv"), "utf8");
  const rows = csvParse(csv, (row, _, columns) => Object.fromEntries(columns.map((name, index) => {
    const value = row[name];
    return [name, index < 2 || value === "broadband" ? value : value === "" ? null : Number(value)];
  })));
  assert.equal(rows.length, 28);
  const values = { scene: fixture.initialScene, journal: fixture.steps[0].command, analysis, "analysis-report": rows };
  for (const id of Object.keys(values)) {
    const constant = descriptors.get(id);
    const include = declaration.split("\n").find(line => line.startsWith("const " + constant + ":"));
    const [, relative] = include.match(/include_str!\("([^"]+)"\)/);
    const schema = read(resolve(facets, "..", relative));
    const registered = schema.$id ? ajv.getSchema(schema.$id) : undefined;
    const valid = registered ?? ajv.compile(schema);
    assert.ok(valid(values[id]), JSON.stringify(valid.errors));
    assert.equal(valid({invalid:true}), false, id);
  }
  assert.match(declaration, /\.schema_documents\(ScopeSchemaExports \{ scope: KIND, exports: ROOM_CONTRACTS \}\)/);
});
