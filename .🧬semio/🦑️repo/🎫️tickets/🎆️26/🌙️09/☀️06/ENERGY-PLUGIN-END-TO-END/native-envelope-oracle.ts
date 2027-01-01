/** 🧾️ Compares native envelope routing examples against the authored Energy document schemas. */
import Ajv from "ajv";
import {strict as assert} from "node:assert";
import {energyModel} from "./acceptance/files.ts";
const model = await Bun.file(energyModel("tests", "fixtures", "bestest-600", "model.json")).json();
const cases = await Bun.file(energyModel("editor", "tests", "natural-file-law", "native-envelope.json")).json();
const path = ["schema", "snapshot"];
const ajv = new Ajv({strict: false});
for (const type of ["model", "portable-weather"]) {
  ajv.addSchema(await Bun.file(energyModel(...path, type, ".json")).json());
}
const reference = "🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference";
for (const path of ["🔣️.json", "📦️blob/🧬️schema/🔣️.json", "🔗️link/🧬️schema/🔣️.json"]) {
  ajv.addSchema(await Bun.file(`${reference}/${path}`).json());
}
const check = ajv.compile(await Bun.file(energyModel(...path, ".json")).json());
for (const row of cases) {
  const envelope: Record<string, unknown> = {
    schema: row.schema, model, referencedModel: null, weatherLink: null, portableWeather: null,
  };
  if (row.building) envelope.Building = {"Unrelated building": {}};
  for (const field of row.omit) delete envelope[field];
  assert.equal(check(envelope), row.valid, row.id + ": " + JSON.stringify(check.errors));
}
console.log(`${cases.length} native envelope schema cases passed`);
