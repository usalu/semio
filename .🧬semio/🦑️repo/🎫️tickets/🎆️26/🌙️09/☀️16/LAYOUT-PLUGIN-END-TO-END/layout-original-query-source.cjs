const f = require("node:fs");
const path = require("node:path");
const os = require("node:os");
const { spawnSync } = require("node:child_process");
const [ticket, rootFile, bodyFile, linkFixture, codecFixture] = process.argv.slice(2);
const linkCases = JSON.parse(f.readFileSync(linkFixture, "utf8")).cases;
const responseCases = JSON.parse(f.readFileSync(codecFixture, "utf8")).results.filter(row => row.state !== "pending");
const root = f.readFileSync(rootFile, "utf8");
const body = f.readFileSync(bodyFile, "utf8");

function item(source, anchor) {
  const start = source.indexOf(anchor);
  if (start < 0) throw new Error(anchor);
  let braces = 0;
  for (let at = source.indexOf("{", start); at < source.length; at++) {
    if (source[at] === "{") braces++;
    if (source[at] === "}" && --braces === 0) return source.slice(start, at + 1);
  }
  throw new Error("Unterminated Rust item: " + anchor);
}

const model = `
extern crate self as store;
extern crate self as semio_s_artifact_layout_layout_model;
pub struct ImageLink { id: String, hash: String, state: Option<String> }
pub mod snapshot { pub struct LayoutSnapshot { pub links: Vec<super::ImageLink> } }
pub mod os_store { pub mod serialization {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ArtifactOriginalQueryResult { Missing, Available([u8; 32]) }
} }
use os_store::serialization::ArtifactOriginalQueryResult::{self, Available, Missing};
use snapshot::LayoutSnapshot;
fn link(id: &str, hash: &str, state: Option<&str>) -> ImageLink {
    ImageLink { id: id.into(), hash: hash.into(), state: state.map(str::to_owned) }
}
fn incremental(snapshot: &LayoutSnapshot, link: &str) -> Result<Option<ArtifactOriginalQueryResult>, &'static str> {
    let mut cursor = LayoutOriginalQueryCursor::default();
    while cursor.result.is_none() { cursor.advance(snapshot, link)?; }
    Ok(cursor.result.unwrap())
}
fn check_query(snapshot: LayoutSnapshot, link: &str, expected: Result<Option<ArtifactOriginalQueryResult>, &'static str>) {
    assert_eq!(incremental(&snapshot, link), expected);
    assert_eq!(layout_original_query(&snapshot, link), expected);
}
fn check_response(result: Option<ArtifactOriginalQueryResult>, expected: &str) {
    let mut cursor = LayoutOriginalResponseCursor::default();
    let mut actual = Vec::new();
    while let Some(byte) = cursor.next(result) {
        actual.push(byte);
        assert!(expected.as_bytes().starts_with(&actual));
    }
    assert_eq!(actual, expected.as_bytes());
}
`;
const result = row => row.state === "absent" ? "None" : row.state === "missing" ? "Some(Missing)" : "Some(Available([" + row.blake3.join(",") + "]))";
const responseRows = [
  ...responseCases,
  ...Array.from({ length: 256 }, (_, value) => ({ state: "available", blake3: new Array(32).fill(value) })),
];
const renderedResponses = responseRows.map(row => "check_response(" + result(row) + ", " + JSON.stringify(JSON.stringify(row)) + ");");
const renderedLinks = linkCases.map(row => {
  const state = row.state == null ? "None" : "Some(" + JSON.stringify(row.state) + ")";
  const address = row.hash.match(/^blake3:([0-9a-f]{64})$/)?.[1];
  const expected = row.expect === "available" ? "Ok(" + result({ state: "available", blake3: [...Buffer.from(address, "hex")] }) + ")" :
    row.expect === "missing" ? "Ok(Some(Missing))" : 'Err("invalid original address")';
  return "check_query(LayoutSnapshot { links: vec![link(" + [JSON.stringify(row.link), JSON.stringify(row.hash), state].join(",") + ")] }, " + JSON.stringify(row.link) + ", " + expected + ");";
});
const cases = `
fn main() {
    ${renderedLinks.join("\n    ")}
    check_query(LayoutSnapshot { links: vec![link("existing", "", Some("missing"))] }, "absent", Ok(None));
    check_query(LayoutSnapshot { links: vec![] }, "", Err("invalid link identity"));
    check_query(LayoutSnapshot { links: vec![link("a", "", Some("missing")), link("a", "", Some("missing"))] }, "a", Err("ambiguous link identity"));
    let at_limit = || (0..4096).map(|id| link(&id.to_string(), "", Some("missing"))).collect::<Vec<_>>();
    check_query(LayoutSnapshot { links: at_limit() }, "4095", Ok(Some(Missing)));
    let mut too_many = at_limit();
    too_many.push(link("4096", "", Some("missing")));
    check_query(LayoutSnapshot { links: too_many }, "4096", Err("link query exceeds bounded scan"));
    ${renderedResponses.join("\n    ")}
    println!("Actual Layout Rust original lookup passed ${renderedLinks.length + 5} cases and the response cursor matched ${responseRows.length} independently encoded JSON responses.");
}
`;
const imports = path.join(os.homedir(), ".rustup", "toolchains");
const pinned = f.readFileSync("rust-toolchain.toml", "utf8").match(/^channel = "([^"]+)"/m)[1];
const executable = process.platform === "win32" ? "rustc.exe" : "rustc";
const installed = f.readdirSync(imports).find(name => name.startsWith(pinned) && f.existsSync(path.join(imports, name, "bin", executable)));
if (!installed) throw new Error("Pinned rustc unavailable");
const output = path.join(ticket, "🗑️generated");
const source = path.join(output, "layout-query-source.rs");
const binary = path.join(output, process.platform === "win32" ? "layout-query-source.exe" : "layout-query-source");
f.mkdirSync(output, { recursive: true });
f.writeFileSync(source, [
  model, item(root, "fn layout_original_query("), item(root, "fn layout_original_link_query("),
  "#[derive(Default)]", item(body, "struct LayoutOriginalQueryCursor"), item(body, "impl LayoutOriginalQueryCursor"),
  "#[derive(Default)]", item(body, "struct LayoutOriginalResponseCursor"), item(body, "impl LayoutOriginalResponseCursor"), cases,
].join("\n"));
const compiled = spawnSync(path.join(imports, installed, "bin", executable), ["--edition=2024", "-O", source, "-o", binary], { stdio: "inherit" });
if (compiled.status !== 0) process.exit(1);
process.exit(spawnSync(binary, [], { stdio: "inherit" }).status ?? 1);
