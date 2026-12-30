import assert from "node:assert/strict";
import Ajv from "ajv";
import manifest from "../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🧬️schema/🔣️.json" with { type: "json" };
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/📇️live-catalog/🧬️schema/🔣️.json" with { type: "json" };
import { parseScopedPluginRosterV1, scopedPluginRosterV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/📇️live-catalog/🟦️.ts";
import cases from "./scoped-roster-tags.cases.json" with { type: "json" };

const ajv = new Ajv({ strict: false }).addSchema(manifest);
const tagsAreValid = ajv.compile(manifest.$defs.PluginTags);
const rosterIsValid = ajv.compile(schema);
for (const row of cases) {
  const tags = Array.from({ length: row.count }, (_, index) => {
    const tag = "feature-" + ("duplicate" in row ? "0" : String(index));
    return tag.padEnd(row.width, "a");
  }).reverse();
  const entries = Array.from({ length: row.owners }, (_, i) => ({ pluginId: "plugin-" + i, tags }));
  const session = { variant: "s", plugins: entries.map(entry => ({ pluginId: entry.pluginId, dependencies: [] })) };
  assert.equal(tagsAreValid(tags), row.validTags, row.name);
  const project = () => scopedPluginRosterV1({ session, profile: "prototype", projection: { entries } });
  if (!row.inTransport) assert.throws(project, /exceeds transport bound/u, row.name);
  else if (!row.validTags) assert.throws(project, /invalid scoped plugin roster|duplicate plugin metadata/u, row.name);
  else {
    const roster = project();
    assert(rosterIsValid(roster), JSON.stringify(rosterIsValid.errors));
    assert.deepEqual(roster.plugins[0]?.tags, tags.toSorted(), row.name);
    assert.deepEqual(parseScopedPluginRosterV1(roster), roster, row.name);
  }
}
console.log("Scoped roster tags matched the manifest contract, independent Ajv and aggregate transport cases");
