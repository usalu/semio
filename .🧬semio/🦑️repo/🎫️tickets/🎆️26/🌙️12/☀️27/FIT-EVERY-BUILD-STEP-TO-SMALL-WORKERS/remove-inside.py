#!/usr/bin/env python3
"""🧷️ Removes the files named in a list (paths relative to a folder) from that folder, and only if the REAL path of each lies inside it: a copy of live may hold links to live's own folders, and a removal through such a link deletes live's file (happened on 30 December, 12:58:03, three files). Every path is checked before the first removal; one outside refuses all. The folder must lie below bounded-mirrors, or below the scratch folder of the test. usage: remove-inside.py <folder> <list>"""
import os,sys
allowed=[os.path.realpath(os.path.expanduser("~/.local/share/semio/bounded-mirrors")),os.path.realpath("/private/tmp/claude-501/s/988165148325/scratchpad/remove-inside-test")]
folder=os.path.realpath(sys.argv[1]);listed=[line.rstrip("\n") for line in open(sys.argv[2]) if line.strip()]
if not any(folder.startswith(top+os.sep) for top in allowed): sys.exit("refused: the folder is no copy below bounded-mirrors: "+folder)
paths=[os.path.join(folder,name) for name in listed]
def inside(path): return os.path.join(os.path.realpath(os.path.dirname(path)),os.path.basename(path)).startswith(folder+os.sep)
bad=[name for name,path in zip(listed,paths) if os.path.lexists(path) and not inside(path)]
if bad: sys.exit("refused, nothing removed; these lead out of the copy: "+", ".join(bad))
for path in paths:
    if os.path.lexists(path): os.unlink(path)
