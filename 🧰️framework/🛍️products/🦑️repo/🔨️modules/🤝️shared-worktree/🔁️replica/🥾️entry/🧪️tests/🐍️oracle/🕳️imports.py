"""🐍️ Independent oracle of the relative imports of a source text: plays the language-agnostic fixture with the Python standard library only and prints one JSON row per case.
@see ../🧫️fixtures/🕳️imports.json
"""
import json,os,re
HERE=os.path.dirname(os.path.abspath(__file__))
CASES=json.load(open(os.path.join(HERE,"..","🧫️fixtures","🕳️imports.json"),encoding="utf-8"))["relativeImports"]
STATIC=re.compile(r"""^[ \t]*(?:import|export)(?:\s+(?!type\b)|\s*(?=[{*]))[^"';]*?\bfrom\s*["'](\.{1,2}/[^"']+)["']|^[ \t]*import\s*["'](\.{1,2}/[^"']+)["']""",re.M)
DYNAMIC=re.compile(r"""\bimport\s*\(\s*["'](\.{1,2}/[^"']+)["']""")
print(json.dumps([[{"path":m.group(1) or m.group(2),"static":True} for m in STATIC.finditer(c["text"])]+[{"path":m.group(1),"static":False} for m in DYNAMIC.finditer(c["text"])] for c in CASES]))
