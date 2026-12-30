"""✂️ Drops six statutes, adds `code/definition/missing-emoji`, counts any licence line and finds docstrings above attributes (Rust, catalogue, fixtures).

Run after `go.py`, which writes the shared fixtures. Without a flag (or `--check`) it only reads; `--apply` writes the live tree; `--overlay DIR` writes patched copies below DIR."""

import argparse
import json
import re
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = next(parent for parent in HERE.parents if (parent / "🧰️framework").is_dir())
M = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
S = M + "📜️statutes/"
L = M + "🗣️languages/"
DROPPED = ["code/section/orphan-definition", "code/definition/missing-summary", "code/definition/missing-requirements", "code/file/missing-header-region", "code/file/missing-contributors", "code/requirements/implementation-syntax"]
NEW = "code/definition/missing-emoji"

parser = argparse.ArgumentParser(allow_abbrev=False)
choice = parser.add_mutually_exclusive_group()
choice.add_argument("--check", action="store_true")
choice.add_argument("--apply", action="store_true")
choice.add_argument("--overlay", type=Path, metavar="DIR")
args = parser.parse_args()
TARGET = ROOT if args.apply else args.overlay
changed = {}


def read(name):
    return changed[name] if name in changed else (ROOT / name).read_text(encoding="utf-8")


def fail(name, what):
    raise SystemExit(f"{name}: {what}")


def put(name, old, new, done=None):
    """🔁️ Replaces the one occurrence of `old`; nothing to do when `done` (or `new`) already stands."""
    text = read(name)
    if (done or new) and (done or new) in text and old not in text:
        return
    if text.count(old) != 1:
        fail(name, f"anchor found {text.count(old)} times: {old[:90]!r}")
    changed[name] = text.replace(old, new)


def cut(name, signature):
    """🪓️ Removes the top-level item whose first line contains `signature`, with its docstring and attributes."""
    lines = read(name).split("\n")
    hits = [at for at, line in enumerate(lines) if signature in line and not line.startswith((" ", "\t"))]
    if not hits:
        return
    if len(hits) != 1:
        fail(name, f"{signature!r} found {len(hits)} times")
    start = end = hits[0]
    while start and lines[start - 1].startswith(("///", "#[")):
        start -= 1
    if not lines[end].endswith((";", "}")):
        while lines[end] not in ("}", "];", "};"):
            end += 1
    end += 1
    if end < len(lines) and not lines[end] and (not start or not lines[start - 1]):
        end += 1
    changed[name] = "\n".join(lines[:start] + lines[end:])


def cut_between(name, first, following):
    """🔪️ Removes everything from the line holding `first` up to the line holding `following`."""
    text = read(name)
    if first not in text:
        return
    start = text.rindex("\n", 0, text.index(first)) + 1
    end = text.rindex("\n", 0, text.index(following, start)) + 1
    changed[name] = text[:start] + text[end:]


analyze = S + "🔍️analyze/🦀️.rs"
put(analyze, "use super::{contributor_line, create_breach, filter_ignored, has_implementation_syntax, is_spec_text, is_test_or_benchmark_file, policy_section_end_match, policy_section_start_match, requires_definition_requirements, Breach, SourceSet, Statute};\nuse semio_framework_repo_languages as languages;\nuse std::collections::BTreeMap;\n",
    "use super::{contributor_line, create_breach, filter_ignored, is_exported_definition, is_spec_text, is_test_or_benchmark_file, policy_section_end_match, policy_section_start_match, Breach, SourceSet, Statute};\nuse semio_framework_repo_languages as languages;\n")
put(analyze, '//! 🔍️ Analysis: header, section, orphan, definition and requirement policies over a source set.', '//! 🔍️ Analysis: header, section and definition policies over a source set.')
put(analyze, 'const AGPL_MARKERS: [&str; 3] = ["GNU Affero General Public License", "AGPL", "https://www.gnu.org/licenses/"];',
    '/// ⚖️ What makes a header line a licence line, whichever licence it names.\nconst LICENSE_MARKERS: [&str; 9] = ["SPDX-License-Identifier", "Licensed under", "General Public License", "AGPL", "LGPL", "https://www.gnu.org/licenses/", "MIT License", "Apache License", "Mozilla Public License"];')
