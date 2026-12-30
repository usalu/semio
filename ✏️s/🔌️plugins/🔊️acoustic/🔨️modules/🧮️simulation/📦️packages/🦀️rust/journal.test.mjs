import test from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
const Ajv = createRequire(import.meta.url)("ajv");
const schema = JSON.parse(readFileSync(new URL("./journal.schema.json",import.meta.url)));
const fixture = JSON.parse(readFileSync(new URL("./journal.fixture.json",import.meta.url)));
test("shared fixture commands and events follow the independent schema", () => {
  const ajv = new Ajv();
  const sceneSchema = JSON.parse(readFileSync(new URL("../../../../🎛️apps/acoustic/scene.schema.json",import.meta.url)));
  ajv.addSchema(sceneSchema, "scene.schema.json");
  const valid = ajv.compile(schema);
  assert.equal(ajv.getSchema("scene.schema.json")(fixture.initialScene),true);
  let revision = fixture.initialRevision;
  for (const {command,event} of fixture.steps) {
    assert.equal(valid(command),true,JSON.stringify(valid.errors));
    assert.equal(valid(event),true,JSON.stringify(valid.errors));
    assert.equal(command.expectedRevision,revision);
    assert.equal(event.revision,revision+1);
    assert.deepEqual(event.change,command.change);
    revision = event.revision;
  }
  assert.equal(revision,fixture.expected.revision);
  assert.equal(valid({revision:1,change:{type:"setAbsorption",boundary:"left",coefficients:[2,0,0,0,0,0]}}),false);
  assert.equal(valid({revision:1,change:{type:"removeSource",id:"",extra:true}}),false);
});
