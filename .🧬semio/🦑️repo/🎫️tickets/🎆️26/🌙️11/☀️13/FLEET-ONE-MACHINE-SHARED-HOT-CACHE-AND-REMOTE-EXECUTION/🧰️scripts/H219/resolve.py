"""H219: resolve diff3 conflict hunks of a merged file. usage: resolve.py <file> <mode,...> with one mode per hunk: stage|live|both(stage then live)|liveboth(live then stage)|base. Prints hunks when mode is 'show'."""
import re,sys
p=sys.argv[1];modes=sys.argv[2].split(",")
t=open(p,encoding="utf-8").read()
rx=re.compile(r"<<<<<<< stage\n(.*?)\|\|\|\|\|\|\| base\n(.*?)=======\n(.*?)>>>>>>> live\n",re.S)
hs=rx.findall(t)
if modes==["show"]:
    for i,(a,b,c) in enumerate(hs): print(f"--- hunk {i}\n[stage]\n{a}[base]\n{b}[live]\n{c}")
    sys.exit()
assert len(modes)==len(hs),(len(hs),modes)
it=iter(modes)
def f(m):
    a,b,c=m.groups();k=next(it)
    return {"stage":a,"live":c,"both":a+c,"liveboth":c+a,"base":b}[k]
open(p,"w",encoding="utf-8").write(rx.sub(f,t))
