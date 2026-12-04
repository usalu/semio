import assert from "node:assert/strict";
import { mkdtemp } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const workspace = resolve("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d");
const output = await mkdtemp(fileURLToPath(new URL("./🗑️generated/gen3d-direct-", import.meta.url)));
console.log(JSON.stringify({ output }));
const rustc = "C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/bin/rustc.exe";
const env = { ...process.env, SEMIO_TEST_ARTIFACT_DIR: output, SEMIO_BUILD_MODE: "prototype", CARGO_HOME: "J:/t/codex-fem-camera/cargo", CARGO_TARGET_DIR: "E:/t/gen3d-native-direct/target", CARGO_BUILD_BUILD_DIR: "E:/t/gen3d-native-direct/build", CARGO_BUILD_RUSTC: rustc, RUSTC: rustc, CARGO_CACHE_AUTO_CLEAN_FREQUENCY: "never", TEMP: output, TMP: output };
const law = "gltf_prepared_export_retains_rich_channels_and_role_sampling";
const log = (leaf) => Bun.file(resolve(output, leaf));
async function execute(args, cwd, leaf) {
  const sink = log(leaf).writer();
  const process = Bun.spawn(["repo", ...args], { cwd, env, stdout: "pipe", stderr: "pipe" });
  const consume = async (stream, display) => { for await (const chunk of stream) { sink.write(chunk); display.write(chunk); } };
  await Promise.all([consume(process.stdout, globalThis.process.stdout), consume(process.stderr, globalThis.process.stderr)]);
  await sink.end();
  assert.equal(await process.exited, 0, leaf);
  return log(leaf);
}
const native = await execute(["tools", "exec", "--light", "cargo", "--", "--config", 'build.rustc-wrapper=""', "test", "--locked", "--offline", "--jobs", "1", "-p", "semio-s-artifact-procedural-generation3d", "--test", "io-round-trip", law], workspace, "native.log");
const tail = await native.slice(Math.max(0, native.size - 262144)).text();
assert.match(tail, new RegExp("test [^\\r\\n]*" + law + " \\.\\.\\. ok"));
const published = [];
for (const name of ["prepared-rich.gltf", "prepared-rich-edge.gltf"]) {
  const file = log(name);
  assert.ok(await file.exists(), name);
  const bytes = await file.bytes();
  assert.equal(JSON.parse(new TextDecoder().decode(bytes)).asset.version, "2.0", name);
  published.push({ name, bytes: bytes.length, sha256: new Bun.CryptoHasher("sha256").update(bytes).digest("hex") });
}
const oracle = await execute(["tools", "exec", "--light", "bun", "--", "test", "./✏️s/🧪️tests/🏘️plugin-composition/🌀️procedural-formats/🧪️laws/🟦️.ts", "-t", "prepared glTF export"], globalThis.process.cwd(), "oracle.log");
const result = await oracle.text();
assert.match(result, /1 pass/u);
assert.match(result, /0 fail/u);
assert.doesNotMatch(result, /\(skip\).*prepared glTF/u);
console.log(JSON.stringify({ nativeLaw: law, published, independentOracle: "pass" }));
