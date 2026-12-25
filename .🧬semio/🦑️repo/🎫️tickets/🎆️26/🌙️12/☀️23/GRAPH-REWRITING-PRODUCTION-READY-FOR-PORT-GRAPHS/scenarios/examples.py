"""📖️ Independent reader of the two shipped Puzzle 2D examples (DSL text) as plain dictionaries."""
import re
from pathlib import Path

ROOT = next(p for p in Path(__file__).resolve().parents if (p / "✏️s").is_dir())
EXAMPLES = ROOT / "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples"
FILES = {"forest": "🌲️concrete-forest/🖼️assets/🌲️forest/🗣️.dsl.semio", "tower": "🏗️nakagin-capsule-tower/🖼️assets/🏢️tower/🗣️.dsl.semio"}
NODE = re.compile(r'^(?P<head>.*?) \[ (?P<handles>\{.*\}) \]$')
WORD = re.compile(r'"[^"]*"|\S+')
HANDLE = re.compile(r'\{ id="([^"]*)" handle-kind=("[^"]*"|\S+) angle=(\S+) radius=\S+ \}')
COLUMNS = "id nodeKind shape x y radius width height text iconKind root scale visible locked anchor".split()


def atom(word):
    return word[1:-1] if word.startswith('"') else word


def document(name):
    nodes, edges, rows, section = {}, {}, set(), None
    for line in (EXAMPLES / FILES[name]).read_text().splitlines():
        line = line.strip()
        if line.endswith("{") and (" [" in line or line.startswith("meta")):
            section = line.split()[0]
        elif line == "}":
            section = None
        elif section == "nodes":
            found = NODE.match(line)
            node = {key: atom(word) for key, word in zip(COLUMNS, WORD.findall(found["head"])) if word != "_"}
            for key in ("x", "y", "radius", "scale"):
                if key in node:
                    node[key] = float(node[key])
            node["handles"] = {}
            for handle, kind, angle in HANDLE.findall(found["handles"]):
                port = handle[len(node["id"]) + 1:] if handle.startswith(node["id"] + ":") else handle
                node["handles"][port] = {"id": handle, "kind": atom(kind), "angle": float(angle)}
            nodes[node["id"]] = node
        elif section == "edges":
            words = [atom(w) for w in WORD.findall(line)]
            edges[words[0]] = {"id": words[0], "source": words[1], "target": words[2], "kind": "" if words[3] == "_" else words[3]}
        elif section == "kind-compatibility":
            source, target, both = [atom(w) for w in WORD.findall(line)][:3]
            rows.add((source, target))
            if both == "true":
                rows.add((target, source))
    owner = {handle["id"]: (node["id"], port) for node in nodes.values() for port, handle in node["handles"].items()}
    for edge in edges.values():
        edge["source"], edge["target"] = owner[edge["source"]], owner[edge["target"]]
    return {"nodes": nodes, "edges": edges, "compatible": rows}