if "AGPL_MARKERS" in read(analyze):
    changed[analyze] = read(analyze).replace("AGPL_MARKERS", "LICENSE_MARKERS")
put(analyze, "    breachs.extend(section_policy(sources));\n    breachs.extend(requirements_policy(sources));\n", "    breachs.extend(section_policy(sources));\n")
put(analyze, "/// 🧲️ The header-region breaches of every source: missing region, contributors, license and summary.", "/// 🧲️ The header-region breaches of every source that has one: license and summary.")
put(analyze, '''        let Some(header) = find_header(&sections) else {
            breachs.push(create_breach(&format!("Missing header region in {file}"), Statute::from("code/file/missing-header-region"), file, 0, 0, ""));
            continue;
        };
''', "        let Some(header) = find_header(&sections) else { continue };\n")
cut_between(analyze, "let has_contributors =", "let has_license =")
put(analyze, "        breachs.extend(orphan_breachs(file, &lines, &sections, language, prefix));\n", "", done="breachs.extend(definition_breachs(")
cut(analyze, "fn mark_covered(")
cut(analyze, "struct OrphanRange {")
cut(analyze, "fn orphan_breachs(")
cut_between(analyze, "/// 📐️ The implementation-syntax breaches", "//#endregion 🔍️Analyze")

text = read(analyze)
if "has_summary: bool,\n    has_requirements: bool," in text:
    text = text.replace("struct DocState {\n    has_summary: bool,\n    has_requirements: bool,\n    is_native: bool,\n}\n", '''/// 📝️ What stands above or in a definition: the topmost text line of its documentation and whether it has the native form.
struct DocState {
    first: Option<String>,
    is_native: bool,
}
''')
    text = text.replace("DocState { has_summary: false, has_requirements: false, is_native: true }", "DocState { first: None, is_native: true }")
    text = text.replace("DocState { has_summary: false, has_requirements: false, is_native: false }", "DocState { first: None, is_native: false }")
    head, python = text.split("fn scan_python_docstring(", 1)
    for part in ("head", "python"):
        value = head if part == "head" else python
        record = (lambda word: f"state.first = Some({word}.to_string());") if part == "head" else (lambda word: f"state.first.get_or_insert_with(|| {word}.to_string());")
        value = re.sub(r"if is_spec_text\(&?(\w+)\) \{\s*state\.has_requirements = true;\s*\} else \{\s*state\.has_summary = true;\s*\}", lambda found: record(found[1]), value)
        if part == "head":
            head = value
        else:
            python = value
    text = head + "fn scan_python_docstring(" + python
    start = text.index("        let prev_index = def.start - 2;\n        let mut state = DocState")
    text = text[:start] + "        let top = attributed_start(lines, def.start, lang_name);\n        let prev_index = noted_start(lines, top, lang_name) - 2;\n        let mut state = DocState" + text[start + len("        let prev_index = def.start - 2;\n        let mut state = DocState"):]
    text = text.replace("let mut index = def.start - 2;\n                while index >= 0 {", "let mut index = top - 2;\n                while index >= 0 {", 1)
    text = text.replace("scan_leading_comments(lines, def.start, prefix, &mut state);", "scan_leading_comments(lines, top, prefix, &mut state);")
    text = text.replace("if !state.is_native && (state.has_summary || state.has_requirements) {", "if !state.is_native && state.first.is_some() {")
    tail_start = text.index("        if !state.has_summary {\n            breachs.push(create_breach(\n                &format!(\"Definition")
    tail_end = text.index("    breachs\n}\n", tail_start)
    text = text[:tail_start] + '''        if state.is_native && state.first.as_deref().is_some_and(|first| !starts_with_emoji(first)) && is_exported_definition(def_line, &def.name, lang_name) {
            breachs.push(create_breach(
                &format!("Docstring of exported definition \\"{}\\" does not start with an emoji in {file}:{}", def.name, def.start),
                Statute::from("code/definition/missing-emoji"),
                &format!("{file}::{}", def.name),
                def.start,
                0,
                &def.name,
            ));
        }
    }
''' + text[tail_end:]
    text = text.replace("fn definition_breachs(", '''/// 🏷️ The line on which the definition on `start` begins once the attributes standing directly above it are counted in.
fn attributed_start(lines: &[&str], start: i64, language: &str) -> i64 {
    let opener = match language {
        "rust" => "#[",
        "typescript" | "python" => "@",
        "csharp" => "[",
        _ => return start,
    };
    let mut first = start;
    while first >= 2 {
        let mut index = (first - 2) as usize;
        if !lines[index].trim().starts_with(opener) {
            if !lines[index].trim().ends_with([']', ')']) {
                break;
            }
            let floor = index.saturating_sub(39);
            let mut open = 0i64;
            loop {
                let line = lines[index].trim();
                open += line.matches([')', ']']).count() as i64 - line.matches(['(', '[']).count() as i64;
                if open <= 0 || index == floor {
                    break;
                }
                index -= 1;
            }
            if open > 0 || !lines[index].trim().starts_with(opener) {
                break;
            }
        }
        first = index as i64 + 1;
    }
    first
}

/// 😀️ Whether a docstring line opens with a pictograph, the forms a variation selector turns into one included.
fn starts_with_emoji(text: &str) -> bool {
    let mut characters = text.chars();
    characters.next().is_some_and(|first| ('\\u{1F000}'..='\\u{1FAFF}').contains(&first)) || matches!(characters.next(), Some('\\u{FE0F}' | '\\u{20E3}')) || !languages::extract_entity_emoji(text).0.is_empty()
}

/// 🔖️ Whether a comment marks a region, which documents nothing.
fn is_region_comment(line: &str, prefix: &str) -> bool {
    let text = line.strip_prefix(prefix).unwrap_or(line).trim_start();
    ["#region", "#endregion", "region ", "endregion"].iter().any(|marker| text.starts_with(marker))
}

/// 🗒️ Steps over the plain comments and further attributes between a documentation comment and its definition.
fn noted_start(lines: &[&str], mut top: i64, language: &str) -> i64 {
    if !matches!(language, "rust" | "csharp" | "typescript") {
        return top;
    }
    while top >= 2 {
        let text = lines[top as usize - 2].trim();
        if !text.starts_with("//") || text.starts_with("///") || is_region_comment(text, "//") {
            break;
        }
        top = attributed_start(lines, top - 1, language);
    }
    top
}

fn definition_breachs(''', 1)
    region_break = "let Some(rest) = line.strip_prefix(prefix) else { break };"
    if text.count(region_break) != 2:
        fail(analyze, "expected the two comment scans that must stop at a region marker")
    text = text.replace(region_break, "let Some(rest) = line.strip_prefix(prefix).filter(|_| !is_region_comment(line, prefix)) else { break };")
    if "has_summary: false" in text or "state.has_" in text:
        fail(analyze, "a scanner still keeps the old flags outside the header policy")
    changed[analyze] = text

