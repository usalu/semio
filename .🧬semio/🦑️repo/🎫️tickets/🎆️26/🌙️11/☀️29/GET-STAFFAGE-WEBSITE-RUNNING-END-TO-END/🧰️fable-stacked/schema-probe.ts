/** 🧪️ Compiles the staffage schema with strict ajv and judges section objects with and without `angleDeg`: `bun schema-probe.ts`. */
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const schema = JSON.parse(readFileSync(new URL("../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🔣️.json", import.meta.url), "utf8"));
const ajv = new Ajv({ strict: true, allErrors: true });
ajv.addSchema(schema);
const label = { en: "A-A", de: "A-A" };
for (const name of ["ViewSection", "StandardViewSection"]) {
  const validate = ajv.compile({ $ref: `${schema.$id}#/$defs/${name}` });
  console.log(name, [{ plane: 1, label }, { plane: 1, angleDeg: 15, label }, { plane: 1, angleDeg: 90, label }, { plane: 1, angleDeg: -89.5, label, retained: "near" }].map((value) => validate(value)));
}
console.log("document", typeof ajv.compile({ $ref: `${schema.$id}#/$defs/AssetDocument` }));
