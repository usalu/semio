import json, os, runpy
here = os.path.dirname(__file__)
checker = runpy.run_path(os.path.join(here, "..", "🐍️check.py"))
for case in json.load(open(os.path.join(here, "attached-attributes.json"), encoding="utf-8")):
    parsed, _ = checker["parse_rust_text"](case["source"])
    assert [field[0] for field in parsed["Patch"][0]] == case["expected"]
print("attached attributes passed")
