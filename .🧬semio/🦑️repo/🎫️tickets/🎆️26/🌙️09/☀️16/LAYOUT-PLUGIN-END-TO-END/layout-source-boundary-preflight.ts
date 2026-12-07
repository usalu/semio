/** 📏 Measures the active Layout Rust library source closures before launching the managed component build. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, relative, resolve } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = resolve(process.argv[2] ?? process.cwd());
const artifact = join(root, "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout");
const toolchain = Bun.TOML.parse(await readFile(join(root, "rust-toolchain.toml"), "utf8")) as { toolchain: { channel: string } };
const compiler = Bun.spawnSync(["rustup", "run", toolchain.toolchain.channel, "rustc", "--print", "cfg", "--target", "wasm32-wasip2"]);
assert.equal(compiler.exitCode, 0, compiler.stderr.toString());
const flags = compiler.stdout.toString();
const cfg = flags.split("\n").filter(Boolean).map(value => value.replace(/=(".*")$/u, (_, quoted) => "=" + JSON.parse(quoted)));
const workspace = Bun.TOML.parse(await readFile(join(artifact, "Cargo.toml"), "utf8")) as {
  workspace: { members: string[] };
};
const analysis = createRustSourceAnalysisV1();
const maxBytes = 262144;
const maxFiles = 32;
const report = [];
for (const member of workspace.workspace.members) {
  const manifestDirectory = join(artifact, member);
  const manifest = Bun.TOML.parse(await readFile(join(manifestDirectory, "Cargo.toml"), "utf8")) as {
    package: { name: string };
    lib?: { path?: string };
  };
  if (!manifest.lib || /-tests(?:-\d+)?$/u.test(manifest.package.name)) continue;
  const entry = join(manifestDirectory, manifest.lib.path ?? "src/lib.rs");
  const files = await readRustSourceClosureV1([entry], root, cfg, async path => {
    try { return await readFile(path); } catch (error) {
      if (error.code === "ENOENT") return null;
      throw error;
    }
  }, { manifestDirectory, generated: () => {} }, analysis);
  const bytes = files.reduce((total, file) => total + file.bytes, 0);
  assert.ok(files.length > 0 && bytes > 0, "presence of " + manifest.package.name);
  report.push({
    name: manifest.package.name,
    entry: relative(root, entry),
    files: files.length,
    bytes,
    remaining: maxBytes - bytes,
  });
}
assert.ok(report.length >= 20, "Layout workspace library inventory");
report.sort((a, b) => b.bytes - a.bytes);
console.log(JSON.stringify(report));
const excess = report.filter(unit => unit.files > maxFiles || unit.bytes > maxBytes);
assert.deepEqual(excess, [], "Layout workspace source boundaries");
