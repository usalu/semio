import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";

const [lane, compiler] = Bun.argv.slice(2);
assert(/^q[a-f0-9]+$/u.test(lane ?? "") && compiler);
const packageRoot = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧼️workspace-cleanup");
const laneRoot = resolve(".cache/b/r/m/u/l", lane, "prototype/build");
const generated = join(import.meta.dir, "🗑️generated", "clean-route-check");
await mkdir(generated, { recursive: true });
const out = join(generated, "libsemio_framework_repo_workspace_cleanup.rlib");
const binary = join(generated, process.platform === "win32" ? "route-law.exe" : "route-law");
const externDirectories = new Set();
const serde = join(laneRoot, "serde_json/5fd369ff1612071b/out/libserde_json-5fd369ff1612071b.rlib");
assert(await Bun.file(serde).exists(), "Exact captured serde_json dependency missing");
for (const path of new Bun.Glob("*/**/out/*.rlib").scanSync({cwd:laneRoot, absolute:true, onlyFiles:true})) externDirectories.add(dirname(path));
assert(externDirectories.size > 10);
const dep = ["--extern", "serde_json=" + serde.replace(/\.rlib$/u, ".rmeta"), "--extern", "serde_json=" + serde];
for (const dir of externDirectories) dep.push("-L", "dependency=" + dir);
const env = { ...process.env, CARGO_MANIFEST_DIR: join(packageRoot, "📦️packages/🦀️rust"), SEMIO_TEST_ARTIFACT_DIR: generated };
function run(args) {
  const task = Bun.spawnSync(args, { env, stdout:"inherit", stderr:"inherit" });
  if (task.exitCode !== 0) process.exit(task.exitCode ?? 1);
}
run([compiler, "--edition=2021", "--crate-type=rlib", "--crate-name=semio_framework_repo_workspace_cleanup", join(packageRoot, "🦀️.rs"), "-o", out, ...dep]);
run([compiler, "--edition=2021", "--test", "--crate-name=workspace_cleanup_fixture", join(packageRoot, "🧪️tests/🦀️.rs"), "-o", binary, "--extern", "semio_framework_repo_workspace_cleanup=" + out, ...dep]);
run([binary, "workspace_prune_enters_the_original_cleanup_router", "--exact", "--nocapture"]);
