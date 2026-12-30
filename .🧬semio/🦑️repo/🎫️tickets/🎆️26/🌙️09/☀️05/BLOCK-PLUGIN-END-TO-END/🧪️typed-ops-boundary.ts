import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd();
const reader = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const { readRustSourceClosureV1, rustSourceCountsV1 } = await import(pathToFileURL(resolve(workspace, reader)).href);
const owner = process.env.SEMIO_SOURCE_BOUNDARY_OWNER ?? "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations";
const compilerCfg = process.env.SEMIO_SOURCE_BOUNDARY_CFG
  ? JSON.parse(process.env.SEMIO_SOURCE_BOUNDARY_CFG)
  : ['target_arch="wasm32"', 'target_os="wasi"', 'target_env="p2"', 'target_family="wasm"'];
async function observe(root: string) {
  const manifest = resolve(root, owner, "📦️packages/🦀️rust/Cargo.toml");
  const metadata = Bun.TOML.parse(await readFile(manifest, "utf8")) as {
    package: { metadata: { semio: { "rust-source-boundary": { maxSourceBytes: number; maxSourceFiles: number; maxActiveLines: number } } } };
  };
  const manifestDirectory = dirname(manifest);
  const closure = await readRustSourceClosureV1([resolve(manifestDirectory, "../../🦀️.rs")], root, compilerCfg, async (path: string) => {
    try {
      return await readFile(path);
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
      throw error;
    }
  }, { manifestDirectory, generated: () => undefined });
  return { root, limit: metadata.package.metadata.semio["rust-source-boundary"], observed: rustSourceCountsV1(closure) };
}

const current = await observe(workspace);
assert.ok(current.observed.bytes <= current.limit.maxSourceBytes);
assert.ok(current.observed.files <= current.limit.maxSourceFiles);
assert.ok(current.observed.lines <= current.limit.maxActiveLines);
console.log(JSON.stringify(current));
if (process.argv[2]) {
  const candidate = process.argv[2] === "--candidate";
  const snapshot = await observe(resolve(process.argv[candidate ? 3 : 2]!));
  assert.deepEqual(snapshot.limit, current.limit);
  if (candidate) {
    assert.ok(snapshot.observed.bytes <= snapshot.limit.maxSourceBytes);
    assert.ok(snapshot.observed.files <= snapshot.limit.maxSourceFiles);
    assert.ok(snapshot.observed.lines <= snapshot.limit.maxActiveLines);
  }
  else assert.ok(snapshot.observed.bytes > snapshot.limit.maxSourceBytes);
  console.log(JSON.stringify(snapshot));
}
