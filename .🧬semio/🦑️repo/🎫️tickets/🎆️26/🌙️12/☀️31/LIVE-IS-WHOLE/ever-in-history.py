"""📜️ For new files that are to land or have landed: was the path ever in the history, and if so, which commit deleted it last; and do live's ignore rules exclude it. Only reads git. Usage, from the checkout root: python3 -I ever-in-history.py <stage | file with paths, one a line>…"""
import json,os,subprocess,sys
S=os.path.expanduser("~/.local/share/semio/");P={}
for a in sys.argv[1:]:
    f=S+a+"/stage.json"
    for p in (json.load(open(f,encoding="utf8"))["bases"] if os.path.isfile(f) else [l.strip("\n") for l in open(a,encoding="utf8") if l.strip()]):P.setdefault(p,a)
g=lambda *a,i=None:subprocess.run(["git","-c","core.quotepath=off","--no-optional-locks",*a],input=i,capture_output=True,text=True,timeout=100)
L=list(P);seen={}
for i in range(0,len(L),60):
    r=g("log","--format=%x01%h %ad","--date=iso","--name-status","--no-renames","--",*[":(literal)"+p for p in L[i:i+60]])
    if r.returncode:sys.exit(r.stderr[-300:])
    c=""
    for l in r.stdout.split("\n"):
        if l[:1]=="\x01":c=l[1:]
        elif "\t" in l:k,p=l.split("\t",1);seen.setdefault(p,(k,c))
ign=set(g("check-ignore","--no-index","--stdin","-z",i="\0".join(L)+"\0").stdout.split("\0"))-{""}
print(len(L),"paths | in history",len([p for p in L if p in seen]),"| ignored",len(ign&set(L)))
for p in L:
    if p in seen:print(seen[p][0],seen[p][1],P[p][-34:],p[-95:])
    if p in ign:print("IGNORED",p[-110:])
