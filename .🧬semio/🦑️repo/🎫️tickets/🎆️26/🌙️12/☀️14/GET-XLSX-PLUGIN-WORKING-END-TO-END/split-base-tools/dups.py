"""Names bound twice in one module of the split tree."""
import sys,os,re,collections
W=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,W)
exec(open(W+'/verify.py',encoding='utf-8').read().split("new_crates,new_mods=build(True)")[0])
crates,mods=build(True)
for m in mods:
    s=m.body; mm=mask(s); seen=collections.Counter()
    for a,b,ind,attrs,vis,tree in uses(s):
        if depth_at(mm,a)!=0: continue
        for segs,alias in leaves(tree):
            if segs[-1]=='*': continue
            n=alias or (segs[-2] if segs[-1]=='self' else segs[-1])
            if n!='_': seen[n]+=1
    for n,c in seen.items():
        if c>1 or n in m.items or n in m.mods: print(m.file.replace(E+'/',''),m.path().split('::')[-1],'duplicate',n)
