"""🩹️ Prints, as a patch, what one capture changed against an earlier one. Usage: python3 fixes.py <earlier capture> <later capture>"""
import os, subprocess, sys

before, after = sys.argv[1], sys.argv[2]


def rows(capture):
    with open(os.path.join(capture, ".snapshot.rows"), encoding="utf-8") as ledger:
        return {fields[1]: fields[2] for fields in (line.rstrip("\n").split("\t") for line in ledger) if fields[0] == "f"}


old, new = rows(before), rows(after)
for file in sorted(set(old) | set(new)):
    if old.get(file) == new.get(file) or file.endswith("Cargo.lock"):
        continue
    sides = [(os.path.join(capture, file), prefix + file) if file in known else (os.devnull, "/dev/null") for capture, known, prefix in ((before, old, "a/"), (after, new, "b/"))]
    sys.stdout.buffer.write(subprocess.run(["diff", "-u", "--label", sides[0][1], "--label", sides[1][1], sides[0][0], sides[1][0]], capture_output=True).stdout)
