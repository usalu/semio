"""For every path of a list: does git history hold it, which commit added, changed or deleted it last, and is it in HEAD. Reads git only. Arguments: list, table of importers, output json."""
import collections,json,os,subprocess,sys,time
os.chdir("/Users/ueli/Documents/semio");e={**os.environ,"GIT_OPTIONAL_LOCKS":"0","GIT_NO_LAZY_FETCH":"1","GIT_LITERAL_PATHSPECS":"1"};g=lambda *a:subprocess.run(["git","-c","core.fsmonitor=false","-c","core.quotepath=off",*a],capture_output=True,env=e)
P=[p for p in open(sys.argv[1],encoding="utf-8").read().split("\n") if p];here=[p for p in P if os.path.exists(p)];t0=time.time()
o=g("log","--all","--no-renames","-m","--name-status","--format=%x01%H %ct %s","--",*P);print("log",o.returncode,o.stderr.decode()[:300],round(time.time()-t0),"s");H=collections.defaultdict(list);c=None
for l in o.stdout.decode("utf-8","replace").split("\n"):
    if l.startswith("\x01"): c=l[1:].split(" ",2)
    elif "\t" in l: s,p=l.split("\t",1);H[p].append((int(c[1]),s[0],c[0],c[2][:90]))
S=set(P);R={p:sorted(set(H[p]),reverse=True) for p in P if H.get(p)};head=set(filter(None,g("ls-tree","-r","--name-only","-z","HEAD","--",*P).stdout.decode("utf-8","replace").split("\0")))
print("paths",len(P),"on live by now",len(here),"with a history",len(R),"in HEAD",len(head&S))
last=collections.Counter((time.strftime("%Y-%m-%d %H:%M",time.localtime(r[0][0])),r[0][1],r[0][2][:11],r[0][3]) for r in R.values())
for k,n in last.most_common(20): print(n,*k)
json.dump({"history":R,"head":sorted(head&S),"live":here,"never":[p for p in P if p not in R]},open(sys.argv[3],"w",encoding="utf-8"),ensure_ascii=False,indent=1)
