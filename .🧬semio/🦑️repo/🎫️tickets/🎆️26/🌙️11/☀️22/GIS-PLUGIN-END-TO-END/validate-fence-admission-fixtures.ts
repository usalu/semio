import Ajv from "ajv";
import { readFileSync } from "node:fs";
const root = "🧰️framework/🔨️modules/🏃️process/🔒️leases/📦️namespace/🚧️fence";
const schema = JSON.parse(readFileSync(`${root}/🧬️schema/🔣️.json`, "utf8"));
const ajv = new Ajv({ strict: false });
for (const [definition, file] of [["AdmissionFixture", "native-admission.json"], ["GraphDocumentAdmissionFixture", "graph-document-admission.json"]]) {
  const validate = ajv.compile({ $schema: schema.$schema, definitions: schema.definitions, $ref: `#/definitions/${definition}` });
  if (!validate(JSON.parse(readFileSync(`${root}/🧪️tests/${file}`, "utf8")))) throw Error(JSON.stringify(validate.errors));
}
console.log("Both cross-runtime admission fixtures satisfy the closed schema.");
