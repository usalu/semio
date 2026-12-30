"""🧵️ Independent oracle of the live-red decision of dangling imports: exits non-zero naming every case whose verdict differs from the fixture."""
import json, os, posixpath, re, sys

SCRIPT = re.compile(r"(\.d\.[mc]?ts|\.[mc]?[jt]sx?)$")


def verdict(case):
    """Caused when the importer or anything the specifier can name is staged, or the live tree does not answer the same dangling import; else red on the live tree already."""
    row = case["row"]
    target = posixpath.normpath(posixpath.join(posixpath.dirname(row["file"]), re.split(r"[?#]", row["specifier"])[0]))
    names = {target, target + ".json"} | ({row["path"]} if row["kind"] == "json-file" else set())
    for path in case["staged"]:
        if path == row["file"] or path in names or path.startswith(target + "/") or SCRIPT.sub("", path) == SCRIPT.sub("", target):
            return "caused"
    if case["live"] == "fault":
        return "caused"
    wanted = (row["specifier"], None if row["kind"] == "module" else row.get("path"))
    found = {(entry["specifier"], None if row["kind"] == "module" else entry.get("path")) for entry in case["live"]}
    return "live-red" if wanted in found else "caused"


table = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8"))
wrong = [case["name"] for case in table["cases"] if verdict(case) != case["verdict"]]
if wrong:
    sys.exit("differs: " + ", ".join(wrong))
print(len(table["cases"]))
