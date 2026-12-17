"""🧮 Renames mutation leaf and fixture directories whose catalogue name does not render the mutationId, to emoji + mutationId, and rewrites every reference.

Usage: rename-truncated-mutation-directories.py <subset-root>... [--write]
The mapping is derived from `mutationCatalogs[].vectors`; references are rewritten inside the artifact tree and, line-scoped by artifact slug, in the generated schema catalogue files.
"""
import json, os, re, sys

LIB = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
GENERATED = [f"{LIB}/🔣️schema-catalog.json", f"{LIB}/📓️schema-catalog.md"]
INDEX = "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index"
TAIL = re.compile(r"[a-z0-9][a-z0-9-]*$")
write = "--write" in sys.argv
roots = [a for a in sys.argv[1:] if not a.startswith("--")]


def token(old):
    return re.compile(r"(?<![\w-])" + re.escape(old) + r"(?![\w-])")


for root in roots:
    doc = json.load(open(f"{root}/🔮️oracles/🔣️.json"))
    slug = root.split("/🗿️artifacts/")[1].split("/")[0]
    plugin = root.split("/🗿️artifacts/")[0]
    mapping = {}
    for catalog in doc["mutationCatalogs"]:
        for v in catalog["vectors"]:
            for field in ("sourceMutationDirectoryName", "mutationDirectoryName"):
                name = v[field]
                match = TAIL.search(name)
                if match is None or match.group(0) != v["mutationId"]:
                    mapping[name] = name[: len(name) - len(match.group(0))] + v["mutationId"] if match else name + v["mutationId"]
    print(root, mapping)
    for old, new in mapping.items():
        for sub in ("🧬️schema/🧬️mutations", "🧪️tests/🧫️fixtures/🧬️mutations"):
            src, dst = f"{root}/{sub}/{old}", f"{root}/{sub}/{new}"
            if os.path.isdir(src):
                assert not os.path.exists(dst), dst
                print(" rename", src[len(root):], "->", new)
                if write:
                    os.rename(src, dst)
    patterns = [(token(o), n) for o, n in mapping.items()]
    touched = 0
    for base, dirs, files in os.walk(root):
        dirs[:] = [d for d in dirs if d not in ("node_modules", "target", "__pycache__")]
        for f in files:
            path = f"{base}/{f}"
            try:
                text = open(path, encoding="utf8").read()
            except (UnicodeDecodeError, OSError):
                continue
            new_text = text
            for pat, n in patterns:
                new_text = pat.sub(n, new_text)
            if new_text != text:
                touched += 1
                if write:
                    open(path, "w", encoding="utf8").write(new_text)
    print(" tree files rewritten", touched)
    targets = GENERATED + [f"{INDEX}/{plugin}.json"]
    for path in targets:
        if not os.path.isfile(path):
            print(" missing generated", path)
            continue
        lines = open(path, encoding="utf8").read().split("\n")
        count = 0
        for i, line in enumerate(lines):
            if f"/{slug}/" in line or f".{slug}." in line:
                new_line = line
                for pat, n in patterns:
                    new_line = pat.sub(n, new_line)
                if new_line != line:
                    lines[i] = new_line
                    count += 1
        print(" generated", path.rsplit("/", 1)[1], count)
        if write and count:
            open(path, "w", encoding="utf8").write("\n".join(lines))
