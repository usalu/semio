#!/usr/bin/env python3
"""🧾 Lists the scripts of the build library and the process module that landed today and are on live now, each with its stages: what one large type check of the changed files has to cover. Reads the rollback folders of the landings and the trees of their stages. Usage, from the repository root: owed-own-files.py [YYYY-MM-DD]; writes owed-own-files-<day>.tsv beside itself."""
import glob,os,sys,time
day=sys.argv[1] if len(sys.argv)>1 else time.strftime("%Y-%m-%d");H=os.path.expanduser("~/.local/share/semio/");R=os.getcwd()+"/";out={};stages=set();without=[]
tops=("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/","🧰️framework/🔨️modules/🏃️process/")
for d in glob.glob(H+f"*rollback-{day}*"):
    n=os.path.basename(d.rstrip("/")).split("-rollback")[0];tree=H+n+"/tree"
    if not os.path.isdir(tree): without.append(n);continue
    for a,_,fs in os.walk(tree):
        for f in fs:
            p=os.path.relpath(os.path.join(a,f),tree)
            if f.endswith((".ts",".tsx")) and not f.startswith("._") and p.startswith(tops) and os.path.isfile(R+p): out.setdefault(p,set()).add(n);stages.add(n)
to=os.path.join(os.path.dirname(os.path.abspath(__file__)),f"owed-own-files-{day}.tsv")
open(to,"w").write("".join(f"{p}\t{','.join(sorted(s))}\n" for p,s in sorted(out.items())))
print(len(out),"scripts of",len(stages),"stages; landings whose stage folder is gone:",without or "none")
