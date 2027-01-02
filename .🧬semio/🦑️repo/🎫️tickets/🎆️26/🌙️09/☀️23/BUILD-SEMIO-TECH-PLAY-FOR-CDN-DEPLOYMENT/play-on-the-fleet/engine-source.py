"""⚙️ Cuts the smallest source of crates out of a laid copy of the repository instead of live: `crate-folder.py` of change-sets with its root set to that copy and without its memory of live; its reader of Rust sources gets the same root. The cutter still misses a few mounted files of 🔗️causal, cause not found; `cut-is-whole.py --fill` adds them. Used for play's browser engines. Usage: nice -n 19 python3 -I engine-source.py <laid copy> <workspace folder> <crate[,crate]> <new folder>"""
import os, subprocess, sys

tool = "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/crate-folder.py"
copy, workspace, crates, target = sys.argv[1:]
text, old = open(tool, encoding="utf8").read(), 'R="/Users/ueli/Documents/semio/";'
if text.count(old) != 1:
    sys.exit("crate-folder.py has changed: its root was not found once")
text = text.replace(old, f"R={os.path.abspath(copy) + '/'!r};")
memory = "rs.load_cache();"
if text.count(memory) != 1:
    sys.exit("crate-folder.py has changed: its memory of live was not found once")
text = text.replace(memory, "rs.ROOT=R;")
sys.exit(subprocess.run([sys.executable, "-I", "-c", f"__file__={tool!r}\n" + text, workspace, crates, os.path.abspath(target)]).returncode)
