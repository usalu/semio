#!/usr/bin/env python3
"""🔗️ locks-others-need.py <stage of locks> <output of own-texts.py for it> | --test: which locks of the stage may replace the own locks of other machines. An own lock holds somebody's unsent work when it has a package the new lock lacks, or a package that asks for more there than in the new one: it then fits that machine's unsent manifest, and the new lock does not (`--locked` fails there). A lock some machine could not read waits too. Prints one line per lock, `free` or `waits` with machine and reason; exit 0 when all are free, 1 when some wait, 2 when an own text is not secured. Reads only.
@see own-texts.py, own-locks.py"""
import os,re,sys
S=os.path.expanduser("~/.local/share/semio/")
def packages(t):
    o={}
    for b in t.split("[[package]]")[1:]:
        g=lambda k:(re.search(rf'^{k} = "([^"]*)"',b,re.M) or [None,None])[1];d=re.search(r"^dependencies = \[(.*?)^\]",b,re.S|re.M);o[(g("name"),g("version"),g("source"))]={x.split(" ")[0] for x in re.findall(r'"([^"]+)"',d[1])} if d else set()
    return o
def needs(own,new):
    """🧩️ What the own lock has that the new one lacks; only names count, another version of an outside package is no work of its own."""
    a,b=packages(own),packages(new);names={k[0] for k in b};same={}
    for k,v in b.items():same.setdefault(k[0],set()).update(v)
    return sorted({f"{'package' if k[2] is None else 'OUTSIDE package'} {k[0]}" for k in a if k[0] not in names}|{f"{k[0]} -> {d}" for k,v in a.items() if k[0] in names for d in v-same[k[0]]})
def main(stage,seen):
    tree=S+stage.removesuffix("-stage")+"-stage/tree/";all_=sorted(os.path.relpath(os.path.join(r,f),tree) for r,_,g in os.walk(tree) for f in g);wait={};lost=0
    text=open(seen,encoding="utf8").read()
    if not re.search(r"^OWN TEXTS: ",text,re.M):print("the output has no last line, the look was not finished");return 2
    for l in text.split("\n"):
        if l.startswith("NO ANSWER FOR THIS FILE"):
            a=[x.strip() for x in l.split("|")];wait.setdefault(a[2],[]).append(a[0][-6:]+": NOT READ, "+a[1])
            continue
        if not l.startswith("OWN TEXT, NEVER SENT"):continue
        a=[x.strip() for x in l.split("|")];m=a[0][-6:];p=a[4];d=S+"own-texts-secured/"+m+"/";f=[x for x in (os.listdir(d) if os.path.isdir(d) else []) if x.startswith(a[1]) and not x.endswith(".path")]
        if len(f)!=1:print("NOT SECURED:",m,p);lost+=1;continue
        n=needs(open(d+f[0],encoding="utf8").read(),open(tree+p,encoding="utf8").read())
        if n:wait.setdefault(p,[]).append(f"{m}: "+", ".join(n[:6]))
    for p in all_:print("waits" if p in wait else "free ","|",p,"|"," ; ".join(wait.get(p,[])))
    print(f"LOCKS: {len(all_)-len(wait)} free, {len(wait)} wait");return 2 if lost else 1 if wait else 0
def test():
    k=lambda n,d="",s="":f'[[package]]\nname = "{n}"\nversion = "1"\n'+(f'source = "{s}"\n' if s else "")+(f"dependencies = [\n{d}]\n" if d else "")+"\n"
    new=k("a",' "b",\n')+k("b");assert needs(new,new)==[] and needs(k("a"),new)==[],"less is nothing own"
    assert needs(new+k("c"),new)==["package c"] and needs(k("a",' "b",\n "z 2",\n')+k("b"),new)==["a -> z"] and needs(new+k("o","","registry"),new)==["OUTSIDE package o"]
    b="semio-renderer-wgpu-program-bridge";x="semio-renderer-wgpu-media-transfer";assert needs(k(b,f' "serde",\n "{x}",\n')+k(x)+k("serde"),k(b,' "serde",\n')+k(x)+k("serde"))==[f"{b} -> {x}"],"g1-m21, 31 December: the package stands in both locks, only the dependency on it was lost; looking at packages alone does not see it"
    b="semio-plugin-instance-app";x="semio-plugin-instance-archive-reference";assert needs(k(b,f' "{x}",\n')+k(x),k(b))==[f"package {x}",f"{b} -> {x}"],"g1-m11, 31 December"
    print("passes")
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["--test"] else main(*sys.argv[1:]) if len(sys.argv)==3 else __doc__)
