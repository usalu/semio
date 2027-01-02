#!/usr/bin/env python3
"""🧮️ landings-against-lists.py <list.tsv>...: which landings since 1 January 2027, 22:00 went over a path for which one of worker-readiness's lists by sum (own-texts-record/<Mac>.by-sum*.tsv) names an own text of that Mac. The older lists had compared by size alone. Prints one row each; reads only.
@see hidden-by-copies.py"""
import importlib.util,os,re,sys,time
T=os.path.dirname(os.path.abspath(__file__))+"/";s=importlib.util.spec_from_file_location("h",T+"hidden-by-copies.py");h=importlib.util.module_from_spec(s);s.loader.exec_module(h)
def rows(text):
    """📄️ (path, sum) of every line that holds a whole sum: the longest field with a slash or a dot is the path."""
    out=[]
    for l in text.split("\n"):
        f=l.split("\t");x=[v for v in f if re.fullmatch(r"[0-9a-f]{64}",v)];p=[v for v in f if "/" in v and not re.fullmatch(r"[0-9a-f]{64}",v)]
        if x and p:out.append((max(p,key=len),x[0]))
    return out
if __name__=="__main__":
    if sys.argv[1:]==["test"]:assert rows("a/b.ts\t"+"1"*64+"\t12\nhead\tsum\n"+"2"*64+"\tc/d.rs")==[("a/b.ts","1"*64),("c/d.rs","2"*64)];print("all good");sys.exit()
    L=h.landed()
    for f in sys.argv[1:]:
        r=dict(rows(open(f,encoding="utf8").read()));hit=[(t,n,p) for n,(t,ps) in L.items() for p in ps if p in r];print(os.path.basename(f),len(r),"texts |",len(L),"landings |",len(hit),"went over one of them")
        for t,n,p in sorted(hit):print("  ",time.strftime("%d.%m %T",time.localtime(t)),n[:46],r[p][:12],p[-80:])
