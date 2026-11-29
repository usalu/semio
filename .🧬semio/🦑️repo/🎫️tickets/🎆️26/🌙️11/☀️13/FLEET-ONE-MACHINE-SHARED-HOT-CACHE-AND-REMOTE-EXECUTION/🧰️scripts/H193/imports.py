"""usage: imports.py <merged-tree> : checks every relative import / require / dynamic import specifier of every ts file in the tree against the tree and the live checkout; prints the unresolved ones (file, specifier)"""
import os,re,sys
ROOT="/Users/ueli/Documents/semio";tree=sys.argv[1]
spec=re.compile(r'''(?:from|import|require)\s*\(?\s*["'](\.{1,2}/[^"']+)["']''')
bad=0
for d,_,fs in os.walk(tree):
    for f in fs:
        if not f.endswith(".ts"): continue
        p=os.path.join(d,f);rel=os.path.relpath(p,tree)
        for m in spec.finditer(open(p,encoding="utf8").read()):
            target=os.path.normpath(os.path.join(os.path.dirname(rel),m.group(1)))
            if not(os.path.exists(os.path.join(tree,target)) or os.path.exists(os.path.join(ROOT,target))):
                print(rel[-70:],"->",m.group(1)[-60:]);bad+=1
print("unresolved",bad)
