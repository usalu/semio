#!/usr/bin/env python3
"""🪞️ copy-is-true.py <turn-N> <stage>: compares every own file of a lasting copy with its source, the stage's text or else live's, by content. Needed when two copiers may have worked in one copy. Files of live that changed since the copy was laid are named apart. Exit 0: every file has the text of its source; 1: a file has a foreign text (named); 2: no record of the copy, or its files are gone."""
import json,os,sys
from concurrent.futures import ThreadPoolExecutor
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");n,s=sys.argv[1:3];W=S+"bounded-mirrors/"+n+"/";T=S+s+"/tree/"
def rd(p):
    try:return open(p,"rb").read()
    except OSError:return None
try:state=json.load(open(S+"bounded-mirrors/"+n+".state.json",encoding="utf8"))
except (OSError,ValueError):sys.exit("no record of the copy yet")
laid=os.path.getmtime(S+"bounded-mirrors/"+n+".state.json")
def judge(p):
    a=rd(W+p);mine=os.path.isfile(T+p);b=rd(T+p if mine else L+p)
    if a==b:return None
    if a is None:return ("gone",p)
    return ("moved",p) if not mine and b is not None and os.path.getmtime(L+p)>laid-1800 else ("foreign",p)
with ThreadPoolExecutor(8) as pool:bad=[x for x in pool.map(judge,state["files"]) if x]
k={w:[p for v,p in bad if v==w] for w in("foreign","gone","moved")};print(f"{len(state['files'])} files compared:",", ".join(f"{len(v)} {w}" for w,v in k.items()),*(p[-90:] for p in (k["foreign"]+k["gone"])[:6]),sep="\n  ")
sys.exit(1 if k["foreign"] else 2 if k["gone"] else 0)
