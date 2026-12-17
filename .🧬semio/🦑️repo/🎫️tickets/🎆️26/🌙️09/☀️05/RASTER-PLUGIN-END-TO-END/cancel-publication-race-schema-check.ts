import assert from "node:assert/strict";
import Ajv2020 from "ajv/dist/2020.js";
const schema=await Bun.file(new URL("./cancel-publication-race.schema.json",import.meta.url)).json();
const fixture=await Bun.file(new URL("./cancel-publication-race.fixture.json",import.meta.url)).json();
const validate=new Ajv2020().compile(schema);
assert(validate(fixture));
for(const bad of [null,true,0,"false",{}])assert(!validate(bad));
console.log("schema fixture and five negative vectors pass");
