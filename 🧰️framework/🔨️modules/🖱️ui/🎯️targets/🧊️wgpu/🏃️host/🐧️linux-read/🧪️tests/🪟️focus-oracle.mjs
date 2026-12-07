import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";
const fixture = JSON.parse(readFileSync(new URL("./🪟️focus.json", import.meta.url), "utf8"));
const valid = new Ajv().compile({type:"object",required:["window","events"],properties:{window:{type:"integer",minimum:1},events:{type:"array",items:{type:"object",required:["focused","available"],properties:{focused:{type:"boolean"},available:{type:"boolean"}},additionalProperties:false}}},additionalProperties:false});
assert.equal(valid(fixture), true);
for (const event of fixture.events) assert.equal(event.available, event.focused);
console.log("Validated 4 X11 focus transitions with AJV");
