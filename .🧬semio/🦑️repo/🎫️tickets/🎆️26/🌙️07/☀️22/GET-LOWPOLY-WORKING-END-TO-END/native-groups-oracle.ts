/** 🌳 Validates the shared native group import contract with an independent JSON schema. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020";

const file = "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/native-groups.json";
const value = JSON.parse(readFileSync(file, "utf8"));
const valid = new Ajv2020().compile({ type: "object", additionalProperties: false, required: ["objects", "innerMembers", "limit", "names", "invalidMember"], properties: { objects: { type: "integer", minimum: 65 }, innerMembers: { type: "integer", minimum: 1 }, limit: { type: "integer" }, names: { type: "array", minItems: 2, maxItems: 2, items: { type: "string", minLength: 1 } }, invalidMember: { type: "string", minLength: 1 } } });
assert(valid(value), JSON.stringify(valid.errors));
assert(value.innerMembers < value.objects && value.objects <= value.limit);
const objects = Array.from({ length: value.objects }, (_, i) => `object-${i}`);
const groups = new Map([["inner", objects.slice(0, value.innerMembers)], ["outer", ["inner", ...objects.slice(value.innerMembers)]]]);
const visit = (id: string): string[] => groups.has(id) ? groups.get(id)!.flatMap(visit) : [id];
assert.deepEqual(visit("outer"), objects);
assert(!objects.includes(value.invalidMember) && !groups.has(value.invalidMember));
console.log(`${value.objects} objects in two nested groups; ${value.limit + 1} exceeds the import limit`);
