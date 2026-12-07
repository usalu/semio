import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";
const data = JSON.parse(readFileSync(new URL("./🔒️custody.json", import.meta.url), "utf8"));
assert.equal(new Ajv().validate({type:"object",required:["workBefore","workClose","closedBefore","closedAfter"],properties:{workBefore:{const:0},workClose:{const:1},closedBefore:{const:false},closedAfter:{const:true}},additionalProperties:false}, data), true);
assert.equal(data.closedBefore, data.workBefore >= 1);
assert.equal(data.closedAfter, data.workClose >= 1);
console.log("Validated socket custody grants with AJV");
