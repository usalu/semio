"""🐍️ An independent reading of `🧫️fixtures/🔣️.json`: which files a sent text names that live lacks and the text before did not name."""
import json, pathlib, posixpath, re, sys

fixture = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf-8"))
EXCLUDED = {"📤️dist", "🤖️generated", "🧫️fixtures", "node_modules", "target", "dist"}


def references(path, text):
    """🔗️ Every relative reference with the paths that would satisfy it."""
    if path.endswith("Cargo.toml"):
        members = re.search(r"members = \[([^\]]*)\]", text)
        tables = re.findall(r'"([^"]+)"', members[1]) if members else []
        return [[row + "/Cargo.toml"] for row in tables + re.findall(r'path = "([^"]+)"', text)]
    if path.endswith(".rs"):
        return [[found] for pair in re.findall(r'#\[path\s*=\s*"([^"]+)"\]|include_str!\("([^"]+)"\)', text) for found in pair if found]
    code = re.sub(r"/\*[\s\S]*?\*/|`[^`]*`", " ", text)
    specifiers = re.findall(r'(?:^|\n|;)\s*(?:import|export)\b[^"\';]*"(\.[^"]+)"', code)
    return [[row, row + ".ts", row + ".tsx", row + "/index.ts", row + "/🟦️.ts"] for row in specifiers]


def lacking(case, text):
    """🕳️ The first form of each reference that no form of leads to a file."""
    ignored = [line.lstrip("/") for line in fixture["ignore"].split("\n") if line.startswith("/")]
    found = set()
    for forms in references(case["path"], text):
        paths = [posixpath.normpath(posixpath.join(posixpath.dirname(case["path"]), form)) for form in forms]
        if not any(path in case["live"] for path in paths) and paths[0] not in ignored and not EXCLUDED & set(paths[0].split("/")):
            found.add(paths[0])
    return found


wrong = []
for case in fixture["cases"]:
    found = sorted(lacking(case, case["after"]) - (lacking(case, case["before"]) if case["before"] is not None else set()))
    if found != sorted(case["missing"]):
        wrong.append([case["name"], found])
if wrong:
    print(json.dumps(wrong, ensure_ascii=False), file=sys.stderr)
    sys.exit(1)
print(json.dumps({"cases": len(fixture["cases"])}))
