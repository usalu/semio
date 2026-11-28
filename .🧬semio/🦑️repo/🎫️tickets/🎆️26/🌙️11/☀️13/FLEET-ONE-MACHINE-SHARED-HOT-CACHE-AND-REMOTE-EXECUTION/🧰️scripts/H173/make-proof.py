"""H170: proof overlay of one or more staged trees inside the ticket folder so an idle fleet worker runs the staged files through the real runner. Every file of the stage trees and every `--also <checkout-relative live file>` is copied to proof/<name>/<n>.<ext> (flat, short paths); every relative import of a copied file points at the copy when the target is a copy, else at the live file. Usage: python3 make-proof.py <name> <stage-tree-dir>... [--also <live file>...]; prints the proof test files (checkout-relative, those under a tests folder)."""
import os,re,shutil,sys
ROOT="/Users/ueli/Documents/semio"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
name=sys.argv[1];args=sys.argv[2:]
also=[];trees=[]
mode=trees
for a in args:
    if a=="--also": mode=also; continue
    mode.append(a)
OUT=os.path.join(ROOT,T,"🧰️scripts/H173/proof",name)
shutil.rmtree(OUT,ignore_errors=True);os.makedirs(OUT)
members={}
for tree in trees:
    for d,_,fs in os.walk(tree):
        for f in fs:
            members[os.path.relpath(os.path.join(d,f),tree)]=os.path.join(d,f)
for rel in also: members[rel]=os.path.join(ROOT,rel)
where={};extra={}
for i,rel in enumerate(sorted(members)):
    if rel.endswith(".py") and "🧪️tests/" in rel: continue
    if "🧪️tests/" in rel and rel.endswith(".ts"):
        folder=os.path.join(OUT,"t%d"%i);os.makedirs(folder);where[rel]=os.path.join(folder,"test.ts")
        sib=os.path.join(os.path.dirname(members[rel]),"🐍️.py")
        if os.path.exists(sib): shutil.copy(sib,os.path.join(folder,"🐍️.py"))
    else: where[rel]=os.path.join(OUT,"m%d%s"%(i,os.path.splitext(rel)[1]))
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
tests=[]
for rel,dest in where.items():
    text=open(members[rel],encoding="utf8").read();base=os.path.dirname(os.path.join(ROOT,rel))
    def sub(m):
        target=os.path.normpath(os.path.join(base,m.group(2)));final=where.get(os.path.relpath(target,ROOT),target)
        r=os.path.relpath(final,os.path.dirname(dest));return m.group(1)+(r if r.startswith(".") else "./"+r)+m.group(3)
    open(dest,"w",encoding="utf8").write(spec.sub(sub,text))
    if "🧪️tests/" in rel and rel.endswith(".ts"): tests.append(os.path.relpath(dest,ROOT))
for t in tests: print(t)
