"""🔌️ Puts the comment rule into the statutes crate. Without a target nothing is written: `--check` (the default) only reads, `--apply` writes the live tree, `--overlay DIR` writes patched copies there."""
import argparse
import json
import re
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPOSITORY = next(p for p in HERE.parents if (p / "🧰️framework").is_dir())
BASE = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📜️statutes"
parser = argparse.ArgumentParser(allow_abbrev=False)
choice = parser.add_mutually_exclusive_group()
choice.add_argument("--check", action="store_true")
choice.add_argument("--apply", action="store_true")
choice.add_argument("--overlay", type=Path, metavar="DIR")
args = parser.parse_args()
TARGET = REPOSITORY if args.apply else args.overlay
changed = {}


def read(name):
    return changed.get(name) or (REPOSITORY / BASE / name).read_text(encoding="utf-8")


def put(name, old, new, marker):
    text = read(name)
    if marker in text:
        return
    if text.count(old) != 1:
        raise SystemExit(f"{name}: anchor {old!r} found {text.count(old)} times")
    changed[name] = text.replace(old, new)


module = "📏️rules/💬️comments/🦀️.rs"
if not (REPOSITORY / BASE / module).exists():
    changed[module] = (HERE / "comments.rs").read_text(encoding="utf-8")

rules = "📏️rules/🦀️.rs"
put(rules, '#[path = "📤️imports/🦀️.rs"]', '#[path = "💬️comments/🦀️.rs"]\nmod comments;\npub use comments::CommentRule;\n#[path = "📤️imports/🦀️.rs"]', "mod comments;")
put(rules, "    ImportBoundary(ImportBoundaryRule),\n}", "    ImportBoundary(ImportBoundaryRule),\n    Comment(CommentRule),\n}", "Comment(CommentRule)")
put("🔎️scan/🦀️.rs", "            Rule::Codepoint(rule) => findings.extend(rule.check(path, content)),\n", "            Rule::Codepoint(rule) => findings.extend(rule.check(path, content)),\n            Rule::Comment(rule) => findings.extend(rule.check(path, content)),\n", "Rule::Comment(rule)")
put("🦀️.rs", "pub use rule_data::{rules, CodepointRule, ", "pub use rule_data::{rules, CodepointRule, CommentRule, ", "CommentRule")

catalog = "🧬️schema/🔣️statutes.json"
rule = (HERE / "rule.json").read_text(encoding="utf-8").strip()
put(catalog, '  "rules": [\n', f'  "rules": [\n    {rule},\n', '"kind":"comment"')
messages = {
    "code/comment/block": {"en": {"summary": "A block comment inside a definition in {path}:{line}", "reason": "A definition explains itself; what it needs to say belongs in its docstring", "solution": "Move the text into the docstring or remove it"}, "de": {"summary": "Ein Blockkommentar innerhalb einer Definition in {path}:{line}", "reason": "Eine Definition erklärt sich selbst; was sie sagen muss, gehört in ihren Docstring", "solution": "Den Text in den Docstring verschieben oder entfernen"}},
    "code/comment/inline": {"en": {"summary": "A line comment inside a definition in {path}:{line}", "reason": "A definition explains itself; what it needs to say belongs in its docstring", "solution": "Move the text into the docstring or remove it"}, "de": {"summary": "Ein Zeilenkommentar innerhalb einer Definition in {path}:{line}", "reason": "Eine Definition erklärt sich selbst; was sie sagen muss, gehört in ihren Docstring", "solution": "Den Text in den Docstring verschieben oder entfernen"}},
}
lines = "".join(f"    {json.dumps(key)}: {json.dumps(value, ensure_ascii=False)},\n" for key, value in messages.items())
put(catalog, '  "messages": {\n', '  "messages": {\n' + lines, '"code/comment/inline": {"en"')
text = read(catalog)
text = re.sub(r'"pending": \[[^\]]*\]', '"pending": []', text)
for old, new in (("Inline comments are forbidden", "Line comments inside definitions are forbidden"), ("Block comments are forbidden", "Block comments inside definitions are forbidden"), ("Remove inline comment", "Move the comment into the docstring or remove it"), ("Remove block comment", "Move the comment into the docstring or remove it")):
    text = text.replace(f'"{old}"', f'"{new}"')
