"""🧬️ Independent oracle of what is built into the native program: exits non-zero naming every case that differs from the fixture."""
import json, os, posixpath, re, sys

table = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8"))
RULES = table["rules"]


def built(case):
    tree = {**table["tree"], **case["staged"]}
    crates, pending = {}, [posixpath.dirname(RULES["closureManifest"])]
    while pending:
        crate = pending.pop()
        body = tree.get(crate + "/Cargo.toml")
        if crate in crates or body is None:
            continue
        crates[crate] = crate.split("/📦️packages")[0]
        for path in re.findall(r'path = "([^"]*)"', body):
            target = posixpath.normpath(posixpath.join(crate, path))
            if target + "/Cargo.toml" in tree:
                pending.append(target)
    included = set()
    for crate, scope in crates.items():
        for file, text in tree.items():
            if not file.startswith(scope + "/") or not file.endswith(".rs") or "🧪️tests" in file.split("/"):
                continue
            here = posixpath.dirname(file)
            for path in re.findall(r'include_str!\("([^"]*)"\)', text) + re.findall(r'#\[path = "([^"]*)"\]', text):
                included.add(posixpath.normpath(posixpath.join(here, path)))
            for path in re.findall(r'env!\("CARGO_MANIFEST_DIR"\),"([^"]*)"', text):
                included.add(posixpath.normpath(crate + path))
    def is_built(path):
        if "🧪️tests" in path.split("/"):
            return False
        inside = any(path.startswith(scope + "/") for scope in crates.values())
        if inside and (path.endswith(".rs") or path.endswith("/Cargo.toml")):
            return True
        if any(path.startswith(folder + "/") for folder in RULES["closureExtra"]) and not path.endswith(".md"):
            return True
        return path in included
    return sorted(path for path in case["changed"] if is_built(path))


wrong = [case["name"] for case in table["cases"] if built(case) != sorted(case["built"])]
if wrong:
    sys.exit("differs: " + ", ".join(wrong))
print(len(table["cases"]))
