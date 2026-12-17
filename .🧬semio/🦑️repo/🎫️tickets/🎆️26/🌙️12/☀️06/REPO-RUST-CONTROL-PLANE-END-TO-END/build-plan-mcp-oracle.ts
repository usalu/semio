import Ajv from "ajv";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const modules = "🧰️framework/🛍️products/🦑️repo/🔨️modules";
const read = (...parts: string[]) => JSON.parse(readFileSync(join(modules, ...parts), "utf8"));
const document = read("📚️library", "🏗️build", "🧾️ci-report", "🧬️schema", "🔣️.json");
const fixture = read("🔌️mcp", "🧪️tests", "🧫️fixtures", "build-plan-tool.json");
const policy = read("🔌️mcp", "🖼️assets", "🏗️build-surface.json");
const policySchema = read("🔌️mcp", "🧬️schema", "🏗️build-surface.json");

const validatePolicy = new Ajv({ strict: false }).compile(policySchema);
assert(validatePolicy(policy), JSON.stringify(validatePolicy.errors));
const tool = policy.tools.find((row: { name?: string }) => row.name === fixture.toolName);
assert.equal(tool.operation, "run");
assert.equal(tool.kind, "query");
assert.equal(tool.bind["--dry-run"], true);
assert.equal(tool.positional[0].name, "target");
const selected = new Ajv({ strict: false }).compile({ ...document, $ref: "#/definitions/DryRunPlan" });
for (const vector of fixture.dataCases) {
  assert.equal(selected(vector.data), vector.valid, JSON.stringify(selected.errors));
}

if (Bun.argv[2]) {
  const output = JSON.parse(readFileSync(Bun.argv[2], "utf8").split("\n").find((line) => line.startsWith("{"))!);
  const validate = new Ajv({ strict: false }).compile(output);
  const common = {version: 1, tool: fixture.toolName, operation: "run", ok: true, exitCode: 0,
    cancelled: false, durationMs: 1, command: fixture.expectedArgv, agent: {id: "", session: "", lane: ""},
    stdout: "", stderr: "", truncated: {stdout: false, stderr: false}, progressEvents: 1};
  assert(validate({ ...common, ok: false, exitCode: 1 }), JSON.stringify(validate.errors));
  for (const vector of fixture.dataCases) {
    assert.equal(validate({ ...common, data: vector.data }), vector.valid, JSON.stringify(validate.errors));
  }
}
process.stdout.write(`Ajv passed ${fixture.dataCases.length} authored plan cases${Bun.argv[2] ? " and the MCP wire envelope" : ""}.\n`);
