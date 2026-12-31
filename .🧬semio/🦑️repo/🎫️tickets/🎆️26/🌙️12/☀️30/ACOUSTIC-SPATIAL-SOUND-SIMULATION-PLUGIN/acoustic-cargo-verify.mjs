import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { existsSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";

function invoke(executable, args, env = process.env) {
  const result = spawnSync(executable, args, { env, encoding: "utf8", maxBuffer: 64 * 1024 * 1024, timeout: 60000 });
  assert.equal(result.status, 0, result.stderr || String(result.error));
  return result.stdout.trim();
}

const cargo = process.argv[2] ?? invoke("repo", ["tools", "exec", "--light", "rustup", "--", "which", "cargo"])
  .split("\n").findLast((path) => /(?:^|[/\\])cargo(?:\.exe)?$/.test(path) && existsSync(path));
assert.ok(cargo, "Could not locate the registered Cargo executable");
const rustc = join(dirname(cargo), process.platform === "win32" ? "rustc.exe" : "rustc");
const env = { ...process.env, RUSTC: rustc };
if (process.argv[3]) env.CARGO_HOME = resolve(process.argv[3]);

for (const [workspace, manifest] of [
  ["Hub", "🌎️hub/Cargo.toml"],
  ["Acoustic", "✏️s/🔌️plugins/🔊️acoustic/Cargo.toml"],
]) {
  const flags = ["--offline", "--locked", "--manifest-path", manifest];
  invoke(cargo, ["update", "--workspace", ...flags], env);
  const metadata = JSON.parse(invoke(cargo, ["metadata", "--no-deps", "--format-version=1", ...flags], env));
  const members = new Set(metadata.packages.filter((pkg) => metadata.workspace_members.includes(pkg.id)).map((pkg) => pkg.name));
  const lock = Bun.TOML.parse(await readFile(join(dirname(manifest), "Cargo.lock"), "utf8"));
  const packages = new Map(lock.package.map((pkg) => [pkg.name, pkg]));
  const libraries = ["semio-acoustic-editor", "semio-acoustic-room", "semio-acoustic-simulation", "semio-acoustic-specular"];
  for (const name of libraries) assert.ok(packages.has(name), name + " is absent from the " + workspace + " lock");
  const edges = (owner) => packages.get(owner).dependencies.map((edge) => edge.split(" ")[0]);
  assert.ok(edges("semio-acoustic-room").includes("semio-acoustic-simulation"));
  assert.ok(edges("semio-acoustic-specular").includes("semio-acoustic-room"));
  assert.ok(edges("semio-acoustic-editor").includes("semio-acoustic-room"));
  assert.ok(edges("semio-acoustic-editor").includes("semio-acoustic-specular"));
  if (workspace === "Hub") {
    assert.ok(members.has("semio-hub-acoustic-component"));
    const component = edges("semio-hub-acoustic-component");
    assert.ok(component.includes("semio-acoustic-room"));
    assert.ok(component.includes("semio-acoustic-editor"));
  } else {
    for (const name of libraries) assert.ok(members.has(name), name + " is not a workspace member");
  }
  console.log(JSON.stringify({ workspace, members: members.size, packages: lock.package.length, acoustic: libraries }));
}
