const { spawnSync } = require("node:child_process");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");

const page = process.argv[2];
const searchPath = join(page, "🔭️view", "🔍️search", "🦀️.rs");
const indexPath = join(page, "🗂️index", "🦀️.rs");
const search = readFileSync(searchPath, "utf8");
const index = readFileSync(indexPath, "utf8");
function part(source, first, last) {
  const start = source.indexOf(first);
  const end = source.indexOf(last, start);
  if (start < 0 || end < 0) throw Error(first);
  return source.slice(start, end);
}
const pattern = part(search, "fn folded_scalar(", "/// 🔁️ `text` with the hit");
const scan = part(index, "struct SearchScan {", "/// 🔎️ How far");
const advance = part(index, "    pub fn advance(", "    /// 🏁️ The progress");
const ports = `
pub struct SearchHit { pub page: usize, pub object: String, pub offset: usize }
pub struct SearchProgress { pub scanned: usize, pub total: usize, pub hits: usize }
#[derive(PartialEq)]
enum ObjectKind { Text, Other }
struct Object { kind: ObjectKind, id: String, text: String }
struct IndexedPage { objects: Vec<Object> }
pub struct PdfSnapshot;
pub struct DocumentIndex { pages: Vec<IndexedPage>, search: Option<SearchScan> }
fn count_work(_: u64, _: u64) {}
impl DocumentIndex {
    fn page(&mut self, _: &PdfSnapshot, at: usize) -> Option<&IndexedPage> { self.pages.get(at) }
`;
const tests = `
#[test]
fn retained_query_preserves_chunk_boundaries_and_resets_on_case_change() {
    let entry = |id: &str, text: &str, kind| Object { id: id.into(), text: text.into(), kind };
    let mut index = DocumentIndex {
        pages: vec![
            IndexedPage { objects: vec![entry("first", "İİa", ObjectKind::Text), entry("ignored", "İa", ObjectKind::Other)] },
            IndexedPage { objects: vec![entry("next", "aİa", ObjectKind::Text), entry("boundary", "\u{307}a", ObjectKind::Text)] },
        ],
        search: None,
    };
    let query = "i\u{307}a";
    let p = index.advance(&PdfSnapshot, query, false, 1);
    assert_eq!((p.scanned, p.total, p.hits), (1, 2, 1));
    let p = index.advance(&PdfSnapshot, query, false, 0);
    assert_eq!((p.scanned, p.hits), (1, 1));
    let p = index.advance(&PdfSnapshot, query, false, 1);
    assert_eq!((p.scanned, p.hits), (2, 2));
    let found = index.search.as_ref().unwrap();
    assert_eq!(found.hits.iter().map(|hit| (hit.page, hit.offset)).collect::<Vec<_>>(), [(0, 2), (1, 1)]);
    let p = index.advance(&PdfSnapshot, query, true, 1);
    assert_eq!((p.scanned, p.hits), (1, 0));
    let p = index.advance(&PdfSnapshot, "", false, 0);
    assert_eq!((p.scanned, p.hits), (2, 0));
}
`;
const options = ["run", "nightly-2026-07-20", "rustc", "--edition=2021"];
for (const path of [searchPath, indexPath]) {
  const parsed = spawnSync("rustup", [...options, "-Zparse-crate-root-only=yes", path], { encoding: "utf8" });
  if (parsed.error || parsed.status !== 0) throw Error(parsed.error ?? parsed.stderr);
}
const result = spawnSync("rustup", [...options, "--crate-name", "pdf_find_retained_pattern", "--test", "-Zno-codegen", "-"], { input: [pattern, scan, ports, advance, "}", tests].join("\n"), encoding: "utf8" });
if (result.error || result.status !== 0) throw Error(result.error ?? result.stderr);
console.log("Pinned Rust parsed both mounted sources and type-checked the retained scan and chunk/case reset regression");