sources = S + "🗂️sources/🦀️.rs"
cut(sources, "const DEFINITION_MODIFIER_WORDS")
cut(sources, "fn strip_definition_modifier_words(")
cut(sources, "fn requires_definition_requirements(")
if "fn is_exported_definition(" not in read(sources):
    put(sources, "pub(super) fn policy_section_start_match(", '''/// 📤️ Whether the definition on `line` is visible outside its file.
pub(super) fn is_exported_definition(line: &str, name: &str, lang_name: &str) -> bool {
    match lang_name {
        "rust" => line.trim_start().starts_with("pub "),
        "typescript" => line.trim_start().starts_with("export "),
        "csharp" => line.trim_start().starts_with("public "),
        "go" => name.starts_with(char::is_uppercase),
        "python" => !line.starts_with([' ', '\\t']) && !name.starts_with('_'),
        _ => false,
    }
}

pub(super) fn policy_section_start_match(''', done="fn is_exported_definition(")

put(sources, "use serde::{Deserialize, Serialize};\n", "use semio_framework_repo_discovery::owner_markers::strip_emoji;\nuse serde::{Deserialize, Serialize};\n", done="owner_markers::strip_emoji")
put(sources, "pub(super) fn is_test_or_benchmark_file(", '''/// 🗂️ Folder names, leading emoji stripped, whose files are tests, benchmarks or fixtures.
const TEST_FOLDERS: [&str; 4] = ["tests", "test", "benchmark", "fixtures"];

pub(super) fn is_test_or_benchmark_file(''', done="const TEST_FOLDERS")
text = read(sources)
if 'normalized.contains("/tests/")' in text:
    start = text.index('    if normalized.contains("/tests/")')
    end = text.index("    name.ends_with(\"_test.go\")", start)
    changed[sources] = text[:start] + '''    let folders = normalized.rsplit_once('/').map_or("", |(folders, _)| folders);
    if folders.split('/').map(strip_emoji).any(|folder| TEST_FOLDERS.contains(&folder.as_str()) || [".tests", ".test", ".benchmark"].iter().any(|suffix| folder.ends_with(suffix))) {
        return true;
    }
''' + text[end:]

