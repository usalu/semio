"""🐍️ Oracle of the native inputs of a release with the standard library only: dep-info prerequisites (first rule, unescaped spaces) resolved against their base, rerun-if-changed paths resolved against their package root (posixpath), package roots from Cargo package ids (urllib), the same rows the TypeScript test plays."""
import json, pathlib, posixpath, re, urllib.parse

HERE = pathlib.Path(__file__).parent
fixture = json.loads((HERE / "🔣️.json").read_text())
policy = json.loads((HERE.parent / "🧬️schema" / "🔣️.json").read_text())["definitions"]["Protocol"]["const"]

def dep_sources(text):
    rule = next((line for line in text.splitlines() if ": " in line), "")
    return [entry.replace("\\ ", " ") for entry in re.split(r"(?<!\\) ", rule[rule.index(": ") + 2:] if rule else "") if entry]

def sources(case):
    found = {posixpath.normpath(posixpath.join(row["base"], path)) for row in case["depInfo"] for path in dep_sources(row["text"])}
    for script in case["scripts"]:
        for line in script["output"].splitlines():
            prefix = next((candidate for candidate in policy["rerunPrefixes"] if line.startswith(candidate)), None)
            path = "" if prefix is None else line[len(prefix):].strip()
            if path:
                found.add(posixpath.normpath(path if path.startswith("/") else posixpath.join(script["packageRoot"], path)))
    return sorted(found)

def root(package_id):
    if package_id.startswith("path+file://"):
        url = package_id[5:].split("#")[0]
    else:
        match = re.search(r"\(path\+(file://[^)#]+)\)$", package_id)
        if match is None:
            return None
        url = match.group(1)
    return urllib.parse.unquote(urllib.parse.urlparse(url).path)

for case in fixture["sources"]:
    assert sources(case) == case["expect"], case["name"]
for case in fixture["packages"]:
    assert root(case["packageId"]) == case["root"], case["name"]
print("native inputs oracle: all vectors agree")
