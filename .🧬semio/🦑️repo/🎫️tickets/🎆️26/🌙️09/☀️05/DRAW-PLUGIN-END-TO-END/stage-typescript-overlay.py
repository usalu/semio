from pathlib import Path
import json
import re
import sys

ticket=Path(__file__).parent.resolve()
destination,*patches=sys.argv[1:]
helper=(ticket/"check-staged-draw-graph.py").read_text()
scope={"Path":Path,"re":re,"staged":{}}
exec(helper[helper.index("def changed_files(patch):"):helper.index("for patch in patches:")],scope)
for patch in patches:
    scope["changed_files"](Path(patch).read_text())
files={str(path):text for path,text in scope["staged"].items() if path.suffix in ([".rs", ".toml"] if __import__("os").environ.get("DRAW_GRAPH_RUST_FILES") == "1" else [".ts", ".tsx", ".json"])}
Path(destination).write_text(json.dumps(files,ensure_ascii=False))
print(f"{len(files)} virtual TypeScript inputs")
