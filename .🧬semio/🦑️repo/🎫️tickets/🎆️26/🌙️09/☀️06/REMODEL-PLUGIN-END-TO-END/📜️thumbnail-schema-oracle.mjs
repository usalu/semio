import Ajv2020 from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
const root = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🖼️thumbnails/";
const schema = JSON.parse(readFileSync(root + "🔣️.json", "utf8"));
const cases = JSON.parse(readFileSync(root + "🧪️tests/🧫️fixtures/🔣️.json", "utf8")).cases;
const ajv = new Ajv2020({ $data: true });
const validate = ajv.compile(schema);
for (const test of cases) {
  const binding = { sourceContentId: "source", recipe: "rgba-box-png-v1", failure: null, blob: { contentId: "content", mime: "image/png", width: test.width, height: test.height, byteLength: test.bytes, leafCount: test.leaves } };
  if (validate(binding) !== test.valid) throw Error(test.name + ": " + JSON.stringify(validate.errors));
}
console.log(cases.length + " thumbnail manifest cases passed AJV");

const transitions = JSON.parse(readFileSync(root + "🧪️tests/🧫️fixtures/↔️binding.json", "utf8")).cases;
const current = ajv.compile({ type: "object", required: ["current"], properties: { current: { const: "source-a" } } });
const absent = ajv.compile({ type: "object", required: ["existing"], properties: { existing: { type: "null" } } });
const same = ajv.compile({ type: "object", required: ["existing", "candidate"], properties: { existing: { const: { $data: "1/candidate" } } } });
for (const test of transitions) {
  const actual = !current(test) ? "stale" : absent(test) ? "insert" : same(test) ? "unchanged" : "conflict";
  if (actual !== test.expected) throw Error(test.name + ": " + actual);
}
console.log(transitions.length + " binding identity cases passed AJV");

const blob = { contentId: "content-1", mime: "image/png", width: 1, height: 1, byteLength: 1, leafCount: 1 };
const base = { sourceContentId: "source-1", recipe: "rgba-box-png-v1" };
for (const [result, expected] of [[{ blob, failure: null }, true], [{ blob, failure: "encode-failed" }, false], [{ blob: null, failure: "encode-failed" }, true], [{ blob: null, failure: null }, false], [{ blob: null, failure: "invalid code" }, false]]) {
  if (validate({ ...base, ...result }) !== expected) throw Error("binding result mismatch: " + JSON.stringify(result));
}
console.log("5 binding status cases passed AJV");

const rows = JSON.parse(readFileSync("✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧪️tests/🧫️thumbnail-rows/🔣️.json", "utf8")).cases;
for (const test of rows) {
  const present = ajv.compile({ type: "array", contains: { const: test.key } })(test.initial);
  const refused = test.operation === "insert" ? present : !present;
  if (refused !== Boolean(test.refused)) throw Error(test.id + ": refusal");
  if (!refused) {
    const result = test.operation === "insert" ? [...test.initial, test.key].sort() : test.initial.filter(key => key !== test.key);
    if (JSON.stringify(result) !== JSON.stringify(test.expected)) throw Error(test.id + ": result");
  }
}
console.log(rows.length + " thumbnail row fixture cases passed AJV membership oracle");

const diffRoot = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const artifact = JSON.parse(readFileSync(diffRoot + "🔣️.json", "utf8"));
const diff = JSON.parse(readFileSync(diffRoot + "🔺️diff/🔣️.json", "utf8"));
const diffAjv = new Ajv2020({ strict: false, validateSchema: false, formats: { uint32: true } });
diffAjv.addSchema(artifact, "https://json.schemas.assets.semio-tech.com/s/remodel/remodeling/artifact.json");
const rowValidator = diffAjv.compile({ $ref: diff.$id + "#/$defs/RemodelingThumbnailBindingRow", $defs: diff.$defs, $id: diff.$id });
const rowEntry = { key: "8:source-argba-box-png-v1", binding: { sourceContentId: "source-a", recipe: "rgba-box-png-v1", blob: null, failure: "failed" } };
for (const row of [{row:"insert",entity:rowEntry},{row:"replace",entity:rowEntry},{row:"remove",key:rowEntry.key}]) if (!rowValidator(row)) throw Error(JSON.stringify(rowValidator.errors));
if (rowValidator({row:"insert",entity:{key:rowEntry.key}})) throw Error("missing binding accepted");
console.log("thumbnail diff row schema passed AJV");
