const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { spawnSync } = require("node:child_process");

const [ownerPath, testPath, panelPath] = process.argv.slice(2);
const owner = readFileSync(ownerPath, "utf8");
const native = readFileSync(testPath, "utf8");
function range(source, first, next) {
  const start = source.indexOf(first);
  const end = source.indexOf(next, start + first.length);
  assert.ok(start >= 0 && end > start, first);
  return source.slice(start, end);
}
const methods = range(owner, "    pub fn try_from_str", "    pub const fn capacity")
  + range(owner, "    pub fn is_empty", "    pub fn try_format")
  + range(owner, "    pub fn clipped(value", "\n}\n\nimpl fmt::Write");
const test = "#[test]\n" + range(native, "fn clipped_parts_preserve_valid_utf8_across_fragment_boundaries", "\n#[test]");
const model = 'const UI_TEXT_MAX_BYTES: usize = 512;\nconst UI_TEXT_CLIP_MARK: &str = "…";\n'
  + '#[derive(Debug, PartialEq)] struct UiText { bytes: [u8; UI_TEXT_MAX_BYTES], len: u16 }\n'
  + range(owner, "impl Default for UiText", "impl fmt::Debug for UiText")
  + "impl UiText {\n" + methods + "\n}\n" + test;
const args = ["run", "nightly-2026-07-20", "rustc", "--edition=2021"];
const check = spawnSync("rustup", [...args, "--crate-name", "fixture", "--test", "-Zno-codegen", "-"], { input: model, encoding: "utf8" });
assert.equal(check.status, 0, check.stderr);
for (const filename of [ownerPath, testPath, panelPath]) {
  const parsed = spawnSync("rustup", [...args, "-Zparse-crate-root-only=yes", filename], { encoding: "utf8" });
  assert.equal(parsed.status, 0, parsed.stderr);
}
console.log("Pinned Rust parsed the three mounted sources and type-checked exact UiText composition and native regression");
