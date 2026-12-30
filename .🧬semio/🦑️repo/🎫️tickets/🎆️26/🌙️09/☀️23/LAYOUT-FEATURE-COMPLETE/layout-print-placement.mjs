/** 🖼️ Checks the deployed preflight placement rule against an independent SQLite query. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";

const editor = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const panel = join(editor, "📌️panels/🚦️preflight");
const fixture = JSON.parse(readFileSync(join(panel, "🧪️tests/🔬️unit/print-placement.json"), "utf8"));
const db = new Database(":memory:", { strict: true });
try {
  db.run("CREATE TABLE placement (ordinal INTEGER, link TEXT, page TEXT, frame TEXT, visible INTEGER, layer_visible INTEGER)");
  const place = db.query("INSERT INTO placement VALUES (?, ?, ?, ?, ?, ?)");
  fixture.placements.forEach((row, i) => place.run(i, row.link, row.page, row.frame, +row.visible, +(row.layerVisible ?? true)));
  const first = db.query("SELECT page, frame FROM placement WHERE visible AND layer_visible AND link=? ORDER BY ordinal LIMIT 1");
  assert.deepEqual(fixture.links.map(link => {
    const target = first.get(link);
    return [link, target?.page ?? null, target?.frame ?? null];
  }), fixture.expected);
} finally {
  db.close();
}

const source = readFileSync(join(panel, "🦀️.rs"), "utf8");
const placement = source.match(/^fn remember_print_placement[\s\S]*?^\}/mu)?.[0] ?? "";
const issue = source.match(/^fn print_color_issue[\s\S]*?^\}/mu)?.[0];
const old = source.match(/issues\.push\((PreflightIssue \{[^\n]*code: "asset\.rgb_in_print"[^\n]*\})\);/u)?.[1];
assert.ok(issue || old);
const rows = fixture.placements.map(row => `(${JSON.stringify(row.link)}, ${JSON.stringify(row.page)}, ${JSON.stringify(row.frame)}, ${row.visible}, ${row.layerVisible ?? true})`).join(", ");
const visibility = placement.includes("layer_visible") ? ", layer_visible" : "";
const links = fixture.links.map(id => `Link { id: ${JSON.stringify(id)}.into() }`).join(", ");
const generated = fileURLToPath(new URL("./🗑️generated/print-placement", import.meta.url));
mkdirSync(generated, { recursive: true });
const rust = join(generated, "fixture.rs");
const binary = join(generated, process.platform === "win32" ? "placement.exe" : "placement");
writeFileSync(rust, `
use std::collections::HashMap;
struct Link { id: String }
struct LayoutLabels { preflight_asset_rgb_in_print: &'static str }
struct PreflightIssue { severity: String, code: String, message: String, object_id: Option<String>, page_id: Option<String> }
fn preflight_msg(_: &str, values: &[&str]) -> String { values[0].into() }
fn document_issue(severity: &str, code: &str, message: String) -> PreflightIssue {
    PreflightIssue { severity: severity.into(), code: code.into(), message, object_id: None, page_id: None }
}
${placement}
${issue || ""}
fn main() {
    let labels = &LayoutLabels { preflight_asset_rgb_in_print: "link" };
    let links = [${links}];
    ${issue ? `let mut targets: HashMap<&str, Option<(String, &str)>> = links.iter().map(|link| (link.id.as_str(), None)).collect();
    for (link, page, frame, visible, layer_visible) in [${rows}] {
        if visible { remember_print_placement(&mut targets, link, page, frame${visibility}); }
    }` : ""}
    for link in &links {
        let issue = ${issue ? "print_color_issue(&link.id, targets.remove(link.id.as_str()).unwrap(), labels)" : old};
        assert_eq!((issue.severity.as_str(), issue.code.as_str()), ("warning", "asset.rgb_in_print"));
        println!("{}\\t{}\\t{}", issue.message, issue.page_id.as_deref().unwrap_or(""), issue.object_id.as_deref().unwrap_or(""));
    }
}
`);
execFileSync("rustc", ["--edition=2024", "-Awarnings", rust, "-o", binary]);
const observed = execFileSync(binary, { encoding: "utf8" }).trimEnd().split("\n").map(line => line.split("\t").map(value => value || null));
assert.deepEqual(observed.map(row => [row[0], row[1] ?? null, row[2] ?? null]), fixture.expected);
console.log(JSON.stringify({ cases: fixture.expected.length, placements: fixture.placements.length, matched: fixture.expected }));
