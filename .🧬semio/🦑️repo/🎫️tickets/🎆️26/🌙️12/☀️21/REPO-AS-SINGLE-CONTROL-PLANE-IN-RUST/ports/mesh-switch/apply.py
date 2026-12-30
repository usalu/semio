#!/usr/bin/env python3
"""🛰️ The switch that turns the mesh enrolment of the native `repo` off, as one prepared turn: `apply.py` checks (the default, writes nothing), `apply.py --apply` writes all hunks of `hunks.json` or none."""
import json,pathlib,sys

here=pathlib.Path(__file__).resolve().parent
root=next(folder for folder in here.parents if (folder/"CLAUDE.md").is_file())
if sys.argv[1:] not in ([],["--check"],["--apply"]): sys.exit("usage: apply.py [--check|--apply]")
writes,pending,applied,conflicts={},0,0,[]
for row in json.loads((here/"hunks.json").read_text(encoding="utf-8")):
    path=root/row["path"]
    if not path.is_file():
        conflicts.append(row["path"]+": missing"); continue
    text=path.read_bytes().decode("utf-8")
    for number,(old,new) in enumerate(row["hunks"],1):
        if new and text.count(new)==1 and (old in new or text.count(old)==0): applied+=1
        elif text.count(old)==1: text=text.replace(old,new); pending+=1; writes[path]=text
        else: conflicts.append(f'{row["path"]}: hunk {number} matches {text.count(old)} times')
print(f"{pending} hunk(s) to write in {len(writes)} file(s), {applied} already there, {len(conflicts)} conflict(s)")
for line in conflicts: print("  "+line)
if conflicts: sys.exit(1)
if sys.argv[1:]==["--apply"]:
    for path,text in writes.items(): path.write_bytes(text.encode("utf-8"))
    print("applied")
