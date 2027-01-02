#!/usr/bin/env python3
"""🧮️ door-over-a-mac.py <stage> <g1-mNN> [times, 200]: what a start of `repo` would find on this Mac while the stage's files arrive there, on top of the texts that lie there NOW, earlier steps missing or not: all of them at once, each alone, all but one, and mixtures by chance. Follows the same static imports as door-whole-there.py. Asks the Mac once, then reckons here. Exit 0 only when no state stops a start that works today.
@see door-whole-there.py"""
import base64,importlib.util,json,os,random,sys
T=os.path.dirname(os.path.abspath(__file__));sys.path.insert(0,T);S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/")
def tool(n):
    s=importlib.util.spec_from_file_location(n.replace("-","_"),T+"/"+n+".py");m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
def main(stage,mac,times=200):
    import functools;d,o=tool("door-whole-there"),tool("own-texts");d.imports=functools.lru_cache(None)(d.imports);d.shows=functools.lru_cache(None)(d.shows);m=mac.removeprefix("g1-");b=[p for p in json.load(open(S+stage+"/stage.json",encoding="utf8"))["bases"] if p.endswith((".ts",".mjs",".mts",".json"))];new={p:open(S+stage+"/tree/"+p,encoding="utf8").read() for p in b if os.path.isfile(S+stage+"/tree/"+p)};there={}
    size=lambda p:os.path.getsize(L+p) if os.path.isfile(L+p) else 5000
    def fetch(ps):
        want=[p for p in ps if p not in there]
        if want:
            r=o.every(m,want,size,o.ask)
            if r is None or any(p not in r or (r[p] and len(r[p])!=64) for p in want):raise SystemExit("NO WHOLE ANSWER from "+mac)
            for p,x in r.items():there[p]=None if x is None else base64.b64decode(o.TEXTS[x]).decode("utf8","replace") if x in o.TEXTS else open(L+p,encoding="utf8").read() if x==o.sha(L+p) else None
    def state(on):
        def read(ps):
            fetch([p for p in ps if p not in on]);return {p:new[p] if p in on else there[p] for p in ps}
        return d.walk(read)[1]
    today=set(state(set()));names=sorted(new);random.seed(7);sets=[("all",set(names))]+[("only "+p[-50:],{p}) for p in names]+[("all but "+p[-50:],set(names)-{p}) for p in names]+[("mixture %d"%i,{p for p in names if random.random()<.5}) for i in range(times)];bad={}
    for n,on in sets:
        for x in set(state(on))-today:bad.setdefault(x,n)
    print(mac,"today:","a start works" if not today else f"{len(today)} missing already","|",len(sets),"states of arrival reckoned,",len(bad),"new faults")
    for (p,q,n),where in list(bad.items())[:8]:print("   ",p[-60:],"→",q[-60:],"|",n,"| first in:",where)
    return 1 if bad or today else 0
if __name__=="__main__":sys.exit(main(sys.argv[1],sys.argv[2],int((sys.argv[3:] or ["200"])[0])) if len(sys.argv)>2 else print(__doc__))
