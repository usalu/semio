#!/usr/bin/env python3
"""🩹️ Writes the sections of a patch that create a file again from the edited tree and leaves its other sections alone: python3 -I recut-new.py <edited tree> <patch> <end of a path>…"""
import difflib, re, sys

tree, patch, ends = sys.argv[1], sys.argv[2], sys.argv[3:]
read = lambda path: open(path, encoding="utf-8", newline="").read()
sections, done = re.split(r"(?m)^(?=--- (?:/dev/null|a/))", read(patch)), []
for at, section in enumerate(sections):
    name = re.search(r"^\+\+\+ b/([^\t\n]*)", section, re.M)
    if not name or not name[1].endswith(tuple(ends)):
        continue
    assert section.startswith("--- /dev/null"), name[1]
    text = read(f"{tree}/{name[1]}")
    assert text.endswith("\n"), name[1]
    sections[at] = "".join(difflib.unified_diff([], text.splitlines(True), "/dev/null", "b/" + name[1]))
    done.append(name[1])
assert len(done) == len(ends), (done, ends)
open(patch, "w", encoding="utf-8", newline="").write("".join(sections))
print(*done, sep="\n")
