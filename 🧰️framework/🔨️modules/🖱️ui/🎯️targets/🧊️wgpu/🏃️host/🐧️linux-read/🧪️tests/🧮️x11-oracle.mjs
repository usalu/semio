import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";
const fixture = JSON.parse(readFileSync(new URL("./🧮️x11-wire.json", import.meta.url), "utf8"));
const validate = new Ajv().compile({ type: "object", required: ["window", "selection", "target", "property", "incr", "convert", "read", "delete"], properties: { window: {type:"integer", minimum:1}, selection: {type:"integer", minimum:1}, target: {type:"integer", minimum:1}, property: {type:"integer", minimum:1}, incr: {type:"integer", minimum:1}, convert: {type:"string", pattern:"^[0-9a-f]{48}$"}, read: {type:"string", pattern:"^[0-9a-f]{48}$"}, delete: {type:"string", pattern:"^[0-9a-f]{24}$"} }, additionalProperties:false });
assert.equal(validate(fixture), true);
function request(opcode, words, values) { const result = Buffer.alloc(words * 4); result[0] = opcode; result.writeUInt16LE(words, 2); values.forEach((value, index) => result.writeUInt32LE(value, 4 + 4 * index)); return result.toString("hex"); }
assert.equal(request(24, 6, [fixture.window, fixture.selection, fixture.target, fixture.property, 0]), fixture.convert);
assert.equal(request(20, 6, [fixture.window, fixture.property, 0, 3, 7]), fixture.read);
assert.equal(request(19, 3, [fixture.window, fixture.property]), fixture.delete);
console.log("Validated three X11 wire requests with Node Buffer");
