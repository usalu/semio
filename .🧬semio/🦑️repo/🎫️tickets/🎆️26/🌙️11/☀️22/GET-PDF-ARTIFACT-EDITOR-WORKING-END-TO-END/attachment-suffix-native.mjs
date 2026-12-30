import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const path = process.argv[2];
const source = readFileSync(path, "utf8");
const start = source.indexOf("fn attachment_id(");
const end = source.indexOf("/// ➕️ Embeds", start);
assert.ok(start >= 0 && end > start);
const model = "struct File { id: String }\nstruct PdfSnapshot { embedded_files: Vec<File> }\n";
const vectors = JSON.parse(readFileSync(new URL("./attachment-suffix-vectors.json", import.meta.url), "utf8"));
const quote = value => '"' + value.replaceAll("\\", "\\\\").replaceAll('"', '\\"') + '"';
const tests = vectors.map(({ name, ids, rangeUntil, expected }, index) => {
  const values = ids.map(quote).join(", ");
  return `
#[test]
fn vector_${index}() {
    let name = ${quote(name)};
    let mut ids: Vec<String> = [${values}].iter().map(|id| (*id).into()).collect();
    ids.extend((2..=${rangeUntil ?? 0}).map(|index| format!("{name} ({index})")));
    let embedded_files = ids.into_iter().map(|id| File { id }).collect();
    assert_eq!(attachment_id(&PdfSnapshot { embedded_files }, name), ${quote(expected)});
}
`;
}).join("\n");
const typecheck = process.argv[3] === "--typecheck";
const output = typecheck ? undefined : mkdtempSync(fileURLToPath(new URL("./🗑️generated/attachment-native-", import.meta.url)));
const binary = output && join(output, process.platform === "win32" ? "test.exe" : "test");
const flags = binary ? ["-o", binary] : ["-Zno-codegen"];
const build = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--crate-name", "fixture", "--edition=2021", "--test", ...flags, "-"], {
  input: model + source.slice(start, end) + tests, encoding: "utf8",
});
if (build.status !== 0) throw Error(build.stderr || build.error);
if (binary) {
  const tested = spawnSync(binary, [], { stdio: "inherit" });
  process.exitCode = tested.status ?? 1;
} else {
  console.log("Attachment allocator and six neutral Rust cases type-checked without code generation");
}
