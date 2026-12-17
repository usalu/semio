import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const [build, lane, crate, compiler] = Bun.argv.slice(2);
assert(build && lane && crate && compiler);
const root = resolve(".cache/b/r/m/components/runs", build, "l");
const graph = await Bun.file(join(root, "unit-graph-prototype-00-lean.json")).json();
const target = "wasm32-wasip2";
const unit = graph.units.find((row: any) => row.target.name === crate && row.platform === target);
assert(unit, crate);
const artifacts = new Map<string, Set<string>>();
const artifactKey = (pkg: string, name: string, features: string[]) => [pkg, name, ...features.toSorted()].join("\0");
for (const line of (await Bun.file(join(root, "cargo-prototype-00-lean.jsonl")).text()).split("\n")) {
  let artifact;
  try { artifact = JSON.parse(line); } catch { continue; }
  if (artifact.reason !== "compiler-artifact") continue;
  const key = artifactKey(artifact.package_id, artifact.target.name, artifact.features);
  const known = artifacts.get(key) ?? new Set<string>();
  for (const path of artifact.filenames) known.add(path);
  artifacts.set(key, known);
}
const laneRoot = resolve(".cache/b/r/m/u/l", lane);
const paths = new Map<string, string>();
const dirs = new Set<string>();
for (const extension of ["rmeta", "rlib", "dylib"]) {
  const pattern = new Bun.Glob("**/out/*." + extension);
  for (const path of pattern.scanSync({ cwd: laneRoot, absolute: true, onlyFiles: true })) {
    dirs.add(dirname(path));
    paths.set(basename(path), path);
  }
}
assert(dirs.size > 200, "The captured dependency lane is missing");
const out = join(import.meta.dir, "🗑️generated", "performance-dec10", "exact-crate-metadata", crate);
await mkdir(out, { recursive: true });
const args = [resolve(unit.target.src_path), "--crate-name", crate, "--target", target, "--edition", unit.target.edition, "--crate-type", "lib", "--emit", "metadata", "--out-dir", out];
for (const feature of unit.features) args.push("--cfg", 'feature="' + feature + '"');
for (const dep of unit.dependencies) {
  const item = graph.units[dep.index];
  const files = [...(artifacts.get(artifactKey(item.pkg_id, item.target.name, item.features)) ?? [])];
  const wanted = files.filter(path => item.platform === target ? path.includes("/" + target + "/") && path.endsWith(".rmeta") : path.endsWith(".dylib"));
  assert.equal(wanted.length, 1, dep.extern_crate_name + " metadata record");
  const file = wanted[0];
  const selected = await Bun.file(file).exists() ? file : paths.get(basename(file));
  assert(selected && await Bun.file(selected).exists(), dep.extern_crate_name + " missing metadata payload");
  args.push("--extern", dep.extern_crate_name + "=" + selected);
}
for (const dir of dirs) args.push("-L", "dependency=" + dir);
const response = join(out, "rustc.rsp");
await Bun.write(response, args.join("\n") + "\n");
const manifest = unit.pkg_id.split("#")[0].slice("path+".length);
const result = Bun.spawnSync([compiler, "@" + response], {
  env: { ...process.env, CARGO_MANIFEST_DIR: fileURLToPath(manifest), CARGO_PKG_NAME: crate.replaceAll("_", "-"), CARGO_PKG_VERSION: "0.1.0" },
  stdout: "inherit", stderr: "inherit",
});
if (result.exitCode !== 0) process.exit(result.exitCode ?? 1);
console.log(crate + " live Wasm metadata compiled with captured dependencies");
