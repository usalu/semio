import assert from "node:assert/strict";
import { mkdir, readFile, symlink, link } from "node:fs/promises";
import { basename, dirname, join, resolve } from "node:path";
import { buildRevalidation, digest } from "./interaction-revalidation-bundle.ts";

const bundle = await buildRevalidation();
const generated = join(import.meta.dir, "🗑️generated");
const capture = await Bun.file(join(generated, "raster-selection-prefix-release-capture.json")).json();
const receiptBytes = await Bun.file(capture.receipt.path).text();
assert.equal(digest(receiptBytes), capture.receipt.sha256, "Managed compiler receipt changed");
const receipt = JSON.parse(receiptBytes);
const target = (path: string) => path.replaceAll("\\", "/").includes("/wasm32-wasip2/");
const candidates = new Map<string, Set<string>>();
const dependencies = join(generated, "interaction-meta-deps");
await mkdir(dependencies, { recursive: true });

for (const unit of receipt.units) {
  const name = unit.message.target.name;
  for (const artifact of unit.artifacts ?? []) {
    const path = receipt.strings[artifact.path];
    const valid = target(path) && path.endsWith(".rmeta") || unit.message.target.kind.includes("proc-macro") && /\.(dylib|so|dll)$/.test(path);
    if (!valid || !(await Bun.file(path).exists())) continue;
    const paths = candidates.get(name) ?? new Set<string>();
    paths.add(path);
    candidates.set(name, paths);
    const destination = join(dependencies, basename(path));
    try {
      await symlink(path, destination, "file");
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code === "EEXIST") continue;
      await link(path, destination);
    }
  }
}

const root = dirname(dirname(dirname(bundle.path)));
const manifest = join(root, "📦️packages/🦀️rust/Cargo.toml");
const manifestText = await Bun.file(manifest).text();
const dependencySection = manifestText.split("[dependencies]")[1].split("[dev-dependencies]")[0];
const names = Array.from(dependencySection.matchAll(/^([\w-]+)\s*=/gm), match => match[1].replaceAll("-", "_"));
const args: string[] = [];
for (const name of names) {
  const resolved = [...candidates.get(name) ?? []];
  assert.equal(resolved.length, 1, "Expected one retained Wasm dependency for " + name);
  args.push("--extern", name + "=" + join(dependencies, basename(resolved[0])));
}
const absolute = (text: string, dir: string) =>
  text.replace(/#\[path\s*=\s*"([^"]+)"\]/g, (_, path) => "#[path = " + JSON.stringify(resolve(dir, path)) + "]");
const rootText = absolute(await Bun.file(join(root, "🦀️.rs")).text(), root);
const anchor = "#[path = " + JSON.stringify(resolve(bundle.path)) + "]\npub mod render_interaction;";
assert.equal(rootText.split(anchor).length, 2, "Stable crate root anchor");
const source = rootText.replace(anchor, "pub mod render_interaction {\n" + absolute(bundle.candidate, dirname(bundle.path)) + "\n}");
const resolveRustc = Bun.spawn(["repo", "tools", "exec", "--light", "rustup", "--", "which", "rustc"], { stdout: "pipe", stderr: "pipe" });
const [toolOutput, toolError, toolCode] = await Promise.all([new Response(resolveRustc.stdout).text(), new Response(resolveRustc.stderr).text(), resolveRustc.exited]);
assert.equal(toolCode, 0, toolError);
const rustc = toolOutput.split("\n").map(line => line.trim()).find(line => /[/\\]rustc(?:\.exe)?$/.test(line));
assert(rustc, "Rust compiler path missing");
const compile = Bun.spawnSync([rustc, "--edition=2021", "--crate-type=lib", "--crate-name", "semio_plugin_instance_render",
  "--target=wasm32-wasip2", "--emit=metadata", "-Awarnings", "-L", "dependency=" + dependencies,
  ...args, "-o", join(generated, "libinteraction-revalidation.rmeta"), "-"],
{ stdin: Buffer.from(source), stdout: "pipe", stderr: "pipe", env: { ...process.env, CARGO_MANIFEST_DIR: resolve(dirname(manifest)), CARGO_PKG_VERSION: "0.1.0" } });
assert.equal(compile.exitCode, 0, compile.stderr.toString());
console.log("Interaction revalidation candidate compiled as the actual instance-render crate metadata");
