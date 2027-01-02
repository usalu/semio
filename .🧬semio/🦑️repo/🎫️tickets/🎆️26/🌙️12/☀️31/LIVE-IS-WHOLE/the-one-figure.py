"""📏️ The one figure: files named by live and missing there, code and tests apart, from fast-landings' left-behind-now.json (names sent in the last eight days), each with what the running Macs hold. Writes left-behind-kept.json (the kept list) and adds a line to left-behind-figure.tsv. Reads only on the Macs. Usage, from the checkout root: python3 -I the-one-figure.py"""
import sys;"--old" in sys.argv and (sys.argv.remove("--old") or True) or sys.exit("STOPS: this older program does not say when a Mac gives no real answer (too large, left for the next call, no answer). Move it to ask_mac.py first, or run it with --old and read its numbers as at least.")
import collections,json,os,subprocess,time
D=os.path.dirname(os.path.abspath(__file__))+"/";F=os.path.expanduser("~/.local/share/semio/fast-landings/left-behind-now.json");L=json.load(open(F,encoding="utf8"));made=L["at"][11:16];L=[x for v in L["files"].values() for x in (v if isinstance(v,list) else [v])];X=collections.OrderedDict()
for r in L:
    if not os.path.lexists(r["path"]):X.setdefault(r["path"],[]).append(r)
test=lambda p:any(k in p for k in("🧪️","/tests/",".test.","_test.","_tests.","🧫️"));kind=lambda p:"tests" if test(p) or all(test(r["namedBy"]) for r in X[p]) else "code";dirs=sorted({os.path.dirname(p) for p in X});at=collections.defaultdict(dict);silent=[]
for m in("m01","m07","m10","m14","m15","m16","m18","m21"):
    try:
        for i in range(0,len(dirs),50):
            for w in json.loads(subprocess.run(["repo","fleet","mesh","call","g1-"+m,"listing","--json","--language=en","--input="+json.dumps({"dirs":dirs[i:i+50]},ensure_ascii=False)],capture_output=True,text=True,timeout=45).stdout)["result"]["rows"]:
                for e in w.get("entries",[]):
                    p=w["dir"]+"/"+e[0]
                    if p in X:at[p][m]=[e[2],time.strftime("%d %b %H:%M:%S",time.localtime(e[3]/1000))]
    except Exception:silent.append(m)
place=lambda p:"nobody" if not at[p] else "one Mac" if len(at[p])==1 else "several Macs";c=collections.Counter((kind(p),place(p)) for p in X);tot={k:sum(v for (a,_),v in c.items() if a==k) for k in("code","tests")}
json.dump({"read":time.strftime("%Y-%m-%d %T"),"list of":made,"silent":silent,"files":[{"path":p,"kind":kind(p),"place":place(p),"macs":at[p],"missingSince":X[p][0].get("missingSince"),"namedBy":sorted({r["namedBy"] for r in X[p]})} for p in X]},open(D+"left-behind-kept.json","w",encoding="utf8"),ensure_ascii=False,indent=0)
n=not os.path.exists(D+"left-behind-figure.tsv");f=open(D+"left-behind-figure.tsv","a",encoding="utf8");n and f.write("time\tcode\tcode on one Mac\tcode on several\tcode nobody\ttests\ttests on one Mac\ttests on several\ttests nobody\tsilent\n");f.write("\t".join(map(str,[time.strftime("%Y-%m-%d %H:%M"),*(y for k in("code","tests") for y in(tot[k],c[k,"one Mac"],c[k,"several Macs"],c[k,"nobody"])),",".join(silent) or "-"]))+"\n")
print(time.strftime("%T"),"list of",made,"| CODE",tot["code"],{q:c["code",q] for q in("one Mac","several Macs","nobody")},"| TESTS",tot["tests"],{q:c["tests",q] for q in("one Mac","several Macs","nobody")},"| silent",silent or "nobody")
for p in X:
    if kind(p)=="code":print("  ",place(p),p[-100:],", ".join(f"{m} {v[1][7:]}" for m,v in at[p].items()),"<-",X[p][0]["namedBy"][-45:])
