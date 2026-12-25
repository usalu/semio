"""Writes the documents of the two shipped Puzzle 2D examples into the rewriting fixtures (a connected part of the capsule tower)."""
import json, re, sys
from pathlib import Path

ROOT = Path(__file__).resolve()
while not (ROOT / "✏️s").is_dir():
    ROOT = ROOT.parent
ANY = ROOT / "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any"
MODULE = ROOT / "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🔨️modules/♻️rewriting"
TOKEN = re.compile(r'"((?:[^"\\]|\\.)*)"|([\[\]{}])|([^\s\[\]{}"=]+)(=)?')

def tokens(line):
    for match in TOKEN.finditer(line):
        text, mark, word, assign = match.groups()
        if text is not None:
            yield ("text", text)
        elif mark:
            yield ("mark", mark)
        else:
            yield ("key" if assign else "word", word)

def value(kind, word):
    if kind == "text":
        return word
    if word in ("true", "false"):
        return word == "true"
    try:
        return float(word)
    except ValueError:
        return word

def handles(stream):
    rows, row, key = [], None, None
    for kind, word in stream:
        if (kind, word) == ("mark", "{"):
            row = {}
        elif (kind, word) == ("mark", "}"):
            rows.append(row)
        elif (kind, word) == ("mark", "]"):
            return rows
        elif kind == "key":
            key = camel(word)
        else:
            row[key] = value(kind, word)
    return rows

def camel(name):
    head, *tail = name.split("-")
    return head + "".join(part.title() for part in tail)

def parse(path):
    document = {"schema": "", "camera": {}, "nodes": [], "edges": [], "meta": {"kindCompatibility": []}}
    section, columns = None, []
    for line in path.read_text().splitlines():
        line = line.strip()
        if line.startswith("schema="):
            document["schema"] = line[7:]
        elif line.startswith("camera"):
            section = "camera"
        elif line.startswith("manifest-id="):
            document["meta"]["manifestId"] = line[12:]
        elif line.startswith(("meta", "}")) or not line:
            section = section if section != "camera" else None
        elif line.startswith(("nodes ", "edges ", "kind-compatibility ", "target-regions ")):
            section = line.split()[0]
            columns = [camel(column.split(":")[0]) for column in line[line.index("[") + 1 : line.index("]")].split()]
        elif section == "camera":
            document["camera"] = {k: float(v) for k, v in (pair.split("=") for pair in line.split())}
        elif section in ("nodes", "edges", "kind-compatibility"):
            stream = tokens(line)
            row = {}
            for column in columns:
                kind, word = next(stream)
                if column == "handles":
                    row[column] = handles(stream)
                elif (kind, word) != ("word", "_"):
                    row[column] = word if column in ("id", "source", "target", "nodeKind", "text", "iconKind") else value(kind, word)
            target = document["meta"]["kindCompatibility"] if section == "kind-compatibility" else document[section]
            target.append(row)
    return document

def tower_part(document):
    """The first storey tambour, the tambour above it and every node joined to either."""
    owner = {handle["id"]: node["id"] for node in document["nodes"] for handle in node["handles"]}
    first = next(node["id"] for node in document["nodes"] if node.get("nodeKind") == "First Storey Tambour")
    seeds = {first}
    for edge in document["edges"]:
        ends = {owner[edge["source"]], owner[edge["target"]]}
        other = next((n for n in ends - {first}), None)
        if first in ends and other and next(n for n in document["nodes"] if n["id"] == other).get("nodeKind") == "Tambour":
            seeds.add(other)
    keep = set(seeds)
    for edge in document["edges"]:
        ends = {owner[edge["source"]], owner[edge["target"]]}
        if ends & seeds:
            keep |= ends
    document["nodes"] = [node for node in document["nodes"] if node["id"] in keep]
    document["edges"] = [edge for edge in document["edges"] if owner[edge["source"]] in keep and owner[edge["target"]] in keep]
    return document

SOURCES = {
    "concrete-forest": parse(ANY / "📚️examples/🌲️concrete-forest/🖼️assets/🌲️forest/🗣️.dsl.semio"),
    "nakagin-capsule-tower": tower_part(parse(ANY / "📚️examples/🏗️nakagin-capsule-tower/🖼️assets/🏢️tower/🗣️.dsl.semio")),
}

if __name__ == "__main__":
    for name, document in SOURCES.items():
        (MODULE / f"🧫️fixtures/{name}.json").write_text(json.dumps(document, ensure_ascii=False, indent=1) + "\n")
        print(name, len(document["nodes"]), "nodes", len(document["edges"]), "edges")
