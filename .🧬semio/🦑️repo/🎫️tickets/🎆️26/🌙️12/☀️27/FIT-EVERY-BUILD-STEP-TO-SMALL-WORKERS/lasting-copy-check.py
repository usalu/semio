#!/usr/bin/env python3
"""🔭️ Reads a lasting copy, runs nothing of it: no `.ts` or `.mjs` file below the three source folders may have its real path in live (links followed; node_modules, target, dist, .cache, 🗑️generated left out), and no path written in the birth test or in `✏️s/🧑‍💻dev`, followed on through what it loads, may reach a file of live's. usage: lasting-copy-check.py <copy> <empty stage folder>"""
import importlib.util,os,sys
sys.dont_write_bytecode=True;F=os.path.dirname(os.path.abspath(__file__));sys.path.insert(0,F)
s=importlib.util.spec_from_file_location("leaves",F+"/leaves-the-copy.py");leaves=importlib.util.module_from_spec(s);s.loader.exec_module(leaves)
C=os.path.realpath(sys.argv[1]);L=os.path.realpath(os.path.expanduser("~/Documents/semio"));SKIP={"node_modules","target","dist",".cache","🗑️generated"}
BIRTH="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧪️tests/🟦️.ts";DEV="✏️s/🧑‍💻dev"
def under(top):
    seen=set();todo=[top]
    while todo:
        d=todo.pop();real=os.path.realpath(d)
        if real in seen:continue
        seen.add(real)
        try:rows=list(os.scandir(d))
        except OSError:continue
        for e in rows:
            if e.is_dir():
                if e.name not in SKIP:todo.append(e.path)
            else:yield e.path
for top in("🧰️framework","✏️s","🌎️hub"):
    all_=[p for p in under(f"{C}/{top}") if p.endswith((".ts",".mjs"))];out=[p for p in all_ if os.path.realpath(p).startswith(L+"/")]
    print(f"{top}: {len(all_)} .ts/.mjs reachable, {len(out)} of them live's",[p[len(C)+1:] for p in out[:5]],flush=True)
for name,tests in(("birth test",[BIRTH]),(DEV,[p[len(C)+1:] for p in under(f"{C}/{DEV}") if p.endswith((".ts",".tsx",".mts",".mjs",".js"))])):
    n,outside,_,far=leaves.look(sys.argv[2],C,tests,L);bad=[p for p in far if p.endswith((".ts",".mjs"))]
    print(f"{name}: {len(tests)} start files, {n} files reached by written paths, {outside} live's, {len(bad)} of them .ts/.mjs",far[:5])
