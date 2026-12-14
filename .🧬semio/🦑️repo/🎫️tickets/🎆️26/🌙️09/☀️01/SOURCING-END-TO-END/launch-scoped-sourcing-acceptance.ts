import { strict as assert } from "node:assert";
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { isAbsolute, join } from "node:path";

const directory = process.env.SOURCING_PRODUCTS_DIRECTORY;
assert.ok(directory && isAbsolute(directory), "Explicit Products-only machine state required");
const base = { ...process.env };
delete base.SEMIO_MACHINE_STATE_DIRECTORY;
delete base.SEMIO_MACHINE_STATE_SCOPE;
function tools(environment: NodeJS.ProcessEnv): string {
  const result = spawnSync("repo", ["tools", "list", "--json"], { cwd: process.cwd(), env: environment, encoding: "utf8", timeout: 30000, maxBuffer: 4 * 1024 * 1024 });
  assert.equal(result.status, 0, `Tool inventory failed: ${result.error ?? result.stderr}`);
  const rows = JSON.parse(result.stdout) as { id: string; tried: string[] }[];
  const row = rows.find(item => item.id === "cargo-llvm-cov");
  const path = row?.tried.find(item => item.includes(join("native", "cargo-llvm-cov")));
  assert.ok(path && isAbsolute(path), "Pinned Tools path required");
  return path;
}
const original = tools(base);
assert.ok(existsSync(original), "Pinned default Tools executable required");
const scoped = tools({ ...base, SEMIO_MACHINE_STATE_DIRECTORY: directory, SEMIO_MACHINE_STATE_SCOPE: "products" });
const whole = tools({ ...base, SEMIO_MACHINE_STATE_DIRECTORY: directory });
assert.notEqual(whole, original, "Whole-directory control must relocate Tools");
assert.equal(scoped, original, "Installed repo does not honor Products-only machine state");
if (process.argv[2] !== "--check") {
  process.env.SEMIO_MACHINE_STATE_DIRECTORY = directory;
  process.env.SEMIO_MACHINE_STATE_SCOPE = "products";
  await import("./launch-retained-sourcing-acceptance.ts");
}