for kind in ("code/comment/inline", "code/comment/block"):
    text, hits = re.subn(rf'("kind": "{kind}",[^}}]*?"autofixable": )true', r"\1false", text)
    if hits == 0 and not re.search(rf'"kind": "{kind}",[^}}]*?"autofixable": false', text):
        raise SystemExit(f"{catalog}: no statute entry for {kind}")
if text != (REPOSITORY / BASE / catalog).read_text(encoding="utf-8"):
    json.loads(text)
    changed[catalog] = text

vectors = "🧪️tests/🧫️fixtures/📏️rule-findings/🔣️vectors.json"
cases = json.loads((HERE / "cases.json").read_text(encoding="utf-8"))
block = ' "comment": [\n' + ",\n".join("  " + json.dumps(case, ensure_ascii=False) for case in cases) + "\n ],\n"
put(vectors, '{\n "taxonomy"', "{\n" + block + ' "taxonomy"', ' "comment": [')

tests = "🧪️tests/📏️rule-findings/🦀️.rs"
anchor = "#[test]\nfn every_finding_is_told_in_every_language() {"
put(tests, anchor, (HERE / "test.rs").read_text(encoding="utf-8") + anchor, "every_comment_vector_is_answered")

oracle = "🔮️oracles/🐍️.py"
main = 'if __name__ == "__main__":'
put(oracle, main, (HERE / "oracle.py").read_text(encoding="utf-8") + main, "def comment(case):")
put(oracle, '"import-boundary": import_boundary}', '"import-boundary": import_boundary, "comment": comment}', '"comment": comment}')
put(oracle, "import ast\nimport json\nimport re\n", "import ast\nimport io\nimport json\nimport re\nimport tokenize\n", "import tokenize")

compiler = "🧪️tests/💬️comment-rule/🟦️.ts"
if not (REPOSITORY / BASE / compiler).exists():
    changed[compiler] = (HERE / "oracle.ts").read_text(encoding="utf-8")

go = "🧪️tests/🧵️scan-comments/🐹️.go"
if "TestCommentVectorsAgainstGoScanner" not in read(go):
    text = read(go)
    for package, line in (("encoding/json", '\tjson "encoding/json"\n'), ("fmt", '\tfmt "fmt"\n'), ("os", '\tos "os"\n')):
        if f'"{package}"' not in text:
            text = text.replace("import (\n", "import (\n" + line, 1)
    changed[go] = text + (HERE / "oracle_test.go").read_text(encoding="utf-8")

for info in ("../📐️model/📦️packages/🐹️go/📊️statute-info-table/🐹️.go", "../💻️client/⌨️cli/📜️statutes/🐹️.go"):
    table = read(info)
    for name, noun in (("Inline", "Line"), ("Block", "Block")):
        pattern = rf'(BreachCodeComment{name}: +\{{[^}}]*?Reason: +)"[^"]*"([^}}]*?Solution: +)"[^"]*"([^}}]*?Autofixable: +)\w+'
        table, hits = re.subn(pattern, rf'\1"{noun} comments inside definitions are forbidden"\2"Move the comment into the docstring or remove it"\3false', table, count=1)
        if hits != 1:
            raise SystemExit(f"{info}: no entry for {name}")
    if table != (REPOSITORY / BASE / info).read_text(encoding="utf-8"):
        changed[info] = table

print(("changed " if TARGET else "would change ") + f"{len(changed)} files")
for name, text in changed.items():
    print(f"  {BASE}/{name}")
    if TARGET:
        path = TARGET / BASE / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
