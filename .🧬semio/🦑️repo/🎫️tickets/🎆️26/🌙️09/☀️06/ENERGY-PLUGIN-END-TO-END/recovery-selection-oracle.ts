import {strict as assert} from "node:assert";
import Ajv2020 from "ajv/dist/2020";
const schema=await Bun.file(new URL("./recovery-selection.schema.json",import.meta.url)).json();
const path="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/recovery-selection.fixture.json";
const cases=await Bun.file(path).json(),validate=new Ajv2020().compile(schema);
for(const row of cases)assert.equal(validate(row.version),row.accepted,JSON.stringify(row));
console.log(`PASS ${cases.length} neutral version cases against independent JSON Schema`);
