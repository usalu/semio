/** 🧾️ Measures which snapshot fields the authored text-check source copies before shaping. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";

const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🚩️text-fit";
const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/source-projection.json"), "utf8"));
const database = new Database(":memory:");
try {
  database.run("CREATE TABLE source (field TEXT, proxy_bytes INT)");
  const put = database.query("INSERT INTO source VALUES (?, ?)");
  fixture.retainedFields.forEach(field => put.run(field, 0));
  for (let at = 0; at < fixture.proxyCount; at++) put.run("links", fixture.proxyBytes);
  const scope = JSON.stringify(fixture.retainedFields);
  const row = database.query("SELECT sum(proxy_bytes) AS copied, count(*) AS fields FROM source WHERE field IN (SELECT value FROM json_each(?))").get(scope);
  assert.deepEqual(row, {copied: fixture.copiedProxyBytes, fields: fixture.retainedFields.length});
} finally {
  database.close();
}
const source = readFileSync(join(owner, "🦀️.rs"), "utf8");
const projection = source.match(/^fn text_check_source[\s\S]*?^\}/mu)?.[0];
const seen = source.match(/let mut seen = document\.clone\(\);\s*seen\.links\.clear\(\);/u)?.[0];
const run = source.match(/let mut copy = Box::new\(document\.clone\(\)\);/u)?.[0];
assert.ok(projection ? source.match(/text_check_source\(document\)/gu).length === 2 : seen && run);
const fields = ["pages", "parent_pages", "stories", "paragraph_styles", "character_styles"];
const generated = fileURLToPath(new URL("./🗑️generated/text-check-source", import.meta.url));
mkdirSync(generated, { recursive: true });
const rust = join(generated, "fixture.rs");
const binary = join(generated, process.platform === "win32" ? "text-check-source.exe" : "text-check-source");
writeFileSync(rust, `
use std::sync::atomic::{AtomicUsize, Ordering};
static PROXY_BYTES: AtomicUsize = AtomicUsize::new(0);
struct Proxy(String);
impl Clone for Proxy {
    fn clone(&self) -> Self {
        PROXY_BYTES.fetch_add(self.0.len(), Ordering::Relaxed);
        Self(self.0.clone())
    }
}
#[derive(Clone, Default)]
struct LayoutSnapshot {
    ${fields.map(field => `${field}: Vec<u32>,`).join("\n")}
    links: Vec<Proxy>,
}
fn empty_layout_snapshot() -> LayoutSnapshot { LayoutSnapshot::default() }
${projection || ""}
fn check(document: &LayoutSnapshot) {
    ${projection ? "let seen = text_check_source(document); let copy = text_check_source(document);" : `${seen}\n${run}`}
    ${fields.map(field => `assert_eq!((&seen.${field}, &copy.${field}), (&document.${field}, &document.${field}));`).join("\n")}
    assert_eq!(document.links.len(), ${fixture.proxyCount});
}
fn main() {
    let document = LayoutSnapshot {
        ${fields.map((field, at) => `${field}: vec![${at}],`).join("\n")}
        links: (0..${fixture.proxyCount}).map(|_| Proxy("A".repeat(${fixture.proxyBytes}))).collect(),
    };
    check(&document);
    println!("{}", PROXY_BYTES.load(Ordering::Relaxed));
}
`);
execFileSync("rustc", ["--edition=2024", "-Awarnings", rust, "-o", binary]);
const copied = Number(execFileSync(binary, { encoding: "utf8" }).trim());
assert.equal(copied, fixture.copiedProxyBytes);
console.log(JSON.stringify({ retainedFields: fields.length, linkedProxyBytes: fixture.proxyCount * fixture.proxyBytes, copiedProxyBytes: copied }));