spec = S + "📐️specification-text/🦀️.rs"
put(spec, "//! 📐️ Specification text: spec keyword detection and the implementation-syntax leak scan.", "//! 📐️ Specification text: spec keyword and contributor line detection.")
for signature in ("fn backtick_pair(", "fn qualified_call_at(", "fn bare_call_at(", "fn has_implementation_syntax("):
    cut(spec, signature)

lib = S + "🦀️.rs"
put(lib, "pub use specification_text::{has_implementation_syntax, is_spec_text};", "pub use specification_text::is_spec_text;")
put(lib, "use sources::{is_test_or_benchmark_file, policy_section_end_match, policy_section_start_match, requires_definition_requirements};", "use sources::{is_exported_definition, is_test_or_benchmark_file, policy_section_end_match, policy_section_start_match};")

unit = S + "🧪️tests/🔬️unit/🦀️.rs"
for signature in ("fn every_implementation_syntax_vector_matches", "fn a_definition_head_needs_requirements_per_language("):
    cut(unit, signature)
put(unit, "//#endregion 🗂️Sources\n", '''
#[test]
fn every_licence_and_docstring_case_raises_exactly_its_statutes() {
    let vectors = fixture("📖️definition-docstrings/🔣️vectors.json");
    let kinds: Vec<&str> = rows(&vectors, "kinds").iter().map(|kind| kind.as_str().expect("kind")).collect();
    for case in rows(&vectors, "cases") {
        let sources = SourceSet::new(vec![SourceFile { path: text(case, "file").to_string(), content: text(case, "content").to_string() }]);
        let mut raised: Vec<String> = analyze(&sources).into_iter().filter(|breach| kinds.contains(&breach.kind.0.as_str())).map(|breach| format!("{}:{}", breach.kind.0, breach.line)).collect();
        raised.sort();
        let expected: Vec<&str> = rows(case, "breaches").iter().map(|breach| breach.as_str().expect("breach")).collect();
        assert_eq!(raised, expected, "{}", text(case, "name"));
    }
}
//#endregion 🗂️Sources
''', done="fn every_licence_and_docstring_case")

put(unit, '"A\\\\B\\\\widget.stories.tsx", "a/x.requirements.ts"]', '"A\\\\B\\\\widget.stories.tsx", "a/x.requirements.ts", "a/🧪️tests/🔬️unit/🦀️.rs", "a/🧫️fixtures/🟦️.ts", "tests/x.py"]')
put(unit, '"a/protests.ts", "src/main.rs"]', '"a/protests.ts", "src/main.rs", "a/🏁️contests/🦀️.rs"]')

put(lib, "pub use analyze::{analyze, header_policy, requirements_policy, section_policy};", "pub use analyze::{analyze, header_policy, section_policy};")
put(unit, "fn analysis_is_the_header_section_and_requirements_policies_in_that_order() {", "fn analysis_is_the_header_and_section_policies_in_that_order() {")
put(unit, "for policy in [header_policy, section_policy, requirements_policy] {", "for policy in [header_policy, section_policy] {")

scan = S + "🧪️tests/🔎️scan/🦀️.rs"
put(scan, 'write("📦️a/🦀️.rs", "use serde::X;\\n");', 'write("📦️a/🦀️.rs", "// #region Header\\n//! 📦️ X.\\n// #endregion Header\\nuse serde::X;\\n");')
if "code/file/missing-header-region" in read(scan):
    changed[scan] = read(scan).replace("code/file/missing-header-region", "code/file/missing-license")

catalogue = S + "🧬️schema/🔣️statutes.json"
text = read(catalogue)
for kind in DROPPED:
    name = re.escape(kind)
    text = re.sub(r'\n    \{\n      "kind": "' + name + r'",\n(?:      [^\n]*\n)*?    \},?', "", text)
    text = re.sub(r'\n    "' + name + r'": \{"en": [^\n]*\},?', "", text)
    text = re.sub(r'\n[ \t]*"' + name + r'",?(?=\n)', "", text)
