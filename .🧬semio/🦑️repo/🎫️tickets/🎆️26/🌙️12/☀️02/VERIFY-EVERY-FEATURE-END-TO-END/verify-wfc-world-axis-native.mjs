import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const paths = ["✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs","✏️s/🔌️plugins/🀄️wfc/⚙️engine/🧊️grid-3d/🦀️.rs"];
const [schema, engine] = await Promise.all(paths.map(path => Bun.file(path).text()));
const fixture = await Bun.file("✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧪️tests/🔬️unit/axis-directions.json").json();

function definition(source, pattern) {
  const match = pattern.exec(source)?.[0];
  assert.ok(match, "The expected production definition must exist");
  return match;
}

const directions = definition(schema, /^pub enum Grid3dDirection \{[\s\S]*?^\}/m)
  .replace(/^\s*#\[[^\r\n]*\]\r?\n/gm, "\n");
const index = definition(schema, /^    pub fn stencil_index\([^\r\n]*\{[\s\S]*?^    \}/m);
const opposite = definition(schema, /^    pub fn opposite\([^\r\n]*\{[\s\S]*?^    \}/m);
const stencil = definition(engine, /^pub enum Stencil3d \{[\s\S]*?^\}/m);
const offsets = definition(engine, /^    pub fn offsets\([^\r\n]*\{[\s\S]*?^    \}/m);
const vertexOffsets = definition(engine, /^fn vertex26_offsets\([^\r\n]*\{[\s\S]*?^\}/m);
assert.equal(fixture.length, 6);
assert.equal(new Set(fixture.map(([name]) => name)).size, 6);
const assertions = fixture.map(([name, expected]) => {
  assert.match(name, /^(Right|Left|Top|Bottom|Back|Front)$/u);
  assert.ok(expected.length === 3 && expected.every(value => [-1, 0, 1].includes(value)));
  assert.equal(expected.reduce((sum, value) => sum + Math.abs(value), 0), 1);
  return `check(Grid3dDirection::${name}, (${expected.join(", ")}));`;
});
const harness = [
  "#[derive(Clone, Copy, Debug)]",
  directions,
  "impl Grid3dDirection {",
  index,
  opposite,
  "}",
  stencil,
  "impl Stencil3d {",
  offsets,
  "}",
  vertexOffsets,
  "#[test] fn world_axis() {",
  "let offsets = Stencil3d::Face6.offsets();",
  "let check = |direction: Grid3dDirection, expected: (i32, i32, i32)| {",
  "let actual = offsets[direction.stencil_index()];",
  "assert_eq!(actual, expected, \"{direction:?}\");",
  "assert_eq!(offsets[direction.opposite().stencil_index()], (-actual.0, -actual.1, -actual.2));",
  "};",
  ...assertions,
  "}",
].join("\n");

const output = fileURLToPath(new URL("./🗑️generated/wfc-world-axis-native/", import.meta.url));
await mkdir(output, { recursive: true });
const binary = join(output, process.platform === "win32" ? "world-axis.exe" : "world-axis");
const compile = Bun.spawn([
  "repo", "tools", "exec", "--light", "rustup", "--",
  "run", "nightly-2026-07-20", "rustc", "--edition=2024", "--test",
  "--crate-name", "wfc_world_axis_native", "-", "-o", binary,
], { stdin: new Blob([harness]), stdout: "inherit", stderr: "inherit" });
assert.equal(await compile.exited, 0, "Pinned Rust compiler must accept the production definitions");
assert.equal(await Bun.spawn([binary], { stdout: "inherit", stderr: "inherit" }).exited, 0);
console.log(JSON.stringify({
  directions: fixture.map(([name]) => name),
  productionSha256: [schema, engine].map(source => Bun.CryptoHasher.hash("sha256", source, "hex")),
}));
