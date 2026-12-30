/** 🔤️ Verifies the authored font preflight rule with independently parsed font files. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import opentype from "opentype.js";
import { Database } from "bun:sqlite";

const editor = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const panel = join(editor, "📌️panels/🚦️preflight");
const fontDir = join(editor, "⚙️engine/🎬️scene/🔤️text-fonts");
const fixture = JSON.parse(readFileSync(join(panel, "🧪️tests/🔬️unit/font-catalog.json"), "utf8"));
const { fonts } = JSON.parse(readFileSync(join(fontDir, "📦️catalog/🔣️.json"), "utf8"));
const named = new Map(fonts.filter(font => /^(?:LayoutSans|Sans|Serif|Mono)$/u.test(font.role)).map(({ role, path }) => {
  const bytes = readFileSync(path);
  const font = opentype.parse(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength));
  assert.ok(font.charToGlyphIndex("G") > 0);
  return [role === "LayoutSans" ? "Layout Sans" : font.names.fontFamily.en, role];
}));
const expected = fixture.map(row => named.get(row.family) ?? null);
assert.deepEqual(expected, fixture.map(row => row.role));
assert.deepEqual(expected.map(role => role === null), fixture.map(row => row.missing));
const bodies = readFileSync(join(fontDir, "🦀️.rs"), "utf8");
const resolver = bodies.match(/^pub fn font_family_index[\s\S]*?^\}/mu)?.[0];
const familyList = bodies.match(/^pub const TEXT_FONT_FAMILIES[^;]*;[^;]*;/mu)?.[0];
const source = readFileSync(join(panel, "🦀️.rs"), "utf8");
const typography = source.match(/^fn story_typography[\s\S]*?^\}/mu)?.[0];
const coverageMethod = source.match(/^fn story_uses_default_style[\s\S]*?^\}/mu)?.[0];
const style = source.match(/^    fn run_style[\s\S]*?^    \}/mu)?.[0];
assert.ok(resolver && familyList && typography && style && coverageMethod);
const rows = fixture.map(row => JSON.stringify(row.family)).join(", ");
const generated = fileURLToPath(new URL("./🗑️generated/font-preflight", import.meta.url));
mkdirSync(generated, { recursive: true });
const rust = join(generated, "fixture.rs");
const binary = join(generated, process.platform === "win32" ? "font-preflight.exe" : "font-preflight");
writeFileSync(rust, `
use std::collections::{HashMap, HashSet};
struct ParagraphStyle { font_family: String, font_size: f64 }
struct CharacterStyle { font_family: Option<String>, font_size: Option<f64> }
struct PreflightIndex<'a> {
    paragraphs: HashMap<&'a str, &'a ParagraphStyle>, characters: HashMap<&'a str, &'a CharacterStyle>,
    default_paragraph: Option<&'a ParagraphStyle>,
}
impl<'a> PreflightIndex<'a> { ${style} }
fn export_font_source(index: usize) -> Option<&'static [u8]> { (index < 4).then_some(b"fixture") }
${familyList}
${resolver}
struct TextStory { content: String, style_runs: Vec<TextStyleRun> }
struct TextStyleRun { start: u64, end: u64, paragraph_style_id: Option<String>, character_style_id: Option<String> }
#[derive(Clone,Copy,Eq,Hash,PartialEq)]
enum TypographyIssue<'a> { Small, Missing(&'a str) }
${coverageMethod}
${typography}
fn main() {
    for name in [${rows}] {
        let paragraph = ParagraphStyle { font_family: "Layout Sans".into(), font_size: 12.0 };
        let character = CharacterStyle { font_family: Some(name.into()), font_size: None };
        let index = PreflightIndex {
            paragraphs: HashMap::from([("default", &paragraph)]),
            characters: HashMap::from([("direct", &character)]),
            default_paragraph: Some(&paragraph),
        };
        assert_eq!(index.run_style(None, Some("direct")), (name, 12.0));
        let style_runs = [(0, 1), (1, 2)].into_iter().map(|(start,end)| TextStyleRun {
            start, end, paragraph_style_id: None, character_style_id: Some("direct".into()),
        }).collect();
        let story = TextStory { content: "Aa".into(), style_runs };
        let issues = story_typography(&index, &story);
        assert!(issues.len() <= 1);
        assert!(issues.iter().all(|issue| matches!(issue, TypographyIssue::Missing(family) if *family == name)));
        println!("{}", !issues.is_empty());
    }
}
`);
execFileSync("rustc", ["--edition=2024", "-Awarnings", rust, "-o", binary]);
const observed = execFileSync(binary, { encoding: "utf8" }).trim().split(/\r?\n/u).map(value => value === "true");
assert.deepEqual(observed, fixture.map(row => row.missing));

const coverage = JSON.parse(readFileSync(join(panel, "🧪️tests/🔬️unit/style-coverage.json"), "utf8"));
const db = new Database(":memory:");
try {
  const query = db.query(`WITH RECURSIVE bytes(at) AS (SELECT 0 WHERE ?1 > 0 UNION ALL SELECT at+1 FROM bytes WHERE at+1 < ?1)
    SELECT EXISTS (SELECT at FROM bytes WHERE NOT EXISTS (SELECT 1 FROM json_each(?2)
    WHERE at >= json_extract(value, '$[0]') AND at < json_extract(value, '$[1]'))) AS gap`);
  for (const row of coverage) {
    assert.equal(Boolean(query.get(Buffer.byteLength(row.text), JSON.stringify(row.ranges)).gap), row.usesDefault);
  }
} finally {
  db.close();
}
const coverageRows = coverage.map(row => `print_gap(${JSON.stringify(row.text)}, &[${row.ranges.map(range => `(${range.join(", ")})`).join(", ")}]);`).join("\n");
writeFileSync(rust, `
struct TextStyleRun { start: u64, end: u64 }
struct TextStory { content: String, style_runs: Vec<TextStyleRun> }
${coverageMethod}
fn print_gap(text: &str, ranges: &[(u64, u64)]) {
    let story = TextStory { content: text.into(), style_runs: ranges.iter().map(|&(start, end)| TextStyleRun { start, end }).collect() };
    println!("{}", story_uses_default_style(&story));
}
fn main() { ${coverageRows} }
`);
execFileSync("rustc", ["--edition=2024", "-Awarnings", rust, "-o", binary]);
const gaps = execFileSync(binary, { encoding: "utf8" }).trim().split(/\r?\n/u).map(value => value === "true");
assert.deepEqual(gaps, coverage.map(row => row.usesDefault));
console.log(JSON.stringify({ fontCases: fixture.length, coverageCases: coverage.length, catalog: [...named], missing: fixture.filter(row => row.missing).map(row => row.family) }));
