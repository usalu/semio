#!/bin/sh
# 🔬️ gate-self-check.sh: runs live's selfCheckV1 in a closed box over live alone and over live plus the gate's steps 2, 2 to 3 and 2 to 4; prints the first fault of each. Copies the shared worktree and every file its modules name by a relative path; node_modules are only read. Nothing outside the box is written.
export SEMIO_HUB_URGENT="coordinating session, gate"
T=$(cd "$(dirname "$0")" && pwd); C=/private/tmp/claude-501/s/721204036117/scratchpad/gate-self-check; rm -rf "$C"; mkdir -p "$C"
python3 -I - "$C" <<'P'
import json,os,posixpath,re,shutil,sys
C=sys.argv[1];L="/Users/ueli/Documents/semio/";H=os.path.expanduser("~/.local/share/semio/");W="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"
A=[{p:H+"gate-mended-landing-%d-stage/tree/"%n+p for p in json.load(open(H+"gate-mended-landing-%d-stage/stage.json"%n,encoding="utf8"))["bases"]} for n in(2,3,4)]
for k in range(4):
    o={}
    for a in A[:k]:o.update(a)
    todo=[p for p in o]+[(d+"/"+f)[len(L):] for d,D,F in os.walk(L+W) if not D.__setitem__(slice(None),[x for x in D if x not in("node_modules","target")]) for f in F if f.endswith((".ts",".json",".mjs",".md",".txt"))];seen=set()
    while todo:
        p=todo.pop()
        if p in seen:continue
        s=o.get(p) or L+p
        if not os.path.isfile(s) or os.path.getsize(s)>4e6:continue
        seen.add(p);t=C+"/box%d/repo/"%k+p;os.makedirs(os.path.dirname(t),exist_ok=True);shutil.copyfile(s,t)
        if p.endswith((".ts",".tsx",".mjs")) and "🧪️tests" not in p:
            for q in re.findall(r"[\"'`](\.{1,2}/[^\"'`\n]+)[\"'`]",open(s,encoding="utf8",errors="replace").read()):todo.append(posixpath.normpath(posixpath.dirname(p)+"/"+q))
    b=C+"/box%d/repo/"%k;os.symlink(L+"node_modules",b+"node_modules")
    for f in("package.json","tsconfig.json","📋️project.json"):
        if os.path.isfile(L+f):shutil.copyfile(L+f,b+f)
    open(b+"run.ts","w",encoding="utf8").write('import {selfCheckV1} from "./%s/🛡️resilience/🟦️.ts";\nconsole.log(JSON.stringify(await selfCheckV1(new URL("./%s/",import.meta.url).pathname.split("/").map(decodeURIComponent).join("/").replace(/\\/$/,""))));\nprocess.exit(0);\n'%(W,W));print("box",k,len(seen),"files",flush=True)
P
BUN=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
for k in 0 1 2 3; do case $k in 0) n="live alone";; 1) n="(a) live + step 2";; 2) n="(b) live + steps 2, 3";; 3) n="(c) live + steps 2, 3, 4";; esac; echo "$(date +%T) $n: $(cd "$C/box$k/repo" && nice -n 10 /bin/sh "$T/closed-box.sh" "$C/box$k" "$BUN" run.ts 2>&1 | tail -3 | cut -c1-700)"; done
