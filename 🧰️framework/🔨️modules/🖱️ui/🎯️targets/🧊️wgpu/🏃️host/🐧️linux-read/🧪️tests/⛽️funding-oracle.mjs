import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";
const value = JSON.parse(readFileSync(new URL("./⛽️funding.json", import.meta.url), "utf8"));
const schema = { type: "object", required: ["grant", "requestBytes", "replyBytes", "payloadBytes", "receivedCharge"], properties: Object.fromEntries(["grant", "requestBytes", "replyBytes", "payloadBytes", "receivedCharge"].map(key => [key, {type: "integer", minimum: 1}])), additionalProperties: false };
assert.equal(new Ajv().validate(schema, value), true);
assert.equal(value.receivedCharge, Buffer.alloc(value.replyBytes).length + Buffer.alloc(value.payloadBytes).length);
assert.equal(value.requestBytes % value.grant, 0);
console.log("Validated funding fixture with AJV and Node Buffer");
