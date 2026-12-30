#!/usr/bin/env python3
"""🔢️ Closes every `*_ieee754_class` column of the 15 norm databases to the shared IEEE 754 words: `ieee754-class-constraint.py [--go] [<repository>]`; without `--go` it only reports.

Columns that already name the words stay as they are, so a second run changes nothing. The size pins follow the schema only where they were right before; any other difference stops the run before it writes.
"""
import json, pathlib, re, sqlite3, sys

GO = "--go" in sys.argv
ROOT = pathlib.Path(next((a for a in sys.argv[1:] if a != "--go"), "."))
MODULE = ROOT / "🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🔢️ieee754/🧬️schema/🔣️.json"
WORDS = json.loads(MODULE.read_text(encoding="utf8"))["enum"]
LIST = "(" + ",".join(f"'{word}'" for word in WORDS) + ")"
COLUMN = re.compile(r"\b(\w+_ieee754_class) TEXT( NOT NULL)?(?! *(?:NOT NULL|CHECK))")


def extent(ddl):
    db = sqlite3.connect(":memory:")
    db.executescript(ddl)
    return sum(len(name.encode()) + len(sql.encode()) for name, sql in db.execute("SELECT name,sql FROM sqlite_schema WHERE type='table'"))


planned, columns = {}, 0
for path in sorted(ROOT.glob("✏️s/🔌️plugins/📕️norm/🗿️artifacts/*/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql")):
    before = path.read_text(encoding="utf8")
    count = 0

    def close(match):
        global count
        name = match[1]
        if re.search(rf"\b{name} IN \(", before[before.rfind("CREATE TABLE", 0, match.start()):before.find("CREATE TABLE", match.end()) if "CREATE TABLE" in before[match.end():] else len(before)]):
            return match[0]
        count += 1
        return f"{match[0]} CHECK({name} IN {LIST})"

    after = COLUMN.sub(close, before)
    if after == before:
        print(f"{path.parts[-9]}: nothing to do")
        continue
    old, new = extent(before), extent(after)
    planned[path] = after
    pins = 0
    for file in sorted(path.parent.rglob("*")):
        if file.suffix not in (".json", ".ts") or "🧪️tests" not in str(file.relative_to(path.parent)):
            continue
        text = file.read_text(encoding="utf8")
        found = re.findall(r'"schemaBytes"(?::\s*|\]\)\.toEqual\()(\d+)', text)
        if any(int(pin) != old for pin in found):
            raise SystemExit(f"{file}: pins {found}, the schema has {old}; nothing written")
        if found:
            pins += len(found)
            planned[file] = re.sub(r'("schemaBytes"(?::\s*|\]\)\.toEqual\())\d+', rf"\g<1>{new}", text)
    columns += count
    print(f"{path.parts[-9]}: {count} columns, schema {old} -> {new}, {pins} pins")
if GO:
    for path, text in planned.items():
        path.write_text(text, encoding="utf8")
print(f"{columns} columns, {len(planned)} files {'written' if GO else 'planned'}")
