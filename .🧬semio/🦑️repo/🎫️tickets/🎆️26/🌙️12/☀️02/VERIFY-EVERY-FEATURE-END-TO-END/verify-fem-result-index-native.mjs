import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const production = "✏️s/🔌️plugins/🏗️fem/⚙️engine/🖥️app-surface/🧬️schema/👁️result-mode/🦀️.rs";
const fixture = "✏️s/🔌️plugins/🏗️fem/⚙️engine/🖥️app-surface/🧪️tests/🧫️fixtures/👁️result-projection/🔣️.json";
const source = await Bun.file(production).text();
const projection = /^pub fn supported_mode_index\([^\r\n]*\{\r?\n[\s\S]*?^\}/m.exec(source)?.[0];
assert.ok(projection, "The production index projection must be present");
const cases = (await Bun.file(fixture).json()).supportedIndices;
assert.ok(Array.isArray(cases) && cases.length > 0);
const names = { static: "Static", modal: "Modal", buckling: "Buckling" };
const assertions = cases.map(test => {
  const mode = names[test.mode];
  const numbers = [test.index, test.modalCount, test.bucklingCount, test.expected];
  assert.ok(Object.hasOwn(names, test.mode));
  assert.ok(numbers.every(value => Number.isInteger(value) && value >= 0 && value <= 0xffffffff));
  assert.match(test.id, /^[a-z0-9-]+$/u);
  return `assert_eq!(supported_mode_index(ResultMode::${mode}, ${numbers.slice(0, 3).join(", ")}), ${test.expected}, "${test.id}");`;
});

const output = fileURLToPath(new URL("./🗑️generated/fem-native-projection/", import.meta.url));
await mkdir(output, { recursive: true });
const binary = join(output, process.platform === "win32" ? "projection.exe" : "projection");
const harness = [
  "pub enum ResultMode { Static, Modal, Buckling }",
  projection,
  "#[test] fn supported_indices() {",
  ...assertions,
  "}",
].join("\n");
const compile = Bun.spawn([
  "repo", "tools", "exec", "--light", "rustup", "--",
  "run", "nightly-2026-07-20", "rustc", "--edition=2024", "--test",
  "--crate-name", "fem_native_projection", "-", "-o", binary,
], { stdin: new Blob([harness]), stdout: "inherit", stderr: "inherit" });
assert.equal(await compile.exited, 0, "Pinned Rust compiler must accept the production function");
const test = Bun.spawn([binary], { stdout: "inherit", stderr: "inherit" });
assert.equal(await test.exited, 0, "The compiled production projection must pass the shared fixture");
console.log(JSON.stringify({ cases: cases.map(test => test.id), productionSha256: Bun.CryptoHasher.hash("sha256", source, "hex") }));
