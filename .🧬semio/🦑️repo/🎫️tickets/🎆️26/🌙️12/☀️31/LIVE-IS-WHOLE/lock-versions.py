"""🧮️ For every Cargo.lock of a stage against live: packages added, removed and changed, apart for outside packages (with a source) and our own; edges only otherwise. The number of changed outside versions should be 0. Usage, from the checkout root: python3 -I lock-versions.py <stage folder>"""
import collections,os,re,sys
S=sys.argv[1].rstrip("/")+"/tree/";T=collections.Counter();n=0
def P(t):
    o={}
    for b in t.split("\n[[package]]\n")[1:]:
        k=dict(re.findall(r'(?m)^(name|version|source|checksum) = "([^"]*)"',b));o[k["name"],k["version"],k.get("source","")]=(k.get("checksum"),tuple(re.findall(r'^ "([^"]+)"',b,re.M)))
    return o
for d,_,F in os.walk(S):
    for f in F:
        if f!="Cargo.lock":continue
        p=os.path.relpath(d+"/"+f,S);a,b=P(open(p).read()),P(open(d+"/"+f).read());n+=1;new,gone=set(b)-set(a),set(a)-set(b);out=lambda s:sorted(f"{x[0]} {x[1]}" for x in s if x[2])
        T["own added"]+=sum(not x[2] for x in new);T["own removed"]+=sum(not x[2] for x in gone);T["edges changed"]+=sum(a[k][1]!=b[k][1] for k in set(a)&set(b));T["checksum changed"]+=sum(a[k][0]!=b[k][0] for k in set(a)&set(b))
        moved=sorted({x[0] for x in new if x[2]}&{x[0] for x in gone if x[2]})
        T["outside added"]+=len(out(new));T["outside removed"]+=len(out(gone));T["outside version changed"]+=len(moved)
        if out(new) or out(gone):print(p[-75:],"+",out(new)[:6],"-",out(gone)[:6])
print(n,"locks",dict(T))
