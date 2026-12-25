"""🔗️ Checks that every relative import of the carried TypeScript files names an existing file and an exported name in the copy: copy-imports.py <copy> <list>"""
import os, re, sys
copy, listing = sys.argv[1:3]
files = [line.strip() for line in open(listing) if re.search(r"\.tsx?$", line.strip()) and "🧪️tests" not in line]
def exported(path, seen=()):
    if path in seen or not os.path.isfile(path): return set()
    text = open(path).read()
    names = set(re.findall(r"export\s+(?:declare\s+)?(?:default\s+)?(?:async\s+)?(?:abstract\s+)?(?:function\*?|const|let|var|class|type|interface|enum|namespace)\s+([\w$]+)", text))
    for block, source in re.findall(r"export\s+(?:type\s+)?\{([^}]*)\}(?:\s*from\s*[\"']([^\"']+)[\"'])?", text):
        names |= {part.strip().split(" as ")[-1].replace("type ", "").strip() for part in block.split(",") if part.strip()}
    for source in re.findall(r"export\s+(?:type\s+)?\*\s+from\s*[\"']([^\"']+)[\"']", text):
        if source.startswith("."): names |= exported(os.path.normpath(os.path.join(os.path.dirname(path), source)), (*seen, path))
        else: names.add("*")
    return names
bad = 0
for file in files:
    path = os.path.join(copy, file)
    text = open(path).read()
    for block, source in re.findall(r"(?:import|export)\s+(?:type\s+)?(?:[\w$]+\s*,\s*)?(?:\{([^}]*)\}|[\w$*\s]+)\s+from\s*[\"'](\.[^\"']+)[\"']", text):
        target = os.path.normpath(os.path.join(os.path.dirname(path), source.split("?")[0]))
        if not os.path.exists(target): print("NO FILE", file[-60:], "->", source); bad += 1; continue
        if not re.search(r"\.tsx?$", target): continue
        names = exported(target)
        for part in re.sub(r"//.*", "", block).split(","):
            name = part.strip().replace("type ", "").split(" as ")[0].strip()
            if name and name != "default" and name not in names and "*" not in names: print("NO EXPORT", name, file[-60:], "->", source); bad += 1
print(len(files), "files,", bad, "problems")
