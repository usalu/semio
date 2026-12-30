const { spawnSync } = require("node:child_process");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");

const page = process.argv[2];
const source = readFileSync(join(page, "🔭️view", "🔍️search", "🦀️.rs"), "utf8");
const unit = readFileSync(join(page, "🧪️tests", "🔬️unit", "🧩️content-operations", "🦀️.rs"), "utf8");
const from = source.indexOf("fn folded_scalar(");
const to = source.indexOf("/// 🔎 Hits in reading order", from);
if (from < 0 || to < 0) throw Error("Missing mounted Find functions");
const tests = ["find_long_repeated_prefixes_returns_only_the_complete_hit", "find_and_replace_respects_folded_scalar_boundaries", "replace_streams_original_utf8_spans"].map(name => {
  const start = unit.indexOf("#[test]\nfn " + name + "()");
  const end = unit.indexOf("\n}\n", start);
  if (start < 0 || end < 0) throw Error("Missing native regression " + name);
  return unit.slice(start, end + 2);
});
const declarations = "pub struct SearchHit { pub page: usize, pub object: String, pub offset: usize }\n";
const compile = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--crate-name", "pdf_find_stream_fixture", "--edition=2021", "--test", "-Zno-codegen", "-"], { input: declarations + source.slice(from, to) + tests.join("\n"), encoding: "utf8" });
if (compile.error) throw compile.error;
if (compile.status !== 0) throw Error(compile.stderr);
console.log("Pinned Rust accepted the mounted Find and Replace functions and exact native regressions");
