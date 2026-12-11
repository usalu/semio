/** 🧪 Checks the exact publication gate against neutral acceptance cases. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";
import { verifyExactCurrentSources } from "./layout-exact-current-gate.mjs";
const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const fixture = JSON.parse(readFileSync(join(ticket, "layout-exact-current-cases.json"), "utf8"));
const validate = new Ajv().compile({ type: "object", required: ["cases"], properties: { cases: { type: "array", minItems: 4, items: { type: "object", required: ["name", "path", "digest", "accept"], properties: { name: { type: "string" }, path: { type: "string" }, digest: { enum: ["actual", "different", "absent"] }, accept: { type: "boolean" } }, additionalProperties: false } } }, additionalProperties: false });
assert.ok(validate(fixture), JSON.stringify(validate.errors));
for (const item of fixture.cases) {
  const path = relative(root, join(ticket, item.path));
  const hash = item.digest === "actual" ? createHash("sha256").update(readFileSync(join(root, path))).digest("hex") : item.digest === "different" ? "0".repeat(64) : null;
  const run = () => verifyExactCurrentSources([[path, hash]], root);
  if (item.accept) assert.equal(run(), 1, item.name); else assert.throws(run, undefined, item.name);
}
console.log("neutral source publication cases passed (AJV schema oracle)");
