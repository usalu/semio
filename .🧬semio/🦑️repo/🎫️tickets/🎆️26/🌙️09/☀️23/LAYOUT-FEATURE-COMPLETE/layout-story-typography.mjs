/** 🧾️ Compares story typography notice ordering with SQLite and counts per-story style resolution. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";

const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🚦️preflight";
const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🔬️unit/story-typography.json"), "utf8"));
const database = new Database(":memory:");
try {
  database.run("CREATE TABLE style (position INT, family TEXT, size REAL)");
  const insert = database.query("INSERT INTO style VALUES (?, ?, ?)");
  fixture.runs.forEach(([family, size], position) => insert.run(position, family, size));
  const rows = database.query(`WITH findings AS (
    SELECT position * 2 AS ord, 'size' AS kind, NULL AS family FROM style WHERE size < ?
    UNION ALL
    SELECT position * 2 + 1, 'font', family FROM style WHERE family NOT IN ('Layout Sans', 'Share Tech Mono')
  )
  SELECT kind, family FROM findings GROUP BY kind, family ORDER BY min(ord)`).all(fixture.minimumSize);
  assert.deepEqual(rows.map(({kind, family}) => [kind, family]), fixture.expected);
} finally {
  database.close();
}

const source = readFileSync(join(owner, "🦀️.rs"), "utf8");
const coverage = source.match(/^fn story_uses_default_style[\s\S]*?^\}/mu)?.[0];
assert.ok(coverage);
const helper = source.match(/^fn story_typography[\s\S]*?^\}/mu)?.[0];
const issue = source.match(/^enum TypographyIssue[\s\S]*?^\}/mu)?.[0];
const attachment = source.match(/let typography = [^\n]+or_insert_with\(\|\| story_typography\(&index, story\)\);/u)?.[0];
assert.equal(Boolean(helper && issue), Boolean(attachment));
const old = source.match(/let uses_default = \*default_styles\.entry[^\n]+\n\s*let styles = [\s\S]*?\.chain\(uses_default\.then_some\(\(None, None\)\)\);/u)?.[0];
assert.ok(attachment || old);
const generated = fileURLToPath(new URL("./🗑️generated/story-typography", import.meta.url));
mkdirSync(generated, { recursive: true });
const rust = join(generated, "fixture.rs");
const binary = join(generated, process.platform === "win32" ? "story-typography.exe" : "story-typography");
writeFileSync(rust, `
use std::{cell::Cell, collections::{HashMap, HashSet}};
struct TextStory { id: String, content: String, style_runs: Vec<StyleRun> }
struct StyleRun { start: u64, end: u64, paragraph_style_id: Option<String>, character_style_id: Option<String> }
struct PreflightIndex<'a> { styles: &'a [(&'a str, f64)], calls: Cell<usize> }
impl<'a> PreflightIndex<'a> {
    fn run_style(&self, paragraph: Option<&str>, _: Option<&str>) -> (&'a str, f64) {
        self.calls.set(self.calls.get() + 1);
        paragraph.map_or(("${fixture.defaultStyle[0]}", ${fixture.defaultStyle[1]}.0), |index| self.styles[index.parse::<usize>().unwrap()])
    }
}
fn font_family_index(family: &str) -> Option<usize> { matches!(family, "Layout Sans" | "Share Tech Mono").then_some(0) }
fn export_font_source(_: usize) -> Option<()> { Some(()) }
${coverage}
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
${issue || "enum TypographyIssue<'a> { Small, Missing(&'a str) }"}
${helper || ""}
fn main() {
    let n = ${fixture.runs.length * fixture.repeats};
    let styles = [${fixture.runs.map(([family,size]) => `(${JSON.stringify(family)}, ${size}.0)`).join(", ")}];
    let index = PreflightIndex { styles: &styles, calls: Cell::new(0) };
    let story = &TextStory {
        id: "shared".into(), content: "x".repeat(n),
        style_runs: (0..n as u64).map(|start| StyleRun {
            start, end: start + 1, paragraph_style_id: Some((start as usize % styles.len()).to_string()), character_style_id: None,
        }).collect(),
    };
    let mut story_styles = HashMap::<&str, Vec<TypographyIssue<'_>>>::new();
    let mut default_styles = HashMap::<&str, bool>::new();
    for placed in 0..${fixture.placementCount} {
        ${attachment || `${old}
        let mut findings = Vec::new();
        let mut seen = HashSet::new();
        for (paragraph, character) in styles {
            let (family, size) = index.run_style(paragraph, character);
            if size < ${fixture.minimumSize}.0 && seen.insert(TypographyIssue::Small) { findings.push(TypographyIssue::Small); }
            if font_family_index(family).and_then(export_font_source).is_none() && seen.insert(TypographyIssue::Missing(family)) { findings.push(TypographyIssue::Missing(family)); }
        }
        let typography = &findings;`}
        if placed == 0 {
            for finding in typography.iter() {
                match finding {
                    TypographyIssue::Small => println!("size"),
                    TypographyIssue::Missing(family) => println!("font\\t{family}"),
                }
            }
        }
    }
    println!("{}", index.calls.get());
}
`);
execFileSync("rustc", ["--edition=2024", "-Awarnings", rust, "-o", binary]);
const lines = execFileSync(binary, { encoding: "utf8" }).trim().split(/\r?\n/u);
const calls = Number(lines.pop());
assert.deepEqual(lines.map(line => {
  const [kind, family] = line.split("\t");
  return [kind, family ?? null];
}), fixture.expected);
assert.equal(calls, fixture.runs.length * fixture.repeats);
console.log(JSON.stringify({ placements: fixture.placementCount, styleRuns: fixture.runs.length * fixture.repeats, styleResolutions: calls }));
