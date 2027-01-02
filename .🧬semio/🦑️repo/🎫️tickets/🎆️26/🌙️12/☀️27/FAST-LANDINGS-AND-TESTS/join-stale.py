#!/usr/bin/env python3
"""🧷️ join-stale.py look | lay <part of a path>...: the sendings on an older base that still stand on live (older-base.py, `stale`), with what git's own joining of both changes gives against live. `lay` writes the joined texts of the named ones as one HELD stage `joined-again-<day>-<time>`, only where both join without a collision, live is still the text sent, and the place is not closed; prints the sum. Takes no text from anybody: both changes stand in it.
THE OTHER SIDE, `REFUSED`: where the newer text was older than fifteen minutes (`StaleWriterPolicy`, graceSeconds 900), every Mac refuses the sending, and nobody tells its author (change-sets, 1 January 2027, 14:12). Shown as long as lines the author had added stand nowhere in that file on live; joined then with live as it is now.
@see older-base.py, place-open.py"""
import difflib,hashlib,importlib.util,json,os,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));KEPT=os.path.expanduser("~/.local/share/semio/fast-landings");S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/")
def tool(n):
    s=importlib.util.spec_from_file_location(n.replace("-","_"),T+"/"+n+".py");m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
def main(words):
    o=tool("older-base");rows=[r for r in json.load(open(KEPT+"/older-base-now.json",encoding="utf8")) if r.get("kind")=="stale"];out={}
    for r in rows:
        p=r["path"];live=open(L+p,"rb").read() if os.path.isfile(L+p) else b""
        taken=hashlib.sha256(live).hexdigest()==r["sent"];base,sent=o.blob(r["base"]),o.blob(r["sent"])
        if not taken:
            a,b,c=o.lines(sent),o.lines(base),o.lines(live)
            if None in(a,b,c) or not (a-b)-c:continue
        root=o.blob(r["ancestor"]) if r.get("ancestor") else base;j=o.join(root,o.blob(r["builtOn"]),live) if taken else o.join(root,live,sent)
        if j==live:continue
        print(("TAKEN,   " if taken else "REFUSED OR REPLACED SINCE, ")+("joins   " if j is not None else "collides"),r["at"][11:],r["sender"],"over",r["author"],"|",p[-110:])
        if j is not None:out[p]=(live,j,r);(print("\n".join("    "+x[:200] for x in list(difflib.unified_diff(live.decode().split("\n"),j.decode().split("\n"),lineterm="",n=0))[2:26])) if "-v" in words else None)
    if words[:1]!=["lay"]:return 0
    shut={p for p,_ in tool("place-open").shut(out,open(T+"/closed-places.txt",encoding="utf8").read().split("\n"))};pick={p:v for p,v in out.items() if p not in shut and any(w in p for w in words[1:] if w!="-v")}
    if not pick:print("nothing to lay");return 1
    n="joined-again-"+time.strftime("%d-%H%M%S");d=S+n+"-stage/";subprocess.run([sys.executable,"-I",T+"/held.py","--hold",n,"laid by join-stale.py, to be looked at"],capture_output=True)
    for p,(l,j,r) in pick.items():os.makedirs(os.path.dirname(d+"tree/"+p),exist_ok=True);open(d+"tree/"+p,"wb").write(j)
    json.dump({"version":1,"id":n,"lane":"agent","title":"Both changes together again, where a sending built on an older text had replaced a newer one: "+"; ".join(f"{r['sender']} over {r['author']}, {r['at'][5:16]}" for l,j,r in pick.values()),"after":[],"deletes":[],"bases":{p:hashlib.sha256(l).hexdigest() for p,(l,j,r) in pick.items()}},open(d+"stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);print(subprocess.run([sys.executable,"-I",T+"/stage-sum.py",n+"-stage"],capture_output=True,text=True).stdout.strip());return 0
if __name__=="__main__":sys.exit(main(sys.argv[1:]) if sys.argv[1:2] in(["look"],["lay"]) else print(__doc__))
