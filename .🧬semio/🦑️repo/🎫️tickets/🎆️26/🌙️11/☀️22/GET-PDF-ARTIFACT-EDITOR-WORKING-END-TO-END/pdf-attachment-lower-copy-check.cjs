const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const [lower, colour] = process.argv.slice(2).map(file => fs.readFileSync(file, "utf8"));
function extract(text, start, end) {
  const offset = text.indexOf(start);
  const boundary = text.indexOf(end, offset);
  assert(offset >= 0 && boundary > offset, start);
  return text.slice(offset, boundary);
}
const temp = path.join(__dirname, "🗑️generated");
fs.mkdirSync(temp, { recursive: true });
const code = fs.readFileSync(path.join(__dirname, "pdf-attachment-lower-copy-fixture.rs"), "utf8")
  .replace("__LOWER__", extract(lower, "    pub(crate) fn lower_embedded_files(", "\n}\n//#endregion"))
  .replace("__STREAM_HELPERS__", extract(colour, "pub fn stream(", "pub fn raw_stream(").trimEnd().split("\n").filter(line => !line.startsWith("//")).join("\n"));
const file = path.join(temp, "pdf-attachment-lower-copy.rs");
const binary = path.join(temp, "pdf-attachment-lower-copy");
const output = fs.mkdtempSync(path.join(temp, "attachment-save-"));
fs.writeFileSync(file, code);
function run(command, args) {
  const result = spawnSync(command, args, { encoding: "utf8" });
  if (result.status !== 0) throw Error(result.error?.message ?? result.stderr);
  return result.stdout.trim();
}
try {
  run("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2021", "--crate-name", "pdf_attachment_lower_copy", "-Awarnings", file, "-o", binary]);
  const sizes = JSON.parse(fs.readFileSync(path.join(__dirname, "pdf-attachment-lower-copy-cases.json"), "utf8"));
  const actual = run(binary, [output, ...sizes.map(String)]).split("\n").map(line => line.split(" ").map(Number));
  assert.deepEqual(actual, sizes.map(size => [size, 0]));
  for (const size of sizes) {
    const expected = Buffer.alloc(size);
    for (let index = 0; index < size; index++) expected[index] = (index * 31 + 17) & 255;
    assert.deepEqual(fs.readFileSync(path.join(output, size + ".bin")), expected);
  }
  const library = path.join(temp, "libpdf_attachment_fixture.rlib");
  const callerSource = path.join(temp, "pdf-attachment-caller.rs");
  const caller = path.join(temp, "pdf-attachment-caller");
  fs.writeFileSync(callerSource, 'fn main() { let _ = pdf_attachment_fixture::stream_from_slice(Vec::new(), b"example"); }\n');
  const rust = ["run", "nightly-2026-07-20", "rustc", "--edition=2021", "-Awarnings"];
  run("rustup", [...rust, "--crate-name", "pdf_attachment_fixture", "--crate-type", "rlib", file, "-o", library]);
  run("rustup", [...rust, "--crate-name", "pdf_attachment_caller", "--extern", "pdf_attachment_fixture=" + library, callerSource, "-o", caller]);
  run(caller, []);
  console.log("Exact attachment lowerer and independent Node Buffer agreed on", sizes.length, "cases, including cross-crate stream access");
} finally {
  fs.rmSync(output, { recursive: true, force: true });
}
