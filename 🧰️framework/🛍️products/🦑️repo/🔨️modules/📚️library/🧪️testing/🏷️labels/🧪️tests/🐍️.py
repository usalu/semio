"""🐍️ Independent oracle of the label vectors: walks every reference by the schema's own rules and prints the cases that disagree."""
import json, pathlib, re, sys

here = pathlib.Path(__file__).parent
schema = json.loads((here.parent / "🧬️schema" / "🔣️.json").read_text())
policy = schema["definitions"]["Policy"]["const"]
pattern = re.compile(schema["definitions"]["Reference"]["pattern"])
vectors = json.loads((here / "🔣️.json").read_text())

def tree(name, language):
    source = vectors["catalogues"].get(name)
    if source is None: return None
    return source[language] if source["perLanguage"] else source["tree"]

def resolve(reference, language, terminology):
    if not pattern.fullmatch(reference): return None
    name, path = reference.split(":", 1)
    node = tree(name, language)
    if node is None: return None
    for select, key in re.findall(r"\[([^\]]+)\]|([^.\[\]]+)", path):
        if select:
            node = next((row for row in node if isinstance(row, dict) and any(row.get(k) == select for k in policy["selectorKeys"])), None) if isinstance(node, list) else node.get(select) if isinstance(node, dict) else None
        else:
            node = node.get(key) if isinstance(node, dict) else None
        if node is None: return None
    while isinstance(node, dict):
        key = next((k for k in [language, terminology, *policy["wrappers"]] if k in node), None)
        if key is None: return None
        node = node[key]
    return node if isinstance(node, str) and node.strip() else None

failures = []
for case in vectors["cases"]:
    for terminology in policy["terminologies"]:
        expected = case.get(terminology, case["normal"])
        for language in policy["languages"]:
            want = None if expected is None else expected[language]
            if resolve(case["reference"], language, terminology) != want: failures.append([case["reference"], language, terminology])
failures += [value for value in vectors["invalid"] if pattern.fullmatch(value)]
print(json.dumps({"failures": failures}))
sys.exit(1 if failures else 0)
