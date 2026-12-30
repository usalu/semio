#!/usr/bin/env python3
"""🧪️ Checks the counting of seal-size.py on small rows whose sizes are known by hand: python3 -I seal-size.test.py"""
import collections, json, pathlib, re, subprocess, sys, tempfile

here = pathlib.Path(__file__).resolve().parent
text = (here / "seal-size.py").read_text("utf-8")
scope = {"collections": collections, "json": json, "hashlib": __import__("hashlib")}
exec("ROLL = lambda value: json.dumps(value, ensure_ascii=False, separators=(',', ':'))\nsize = lambda value: len(ROLL(value).encode())\n" + text[text.index("class Shared:"):text.index("shared, lists = Shared()")], scope)
size, Shared = scope["size"], scope["Shared"]
part = {"inputs": ["one entry that is long enough", "another entry that is long enough"], "cache": True}
row = {"a": part, "b": part}

once = Shared(); once.row(part)
assert abs(once.bytes()[0] - size(part)) <= 4, (once.bytes(), size(part))
twice = Shared(); twice.row(row)
assert twice.bytes()[0] < size(row) - size(part) + 40, (twice.bytes(), size(row))
assert twice.bytes()[0] > size(part), twice.bytes()
different = Shared(); different.row({"a": part, "b": {**part, "cache": False}})
assert different.bytes()[0] < size(row), "the equal list of two different targets counts once"
words = Shared(); words.row([["the same rather long text here", index] for index in range(20)])
assert words.bytes()[1] < words.bytes()[0] / 2, words.bytes()

rows = [{"kind": "list", "files": ["{workspaceRoot}/a/x.ts", "{workspaceRoot}/a/ü.ts"]}, {"kind": "member", "name": "p", "fragment": "f", "project": {"name": "p", "namedInputs": {}, "targets": {"t": row}}}, {"kind": "end", "dependencies": [], "nativeClosures": {"p": {"direct": ["q"]}}}]
with tempfile.TemporaryDirectory() as folder:
    file = pathlib.Path(folder) / "a.graph"
    file.write_text("".join(json.dumps(item, ensure_ascii=False, separators=(",", ":")) + "\n" for item in rows), "utf-8")
    shown = subprocess.run([sys.executable, "-I", str(here / "seal-size.py"), str(file)], capture_output=True, text=True, check=True).stdout
    counted = sum(int(number) for number in re.findall(r"^(?:list|member|end) +(\d+) rows", shown, re.M))
    assert counted == 3 and "list entries 2 distinct paths 2" in shown and "other forms" in shown, shown
print("seal-size: 7 checks hold")
