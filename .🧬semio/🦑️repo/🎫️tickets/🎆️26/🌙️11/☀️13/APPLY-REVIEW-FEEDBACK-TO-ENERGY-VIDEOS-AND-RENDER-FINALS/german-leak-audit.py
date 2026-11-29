"""Usage: german-leak-audit.py <energy-root>   lists string literals of the clip sources that look German and are not the German side of a tr(en, de) call, a NARRATION clause or a de/en keyed table (static check for German text in an English render)."""
import ast
import re
import sys
from pathlib import Path

GERMAN = re.compile(r"[äöüÄÖÜß]|\b(und|der|die|das|nicht|mit|für|ein|eine|wird|werden|oder|bei|von|zum|zur|auf|aus|dem|den|des|im|ist|sind|Wärme|Lüftung|Heizung|Kühlung|Energie|Wert|Bilanz|Gewinn|Verlust|Fenster|Wand|Dach|Raum)\b")
root = Path(sys.argv[1])
for path in sorted(root.rglob("*.py")):
    if any(part in {"🧪️tests", "node_modules"} for part in path.parts) or "🔊️speech" in path.parts or "🖼️posters" in path.parts:
        continue
    try:
        tree = ast.parse(path.read_text(encoding="utf-8"))
    except SyntaxError:
        continue
    parents = {child: node for node in ast.walk(tree) for child in ast.iter_child_nodes(node)}
    docstrings = {node.body[0].value for node in ast.walk(tree) if isinstance(node, (ast.FunctionDef, ast.ClassDef, ast.Module)) and node.body and isinstance(node.body[0], ast.Expr) and isinstance(getattr(node.body[0], "value", None), ast.Constant)}
    for node in ast.walk(tree):
        if not (isinstance(node, ast.Constant) and isinstance(node.value, str)) or node in docstrings or not GERMAN.search(node.value):
            continue
        parent = parents.get(node)
        if isinstance(parent, ast.Call) and getattr(parent.func, "id", getattr(parent.func, "attr", "")) in {"tr", "_tr"} and parent.args.index(node) >= 1 if isinstance(parent, ast.Call) and node in parent.args else False:
            continue
        chain, up = [], node
        while up in parents:
            up = parents[up]
            chain.append(up)
        if any(isinstance(item, (ast.Dict,)) and any(isinstance(key, ast.Constant) and key.value in {"de", "nameDe", "labelDe"} for key in item.keys) for item in chain):
            continue
        if any(isinstance(item, ast.Assign) and any(isinstance(t, ast.Name) and t.id in {"NARRATION", "NARRATION_ROWS"} for t in item.targets) for item in chain):
            continue
        if any(isinstance(item, ast.Call) and getattr(item.func, "id", getattr(item.func, "attr", "")) in {"tr", "_tr", "section_heading_tr"} for item in chain):
            continue
        text = node.value.replace("\n", " ")
        print(f"{path.relative_to(root)}:{node.lineno}: {text[:110]}")
