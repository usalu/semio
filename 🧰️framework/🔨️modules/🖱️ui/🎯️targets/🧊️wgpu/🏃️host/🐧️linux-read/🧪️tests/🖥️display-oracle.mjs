import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";
const data = JSON.parse(readFileSync(new URL("./🖥️display.json", import.meta.url), "utf8"));
assert.equal(new Ajv().validate({type:"object",required:["abstractPrefix","prefixHex","unnamedAccepted"],properties:{abstractPrefix:{type:"string",minLength:1},prefixHex:{type:"string",pattern:"^[0-9a-f]+$"},unnamedAccepted:{const:false}},additionalProperties:false}, data), true);
assert.equal(Buffer.from(data.abstractPrefix).toString("hex"), data.prefixHex);
console.log("Validated X11 display-address fixture with AJV and Node Buffer");
