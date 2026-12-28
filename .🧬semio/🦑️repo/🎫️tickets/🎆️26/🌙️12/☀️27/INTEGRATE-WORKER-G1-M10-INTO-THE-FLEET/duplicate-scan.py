"""👯️ Lists declarations, imports, manifest keys and JSON keys that occur more often in a merged file than in the local and in the head version. Usage: duplicate-scan.py <merge folder>."""
import collections, json, os, re, sys
folder = sys.argv[1]
def names(path, text):
    if path.endswith(".rs"): found = re.findall(r"^( *(?:pub(?:\([^)]*\))? )?(?:const |async |unsafe )*(?:fn|struct|enum|trait|type|const|static|mod) +\w+)", text, re.M)
    elif path.endswith((".ts", ".tsx", ".mjs")):
        found = re.findall(r"^( *(?:export )?(?:default )?(?:async )?(?:function|class|interface|type|const|let|enum) +\w+)", text, re.M)
        for block in re.findall(r"^import (?:type )?\{([^}]*)\}", text, re.M | re.S): found += ["import " + part.strip().split(" as ")[-1].removeprefix("type ").strip() if hasattr(str, "removeprefix") else part for part in block.split(",") if part.strip()]
    elif path.endswith(".toml"):
        section, found = "", []
        for line in text.split("\n"):
            if line.startswith("["): section = line; found.append(line)
            elif re.match(r"^[\w\"-]+ *=", line): found.append(section + line.split("=")[0])
            elif re.match(r'^ *"[^"]+",?$', line): found.append(section + line.strip().rstrip(","))
    else: found = []
    return collections.Counter(re.sub(r"\s+", " ", re.sub(r"\bpub(\([^)]*\))? |export ", "", name)) if not name.startswith(" ") else name for name in found)
for line in open(os.path.join(folder, "verdicts.jsonl")):
    row = json.loads(line); path = row["path"]
    sides = []
    for kind in ("merged", "local", "head"):
        try: sides.append(names(path, open(os.path.join(folder, kind, path), encoding="utf8", newline="").read()))
        except (OSError, UnicodeDecodeError): sides.append(None)
    merged, local, head = sides
    if merged is None: continue
    twice = [name.strip() for name, n in merged.items() if n > 1 and n > max((local or {}).get(name, 0), (head or {}).get(name, 0))]
    if twice: print(row["verdict"], path, twice[:8])
    if path.endswith(".json"):
        try: json.load(open(os.path.join(folder, "merged", path)))
        except ValueError as error: print("BAD JSON", path, error)