text = re.sub(r'\n        \{\n          "name": "Requirements",\n          "description": "Specification content breachs",\n(?:          [^\n]*\n|            [^\n]*\n)*?        \},?', "", text)
text = re.sub(r",(\s*[\]}])", r"\1", text)
if f'"kind": "{NEW}"' not in text:
    entry = f'''    {{
      "kind": "{NEW}",
      "policyId": "code",
      "priority": "low",
      "reason": "An exported definition's docstring starts with an emoji",
      "solution": "Start the docstring with a fitting emoji",
      "autofixable": false
    }},
'''
    anchor = '    {\n      "kind": "code/definition/missing-docs",'
    if text.count(anchor) != 1:
        fail(catalogue, "no single missing-docs statute to put the new one before")
    text = text.replace(anchor, entry + anchor)
    group = re.search(r'"code/definition/missing-docs"', text[text.index('"policies"') :])
    if not group:
        fail(catalogue, "the Definition group does not list missing-docs")
    at = text.index('"policies"') + group.start()
    text = text[:at] + f'"{NEW}",\n' + " " * (at - text.rindex("\n", 0, at) - 1) + text[at:]
    message = {
        "en": {"summary": "The docstring of an exported definition does not start with an emoji in {path}:{line}", "reason": "An exported definition's docstring starts with an emoji", "solution": "Start the docstring with a fitting emoji"},
        "de": {"summary": "Der Docstring einer exportierten Definition beginnt nicht mit einem Emoji in {path}:{line}", "reason": "Der Docstring einer exportierten Definition beginnt mit einem Emoji", "solution": "Den Docstring mit einem passenden Emoji beginnen"},
    }
    text = text.replace('  "messages": {\n', '  "messages": {\n' + f'    "{NEW}": {json.dumps(message, ensure_ascii=False)},\n', 1)
data = json.loads(text)
left = [kind for kind in DROPPED if f'"{kind}"' in text]
if left or NEW not in data["messages"]:
    fail(catalogue, f"still named: {left}")
if text != (ROOT / catalogue).read_text(encoding="utf-8"):
    changed[catalogue] = text

table = L + "🗂️language-table/🦀️.rs"
cut(table, "pub enum OrphanDefinitions {")
cut(table, "fn orphan_none()")
put(table, '    #[serde(default = "orphan_none")]\n    pub orphan_definitions: OrphanDefinitions,\n', "", done="pub aux_patterns")
parsing = L + "🧷️definition-parsing/🦀️.rs"
cut(parsing, "pub fn extra_orphan_definitions(")
for name in (table, parsing, L + "🦀️.rs"):
    value = read(name)
    cleaned = re.sub(r"\bOrphanDefinitions, |, OrphanDefinitions\b|\bextra_orphan_definitions, |, extra_orphan_definitions\b", "", value)
    if cleaned != value:
        changed[name] = cleaned
for name, pattern in ((L + "🧬️schema/🔣️languages.json", r'\n[ \t]*"orphanDefinitions": "\w+",?'), (L + "🧬️schema/🔣️.json", r'\n        "orphanDefinitions": \{\n(?:          [^\n]*\n)*?        \},?')):
    value = read(name)
    cleaned = re.sub(r",(\s*[\]}])", r"\1", re.sub(pattern, "", value))
    cleaned = re.sub(r'\n[ \t]*"orphanDefinitions",?(?=\n)', "", cleaned)
    json.loads(cleaned)
    if cleaned != value:
        changed[name] = cleaned

taxonomy = M + "📚️library/🔣️taxonomy.json"
for folder in ("🏪️autofix-requirements", "📝️autofix-summary"):
    line = f'        "{folder}",\n'
    if line in read(taxonomy):
        put(taxonomy, line, "", done="📑️autofix-docstring")

print(("changed " if TARGET else "would change ") + f"{len(changed)} files")
for name, value in changed.items():
    print(f"  {name}")
    if TARGET:
        (TARGET / name).parent.mkdir(parents=True, exist_ok=True)
        (TARGET / name).write_text(value, encoding="utf-8")
