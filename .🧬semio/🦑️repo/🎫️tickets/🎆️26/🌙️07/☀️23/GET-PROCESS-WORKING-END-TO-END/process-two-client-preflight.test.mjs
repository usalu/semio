/** 🧪 Validates the Process binding preflight with a language-neutral witness and Ajv. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import Ajv from "ajv";
import { fileURLToPath } from "node:url";
const fixture = JSON.parse(readFileSync(new URL("./process-two-client-preflight.json", import.meta.url), "utf8"));
const run = (args) => spawnSync(process.execPath, [fileURLToPath(new URL("./process-two-client-preflight.mjs", import.meta.url)), ...args], { encoding: "utf8" });
const result = run([`--hub=${fixture.hub}`, `--space=${fixture.space}`, `--document=${fixture.document}`]);
assert.equal(result.status, 0, result.stderr);
const output = JSON.parse(result.stdout);
const schema = { type: "object", required: ["kind", "hub", "spaceId", "documentId", "schema", "surface", "runtimeKey", "verified", "unverified"], properties: { kind: { const: "binding-preflight" }, hub: { const: fixture.hub }, spaceId: { const: fixture.space }, documentId: { const: fixture.document }, schema: { const: fixture.schema }, surface: { const: fixture.surface }, runtimeKey: { const: fixture.runtimeKey }, unverified: { type: "array", allOf: [{ contains: { const: "two-live-clients" } }, { contains: { const: "committed-edit-delivery" } }] } } };
const validate = new Ajv().compile(schema);
assert.ok(validate(output), JSON.stringify(validate.errors));
assert.notEqual(run([`--hub=${fixture.hub}`, `--space=${fixture.space}`]).status, 0);
assert.notEqual(run(["--hub=ftp://invalid", `--space=${fixture.space}`, `--document=${fixture.document}`]).status, 0);
console.log("Process shared binding preflight: independent schema and refusal checks passed");
