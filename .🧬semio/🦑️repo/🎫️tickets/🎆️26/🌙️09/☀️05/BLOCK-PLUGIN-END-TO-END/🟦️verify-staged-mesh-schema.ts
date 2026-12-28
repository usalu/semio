import Ajv from "ajv";
import { readFileSync } from "node:fs";
const schema = JSON.parse(readFileSync("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🧊️mesh-reference/🧬️schema/🔣️.json", "utf8"));
const fixtures = JSON.parse(readFileSync("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🧊️mesh-reference/🧪️tests/🔣️stored-meshes.json", "utf8"));
const validate = new Ajv().compile(schema);
for (const row of fixtures) if (!validate({ name: row.name, payload: row.payload })) throw new Error("fixture schema");
if (validate({ name: "part.glb" }) || validate({ name: "part.glb", payload: "x", extra: true })) throw new Error("invalid command accepted");
console.log("AJV validated mesh input fixtures");
