"""🐍️ Independent oracle of the schema document index sharding law: one shard per search root, whose bytes depend only on that root's documents. Usage: python 🐍️.py TREE DIRECTORY, prints {shard path: shard text} as JSON."""
import json
import os
import sys

EXCLUDED = {"target", "node_modules", "dist", "🗑️generated", "📦️packages"}
COLLECTIONS = {"🧫️fixtures", "🧪️fixtures", "🧫️examples", "🧪️examples", "🧪️tests"}
SCHEMA = "semio.dsl.mutation-schema-document-index-shard/v1"


def collection(segments):
    return any(part in COLLECTIONS and (i == 0 or segments[i - 1] != "🔨️modules") for i, part in enumerate(segments))


def entries(path):
    try:
        names = os.listdir(path)
    except OSError:
        return []
    return sorted(names, key=lambda name: name.encode("utf-8"))


def skipped(name, segments):
    return name.startswith(".") or name in EXCLUDED or collection(segments)


def owner_root(schema_segments):
    for parent in ("🔌️plugins", "🔨️modules"):
        for i in range(len(schema_segments) - 1, 0, -1):
            if schema_segments[i - 1] == parent and schema_segments[i]:
                return schema_segments[: i + 1]
    return schema_segments[:-1] or None


def roots(tree):
    found = set()

    def walk(directory, segments):
        for name in entries(directory):
            path = os.path.join(directory, name)
            if os.path.islink(path) or not os.path.isdir(path):
                continue
            nested = segments + [name]
            if skipped(name, nested):
                continue
            if name in ("🔌️plugins", "🔨️modules"):
                for child in entries(path):
                    child_path = os.path.join(path, child)
                    if os.path.islink(child_path) or not os.path.isdir(child_path):
                        continue
                    if not skipped(child, nested + [child]):
                        found.add("/".join(nested + [child]))
            if name == "🧬️schema" and os.path.isdir(os.path.join(path, "🧬️mutations")) and not os.path.islink(os.path.join(path, "🧬️mutations")):
                owner = owner_root(nested)
                if owner and not collection(owner):
                    found.add("/".join(owner))
            walk(path, nested)

    walk(tree, [])
    return sorted(found)


def documents(tree, root):
    segments = root.split("/")
    result = {}
    if collection(segments):
        return result

    def walk(directory, current, schema):
        for name in entries(directory):
            path = os.path.join(directory, name)
            if os.path.islink(path):
                continue
            if os.path.isdir(path):
                nested = current + [name]
                if skipped(name, nested):
                    continue
                walk(path, nested, schema or name == "🧬️schema")
            elif schema and name.endswith(".json"):
                try:
                    with open(path, encoding="utf-8") as handle:
                        identifier = json.load(handle).get("$id")
                except (OSError, ValueError, AttributeError):
                    continue
                if isinstance(identifier, str) and identifier and identifier not in result:
                    result[identifier] = "/".join(current + [name])

    walk(os.path.join(tree, *segments), segments, "🧬️schema" in segments)
    return result


def shards(tree, directory):
    out = {}
    for root in roots(tree):
        found = documents(tree, root)
        if found:
            body = {"schema": SCHEMA, "root": root, "documents": dict(sorted(found.items(), key=lambda item: item[0].encode("utf-8")))}
            out[f"{directory}/{root}.json"] = json.dumps(body, indent=2, ensure_ascii=False) + "\n"
    return out


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    print(json.dumps(shards(sys.argv[1], sys.argv[2]), ensure_ascii=False))
