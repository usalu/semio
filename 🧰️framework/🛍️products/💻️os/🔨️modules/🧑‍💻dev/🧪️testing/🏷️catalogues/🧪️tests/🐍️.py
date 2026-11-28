"""🐍️ Independent oracle of the Rust catalogue readers: tokenizes every terminology row and example module with Python's own string-literal parser (`ast.literal_eval`) and prints both trees as JSON for the TypeScript readers to match."""
import ast, json, pathlib, re, sys

root = pathlib.Path(sys.argv[1])
vectors = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🔣️.json").read_text())
literal = r'"(?:[^"\\]|\\.)*"'
terms = {}
for line in (root / vectors["oracle"]["terminology"]).read_text().splitlines():
    head, _, rest = line.strip().partition(":")
    if not re.fullmatch(r"[a-z][a-z0-9_]*", head) or not rest.strip().startswith("native_en"): continue
    pairs = dict((name, ast.literal_eval(value)) for name, value in re.findall(r"(native_en|native_de|reuse_en|reuse_de)\s+(" + literal + ")", rest))
    terms[head] = {"native": {"en": pairs["native_en"], "de": pairs["native_de"]}, "reuse": {"en": pairs["reuse_en"], "de": pairs["reuse_de"]}}
examples = []
for module in sorted((root / vectors["oracle"]["examples"]).glob("*/🦀️.rs")):
    text = module.read_text()
    ident = re.search(r"pub const ID: &str = (" + literal + ");", text)
    label = re.search(r"LocalizedLabel::native\((" + literal + r"),\s*(" + literal + r")\)", text[text.find("fn label()"):]) if "fn label()" in text else None
    if ident and label: examples.append({"id": ast.literal_eval(ident.group(1)), "label": {"native": {"en": ast.literal_eval(label.group(1)), "de": ast.literal_eval(label.group(2))}}})
print(json.dumps({"terminology": terms, "examples": sorted(examples, key=lambda row: row["id"])}, ensure_ascii=False))
