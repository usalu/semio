import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import test from "node:test";

const app = resolve("✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic");
const simulation = resolve("✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust");
const facets = resolve("🌎️hub/🧩️compositions/🔊️acoustic/🧩️component", "🧬️schema");
const read = (file) => JSON.parse(readFileSync(file, "utf8"));
const require = createRequire(import.meta.url);
const Ajv = require("ajv");
const ajv = new Ajv()
  .addSchema(read(resolve(app, "scene.schema.json")), "scene.schema.json")
  .addSchema(read(resolve(simulation, "journal.schema.json")), "journal.schema.json");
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
