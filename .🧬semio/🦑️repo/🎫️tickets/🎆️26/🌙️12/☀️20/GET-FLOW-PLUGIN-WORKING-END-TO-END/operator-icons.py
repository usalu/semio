#!/usr/bin/env python3
# 🧾️ Prints `extension<TAB>operator<TAB>emoji` for every operator row of the flow extensions; `--same` prints only emoji shared within one extension.
import re, glob, os, sys, json, collections
root = "✏️s/🔌️plugins/🌊️flow/🧩️extensions"
rows = []
for folder in sorted(os.listdir(root)):
    base = f"{root}/{folder}"
    if not os.path.isdir(base) or "tests" in folder: continue
    name = re.sub(r"^[^a-z]+", "", folder)
    found = {}
    catalogue = f"{base}/🏷️catalogue/🔣️.json"
    if os.path.exists(catalogue):
        for key, value in json.load(open(catalogue))["operators"].items():
            found[key] = value["icon"].removeprefix("emoji:")
    else:
        for path in glob.glob(f"{base}/**/*.rs", recursive=True):
            if any(part in path for part in ("🧪️tests", "/📦️packages/", "/target/")): continue
            for line in open(path):
                if line.lstrip().startswith("//"): continue
                literals = re.findall(r'"((?:[^"\\]|\\.)*)"', line)
                ids = [l for l in literals if re.fullmatch(name + r"(\.[A-Za-z0-9]+)+", l)]
                icons = [l.removeprefix("emoji:") for l in literals if re.fullmatch(r"(emoji:)?[^A-Za-z]{1,8}", l) and any(ord(c) >= 0x2000 for c in l)]
                element = re.search(r'element_definition!\("([A-Za-z]+)"', line)
                if element: ids = [f"{name}.element.{element[1]}"]
                short = re.search(r'\brow\("([A-Za-z]+)",', line)
                if short and name == "dictionary": ids = [f"{name}.{short[1]}"]
                if ids and icons: found[ids[0]] = icons[0]
    rows += [(name, key, value) for key, value in sorted(found.items())]
if "--same" in sys.argv:
    groups = collections.defaultdict(list)
    for name, key, icon in rows: groups[(name, icon.replace("\ufe0f", ""))].append(key)
    for (name, icon), keys in groups.items():
        if len(keys) > 1: print(name, icon, " ".join(keys))
elif "--count" in sys.argv:
    print(dict(collections.Counter(r[0] for r in rows)))
else:
    for row in rows: print("\t".join(row))
