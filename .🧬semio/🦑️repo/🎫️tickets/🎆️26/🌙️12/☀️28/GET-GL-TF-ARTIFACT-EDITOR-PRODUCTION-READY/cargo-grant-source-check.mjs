import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const { readRustSourceClosureV1 } = await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const root = resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant");
const peaks = "📈️peaks/🦀️.rs";
async function read(path) {
  try {
    return await readFile(path);
  } catch (error) {
    if (error.code !== "ENOENT") throw error;
    return null;
  }
}
const actual = await readRustSourceClosureV1(["🦀️.rs"], root, [], read);
assert.ok(actual.some(file => file.path === peaks && file.kind === "source"));
await assert.rejects(
  () => readRustSourceClosureV1(["🦀️.rs"], root, [], path => path === resolve(root, peaks) ? Promise.resolve(null) : read(path)),
  /source.unresolved-module|has no single matching file/,
);
console.log("Live Cargo grant source resolves peaks; omitting it reproduces the frozen preflight failure");
