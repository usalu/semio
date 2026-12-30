import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { test } from "node:test";

const runner = fileURLToPath(new URL("build-current-slim.cjs", import.meta.url));
const packageName = "semio-s-artifact-stdio-pdf-snapshot-2";
const componentName = "semio-hub-stdio-pdf-1-7-editor-prototype-component";
const selector = owner => 'profile.dev.package."' + owner + '".codegen-units=32';

function plan(snapshot, component) {
  const env = { ...process.env };
  delete env.PDF_SNAPSHOT_CODEGEN_UNITS;
  delete env.PDF_COMPONENT_CODEGEN_UNITS;
  if (snapshot !== undefined) env.PDF_SNAPSHOT_CODEGEN_UNITS = snapshot;
  if (component !== undefined) env.PDF_COMPONENT_CODEGEN_UNITS = component;
  return spawnSync(process.execPath, [runner, "profile-probe", "--plan"], { env, encoding: "utf8" });
}

test("package experiment adds one selector to the baseline Cargo command", () => {
  const old = plan();
  const next = plan("32");
  assert.equal(old.status, 0, old.stderr);
  assert.equal(next.status, 0, next.stderr);
  assert.notEqual(plan("64").status, 0);
  const oldArgs = JSON.parse(old.stdout).args;
  const nextArgs = JSON.parse(next.stdout).args;
  const index = nextArgs.indexOf(selector(packageName));
  assert.ok(index > 0);
  assert.equal(nextArgs[index - 1], "--config");
  assert.deepEqual(nextArgs.filter((_, position) => position !== index && position !== index - 1), oldArgs);
  const select = args => args.flatMap((arg, position) => arg === "--config" ? [args[position + 1]] : []);
  const oracle = fileURLToPath(new URL("snapshot-profile-plan-oracle.py", import.meta.url));
  const result = spawnSync(process.env.PDF_ACCEPTANCE_PYTHON ?? "python3", [oracle], {
    input: JSON.stringify({ old: select(oldArgs), next: select(nextArgs), package: packageName }),
    encoding: "utf8",
  });
  assert.equal(result.status, 0, result.stderr);
  const component = plan("32", "32");
  assert.equal(component.status, 0, component.stderr);
  assert.notEqual(plan("32", "64").status, 0);
  assert.deepEqual(JSON.parse(component.stdout).args, [...nextArgs, "--config", selector(componentName)]);
  const componentOracle = spawnSync(process.env.PDF_ACCEPTANCE_PYTHON ?? "python3", [oracle], {
    input: JSON.stringify({ old: select(nextArgs), next: select(JSON.parse(component.stdout).args), package: componentName }),
    encoding: "utf8",
  });
  assert.equal(componentOracle.status, 0, componentOracle.stderr);
});
