const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { spawnSync } = require("node:child_process");

const panel = process.argv[2];
const source = readFileSync(panel, "utf8");
const start = source.indexOf("struct OutlineRow");
const end = source.indexOf("/// 🔖️", start);
assert.ok(start >= 0 && end > start);
const fields = source.slice(start, end);
const cases = JSON.parse(readFileSync(process.argv[3], "utf8"));
const outline = items => "vec![" + items.map(item =>
  "PdfOutlineItem { title: " + JSON.stringify(item.title) + ", children: " + outline(item.children ?? []) + " }"
).join(",\n") + "]";
const tests = cases.map(({ id, nodes, cap, offset, count, expected, truncated }, index) => {
  const local = fields.replace("OUTLINE_MAXIMUM_ENTRIES", String(cap));
  const result = expected.map(([path, title]) => "(" + JSON.stringify(path) + ".to_owned(), "
    + (path.split(".").length - 1) + ", " + JSON.stringify(title) + ")").join(",");
  return "#[test] fn check_" + index + "() {\n" + local + "\n"
    + "let snap = PdfSnapshot { outlines: " + outline(nodes) + " };\n"
    + "let (rows, truncated) = outline_rows(&snap);\n" + "assert_eq!(truncated, " + truncated + ");\n"
    + "let actual: Vec<_> = rows.iter().enumerate().skip(" + offset + ").take(" + count + ")"
    + ".map(|(index, row)| { let (path, depth) = outline_path(&rows, index); (path, depth, row.entry.title) }).collect();\n"
    + "assert_eq!(actual, vec![" + result + "], " + JSON.stringify(id) + ");\n}";
}).join("\n");
const stubs = "struct PdfOutlineItem { title: &'static str, children: Vec<PdfOutlineItem> }\n"
  + "struct PdfSnapshot { outlines: Vec<PdfOutlineItem> }\n";
const args = ["run", "nightly-2026-07-20", "rustc", "--edition=2021"];
const check = spawnSync("rustup", [...args, "--crate-name", "fixture", "--test", "-Zno-codegen", "-"], { input: stubs + tests, encoding: "utf8" });
assert.equal(check.status, 0, check.stderr);
const parse = spawnSync("rustup", [...args, "-Zparse-crate-root-only=yes", panel], { encoding: "utf8" });
assert.equal(parse.status, 0, parse.stderr);
console.log("Pinned Rust parsed the mounted panel and type-checked exact outline helpers and seven regression definitions");
