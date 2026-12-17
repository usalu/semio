import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const [build, lane, compiler] = Bun.argv.slice(2);
assert(/^w[A-Za-z0-9]+$/u.test(build ?? "") && /^p[a-f0-9]+$/u.test(lane ?? "") && compiler);
const root = resolve(".cache/b/r/m/components/runs", build, "l");
const unitGraph = await Bun.file(join(root, "unit-graph-prototype-00-lean.json")).json();
const crate = "semio_s_artifact_draw_drawing_viewer";
const target = "wasm32-wasip2";
const viewer = unitGraph.units.find(unit => unit.target.name === crate && unit.platform === target);
assert(viewer);
const artifacts = new Map();
for (const line of (await Bun.file(join(root, "cargo-prototype-00-lean.jsonl")).text()).split("\n")) {
  let artifact;
  try { artifact = JSON.parse(line); } catch { continue; }
  if (artifact.reason !== "compiler-artifact") continue;
  const key = [artifact.package_id, artifact.target.name, ...artifact.features.toSorted()].join("\0");
  if (!artifacts.has(key)) artifacts.set(key, new Set());
  for (const path of artifact.filenames) artifacts.get(key).add(path);
}
const laneRoot = resolve(".cache/b/r/m/u/l", lane);
const dirs = new Set();
const byName = new Map();
for (const extension of ["rmeta", "dylib"]) {
  const pattern = new Bun.Glob("**/out/*." + extension);
  for (const file of pattern.scanSync({ cwd: laneRoot, absolute: true, onlyFiles: true })) {
    dirs.add(dirname(file));
    byName.set(file.split("/").at(-1), file);
  }
}
const model = byName.get("libsemio_s_artifact_draw_drawing_model-224b3c4a924e6679.rmeta");
assert(dirs.size > 200 && model && await Bun.file(model).exists(), "Captured dependency lane missing");
const output = join(import.meta.dir, "🗑️generated", "viewer-real-typecheck");
await mkdir(output, { recursive: true });
const args = [resolve(viewer.target.src_path), "--crate-name", crate, "--target", target, "--edition", viewer.target.edition, "--crate-type", "lib", "--emit", "metadata", "--out-dir", output];
for (const link of viewer.dependencies) {
  const unit = unitGraph.units[link.index];
  const key = [unit.pkg_id, unit.target.name, ...unit.features.toSorted()].join("\0");
  const files = [...(artifacts.get(key) ?? [])].filter(path => unit.platform === target ? path.includes("/" + target + "/") && path.endsWith(".rmeta") : path.endsWith(".dylib"));
  const recorded = link.extern_crate_name === "semio_s_artifact_draw_drawing_model" ? model : files.length === 1 ? files[0] : undefined;
  assert(recorded, link.extern_crate_name + " metadata record unavailable");
  const path = await Bun.file(recorded).exists() ? recorded : byName.get(recorded.split("/").at(-1));
  assert(path && await Bun.file(path).exists(), link.extern_crate_name + " metadata unavailable");
  args.push("--extern", link.extern_crate_name + "=" + path);
}
for (const dir of dirs) args.push("-L", "dependency=" + dir);
const response = join(output, "viewer-app-context.rsp");
await Bun.write(response, args.join("\n") + "\n");
const manifest = viewer.pkg_id.split("#")[0].slice("path+".length);
const result = Bun.spawnSync([compiler, "@" + response], {
  env: { ...process.env, CARGO_MANIFEST_DIR: fileURLToPath(manifest), CARGO_PKG_NAME: "semio-s-artifact-draw-drawing-viewer", CARGO_PKG_VERSION: "0.1.0" },
  stdout: "inherit", stderr: "inherit",
});
if (result.exitCode !== 0) process.exit(result.exitCode ?? 1);
console.log("Live Viewer crate metadata compiled against the captured component closure");
