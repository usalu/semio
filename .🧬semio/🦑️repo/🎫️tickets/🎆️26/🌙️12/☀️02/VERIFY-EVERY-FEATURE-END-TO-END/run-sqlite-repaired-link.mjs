import assert from "node:assert/strict";
import { dirname, isAbsolute, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const directory = fileURLToPath(new URL("./🗑️generated/sqlite-repaired-capture/", import.meta.url));
const responsePath = resolve(directory, "link.rsp");
const manifest = await Bun.file(resolve(directory, "manifest.json")).json();
const response = new TextDecoder("utf-16le", { fatal: true }).decode(await Bun.file(responsePath).bytes());
const args = response.trim().split(/\r?\n/u).map(line => line.replace(/^"(.*)"$/u, "$1"));
assert.equal(args.length, manifest.originalCount + manifest.added.length);
assert.deepEqual(manifest.missing, []);
assert.equal(Bun.CryptoHasher.hash("sha256", await Bun.file(manifest.source).bytes(), "hex"), manifest.sourceHash, "Repaired source changed after capture");
assert.equal(manifest.changes.filter(change => change.sha256).length, 12);

for (const change of manifest.changes.filter(value => value.sha256)) {
  const relativeCopy = relative(directory, resolve(change.copy));
  assert.ok(relativeCopy && !isAbsolute(relativeCopy) && !relativeCopy.startsWith(".."));
  assert.equal(resolve(args[change.index]), resolve(change.copy));
  assert.equal(Bun.CryptoHasher.hash("sha256", await Bun.file(change.copy).bytes(), "hex"), change.sha256);
}
for (const marker of ["/OUT:", "/PDB:"]) {
  const paths = args.filter(arg => arg.toUpperCase().startsWith(marker));
  assert.equal(paths.length, 1);
  assert.equal(dirname(resolve(paths[0].slice(marker.length))), resolve(directory));
}
const executable = resolve(directory, "sqlite-test.exe");
assert.equal(await Bun.file(executable).exists(), false, "Recovery executable must be new");
const linker = "C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/lib/rustlib/x86_64-pc-windows-msvc/bin/rust-lld.exe";
const build = Bun.spawn([
  "repo", "tools", "exec", "rustup", "--",
  "run", "nightly-2026-07-20", linker, "-flavor", "link", "@" + responsePath,
], { stdin: "ignore", stdout: "inherit", stderr: "inherit" });
assert.equal(await build.exited, 0, "Isolated COFF link must succeed");
const artifact = Bun.file(executable);
assert.ok(await artifact.exists());
const manifestDirectory = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🪶️sqlite/📦️packages/🦀️rust");
const testArtifactDirectory = resolve(directory, "test-artifacts");
const { mkdir } = await import("node:fs/promises");
await mkdir(testArtifactDirectory, { recursive: true });
console.log(JSON.stringify({ executable, bytes: artifact.size, sourceResponseSha256: manifest.sourceResponseSha256, manifestDirectory }));
const test = Bun.spawn([executable, "--test-threads=1"], {
  stdin: "ignore", stdout: "inherit", stderr: "inherit",
  env: { ...process.env, CARGO_MANIFEST_DIR: manifestDirectory, SEMIO_TEST_ARTIFACT_DIR: testArtifactDirectory, RUST_MIN_STACK: "67108864" },
});
assert.equal(await test.exited, 0, "Isolated native SQLite harness must pass");
