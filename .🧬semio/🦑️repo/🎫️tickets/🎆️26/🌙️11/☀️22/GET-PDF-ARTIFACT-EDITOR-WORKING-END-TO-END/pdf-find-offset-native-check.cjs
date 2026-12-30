const { readFileSync } = require("node:fs");
const { spawnSync } = require("node:child_process");

const source = readFileSync(process.argv[2], "utf8");
const start = source.indexOf("fn replace_match_offset(");
const end = source.indexOf("/// 🧮 The page slots", start);
if (start < 0 || end < 0 ||
    !source.includes('replace_match_offset(Some(req_num(args, "y")?))?') ||
    !source.includes('replace_match_offset(value.get("y").and_then(Value::as_f64))?')) {
  throw Error("Both mounted replacement paths must require the exact offset");
}
const ports = `
struct Fault;
enum PdfFault { NumberInvalid }
impl Fault { fn with_param(self, _: &str, _: &str) -> Self { self } }
fn refuse(_: PdfFault, _: &str) -> Fault { Fault }
`;
const vectors = `
#[test]
fn finite_exact_offsets_are_required() {
    for (given, expected) in [(0.0, Some(0)), (2.0, Some(2)), (4294967295.0, Some(u32::MAX)),
        (-1.0, None), (0.9, None), (4294967296.0, None), (f64::NAN, None), (f64::INFINITY, None)] {
        assert_eq!(replace_match_offset(Some(given)).ok(), expected);
    }
    assert!(replace_match_offset(None).is_err());
}
`;
const checked = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--crate-name", "pdf_find_offset_fixture", "--edition=2021", "--test", "-Zno-codegen", "-"], { input: ports + source.slice(start, end) + vectors, encoding: "utf8" });
if (checked.error) throw checked.error;
if (checked.status !== 0) throw Error(checked.stderr);
console.log("Mounted offset validator and both action bindings checked");
