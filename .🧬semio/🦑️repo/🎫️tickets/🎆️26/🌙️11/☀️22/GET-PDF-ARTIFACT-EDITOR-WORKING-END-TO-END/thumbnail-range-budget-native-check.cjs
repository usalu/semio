const { spawnSync } = require("node:child_process");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");

const page = process.argv[2];
const thumbnail = join(page, "🔭️view", "🖼️thumbnails", "🦀️.rs");
const authoring = join(page, "✍️authoring", "🦀️.rs");
function extract(file, name) {
  const source = readFileSync(file, "utf8");
  const start = source.indexOf("fn " + name + "(");
  const end = source.indexOf("\n}\n", start);
  if (start < 0 || end < 0) throw Error("Missing mounted " + name);
  return source.slice(start, end + 2);
}

const vectors = JSON.parse(readFileSync(join(__dirname, "thumbnail-range-budget-cases.json"), "utf8"));
const checks = vectors.map(({ segments, expected, length }) => {
  const locations = segments.map(([first, count, step]) => `(${first}usize, ${count}, ${step})`).join(", ");
  const assertion = expected === null ? "assert!(encoded.is_none());" : `
      let encoded = encoded.unwrap();
      assert_eq!(encoded.len(), ${length});
      ${expected === "fits" ? "" : `assert_eq!(&encoded, ${JSON.stringify(expected)});`}
      assert_eq!(parse_page_selection(&encoded, 200_000).unwrap(), positions);
      assert_eq!(parse_batch_page_selection(&encoded, 200_000).unwrap(), positions);`;
  return `{ let positions: Vec<_> = [${locations}].into_iter().flat_map(|(first, count, step): (usize,usize,usize)| (0..count).map(move |index| first + index * step)).collect();
    let encoded = thumbnail_page_ranges(&positions);
    ${assertion} }`;
});
const ports = `
mod semio_ui_contract { pub const UI_TEXT_MAX_BYTES: usize = 512; }
fn page_number(value: usize) -> usize { value + 1 }
type Fault = String;
fn fault<T: Into<String>>(message: T) -> Fault { message.into() }
`;
const compile = ["run", "nightly-2026-07-20", "rustc", "--edition=2021"];
const parsed = spawnSync("rustup", [...compile, "-Zparse-crate-root-only=yes", thumbnail], { encoding: "utf8" });
if (parsed.error || parsed.status !== 0) throw Error(parsed.error ?? parsed.stderr);
const checked = spawnSync("rustup", [...compile, "--crate-name", "thumbnail_range_fixture", "--test", "-Zno-codegen", "-"], {
  input: [ports, extract(thumbnail, "thumbnail_page_ranges"), extract(authoring, "page_selection_ranges"), extract(authoring, "parse_page_selection"), extract(authoring, "parse_batch_page_selection"), "#[test] fn route_round_trip() {", ...checks, "}"].join("\n"),
  encoding: "utf8",
});
if (checked.error || checked.status !== 0) throw Error(checked.error ?? checked.stderr);
console.log("Pinned Rust parsed mounted thumbnails and type-checked the formatter and exact batch parser");
