"""🔎 Names every relative TypeScript import in the private page copy whose file does not export the imported name, before a bundle asks for memory. Usage: lowpoly-check-imports.py [<root>]"""
import functools, os, pathlib, re, sys

COPY = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else pathlib.Path.home() / ".lp/src"
PARTS = ["🧰️framework/🔨️modules", "🧰️framework/📦️packages", "🧰️framework/🛍️products/💻️os", "✏️s/🧑‍💻dev/🎭️variants/💠️lowpoly", "✏️s/🔌️plugins/💠️lowpoly"]
SKIP = re.compile(r"node_modules|^dist$|^target$|tests|generated|oracles|testing")
COMMENT = re.compile(r"/\*.*?\*/|(?<![:\"'])//[^\n]*", re.S)


@functools.cache
def source(path):
    return COMMENT.sub(" ", open(path, errors="ignore").read())


@functools.cache
def exports(path):
    if not path.endswith((".ts", ".tsx")) or not os.path.exists(path):
        return None
    text, names = source(path), set()
    for star, target in re.findall(r'export\s+(?:type\s+)?\*\s*(as\s+\w+\s+)?from\s*"([^"]+)"', text):
        if star:
            names.add(star.split()[1])
            continue
        more = exports(os.path.normpath(os.path.join(os.path.dirname(path), target))) if target.startswith(".") else None
        if more is None:
            return None
        names |= more
    names |= set(re.findall(r"export\s+(?:default\s+)?(?:declare\s+)?(?:abstract\s+)?(?:async\s+)?(?:const\s+enum|function\*?|const|let|var|class|enum|interface|type|namespace)\s+([\w$]+)", text))
    for body in re.findall(r"export\s+(?:type\s+)?\{([^}]*)\}", text):
        names |= {part.split(" as ")[-1].replace("type ", "").strip() for part in body.split(",")}
    for body in re.findall(r"export\s+const\s+[\[{]([^\]}=]*)[\]}]\s*=", text):
        names |= {part.split(":")[-1].strip() for part in body.split(",")}
    return names


failed = 0
for part in PARTS:
    for folder, folders, files in os.walk(COPY / part):
        folders[:] = [name for name in folders if not SKIP.search(name)]
        for name in files:
            if not name.endswith((".ts", ".tsx")) or ".test." in name:
                continue
            path = os.path.join(folder, name)
            for typed, body, target in re.findall(r'(?:import|export)\s+(type\s+)?(?:[\w$]+\s*,\s*)?\{([^}]*)\}\s*from\s*"(\.{1,2}/[^"?]+)"', source(path)):
                known = None if typed else exports(os.path.normpath(os.path.join(folder, target)))
                if known is None:
                    continue
                for item in body.split(","):
                    wanted = item.split(" as ")[0].strip()
                    if wanted and not wanted.startswith("type ") and wanted != "default" and wanted not in known:
                        failed += 1
                        print(wanted, "not in", target, "for", os.path.relpath(path, COPY))
sys.exit(1 if failed else 0)
