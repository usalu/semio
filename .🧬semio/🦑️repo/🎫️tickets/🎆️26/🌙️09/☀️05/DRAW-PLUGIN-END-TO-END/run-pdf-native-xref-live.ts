/** 📖️ Links the standalone PDF oracle to the exact repo-managed native artifacts. */
import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";

const [writer, lane, compiler] = Bun.argv.slice(2);
assert(writer && /^p[a-f0-9]+$/u.test(lane ?? "") && compiler);
const root = resolve(".cache/b/r/m/u/l", lane, "debug/build");
const paths = [...new Bun.Glob("**/out/*.{rmeta,rlib,dylib}").scanSync({cwd: root, absolute: true, onlyFiles: true})];
const native = join(import.meta.dir, "🗑️generated", "pdf-native-xref");
await mkdir(native, { recursive: true });
const out = join(native, "probe");
const response = join(native, "probe.rsp");
const packages = ["semio-s-artifact-draw-drawing-write", "semio-s-artifact-draw-drawing-scene", "semio-s-artifact-draw-drawing-io", "semio-framework-pixels", "semio-framework-job", "semio-framework-job-testing-caller", "semio-framework-value", "serde_json"];
const rootMetadata = paths.find(path => path.includes("/semio-s-artifact-draw-drawing-write/453af03cd2c600f1/") && path.endsWith(".rmeta"));
assert(rootMetadata);
const deps = Bun.spawnSync([compiler, "-Zls=root", rootMetadata], {stdout: "pipe", stderr: "inherit"});
assert.equal(deps.exitCode, 0);
const names = new TextDecoder().decode(deps.stdout);
const selection = (pkg: string): string => {
  if (pkg === packages[0]) return rootMetadata;
  const name = pkg.replaceAll("-", "_");
  const candidates = paths.filter(path => path.includes("/" + pkg + "/") && path.endsWith(".rmeta"));
  const seen = candidates.filter(path => names.includes(path.split("/").at(-1)!.slice(3, -6)));
  assert(seen.length === 1 || candidates.length === 1, pkg + ": " + candidates.join(", "));
  return seen[0] ?? candidates[0]!;
};
const args = [join(import.meta.dir, "pdf-native-xref-live.rs"), "--edition", "2024", "-o", out];
for (const pkg of packages) {
  const name = pkg.replaceAll("-", "_");
  const rmeta = selection(pkg);
  const rlib = rmeta.replace(/\.rmeta$/u, ".rlib");
  assert(await Bun.file(rlib).exists(), rlib);
  args.push("--extern", name + "=" + rmeta, "--extern", name + "=" + rlib);
}
for (const dir of new Set(paths.map(dirname))) args.push("-L", "dependency=" + dir);
await Bun.write(response, args.join("\n") + "\n");
const build = Bun.spawnSync([compiler, "@" + response], {stdout: "inherit", stderr: "inherit"});
if (build.exitCode !== 0) process.exit(build.exitCode ?? 1);
const result = Bun.spawnSync([out, join(dirname(writer), "🧪️tests", "xref-records.json"), join(native, "xref.pdf")], {stdout: "inherit", stderr: "inherit"});
process.exit(result.exitCode ?? 1);
