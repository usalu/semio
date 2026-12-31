"""🔁️ Which errors of a joint type check are live's own. `lay <log> <joint stage> <new stage> <live log>...` lays a CHECK-ONLY stage with live's own text (and one empty line, so that it is judged) of every file whose errors no live log shows yet; `say <log> <joint stage> <live log>...` answers per file `old` or `NEW`, by line, column and code; a file the stages change themselves is compared by code and count only, since its lines move."""
import collections,hashlib,json,os,re,sys
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/")
def errors(log):
    d=collections.defaultdict(set)
    for p,l,c,k in re.findall(r"^([^\s:(][^:(]*?\.(?:ts|tsx|mts))\((\d+),(\d+)\): error (TS\d+)",open(log,encoding="utf8",errors="replace").read(),re.M):d[p].add((int(l),int(c),k))
    return d
def more(own,a,b):
    return sorted((collections.Counter(k for *_,k in a)-collections.Counter(k for *_,k in b)).elements()) if own else sorted(a-b)
mode,log,joint=sys.argv[1:4];rest=sys.argv[4:];bases=json.load(open(S+joint+"/stage.json"))["bases"];found=errors(log);new=rest.pop(0) if mode=="lay" else "";live=collections.defaultdict(set)
for f in rest:
    for p,v in errors(f).items():live[p]|=v
open_={p:x for p,v in found.items() if (x:=more(p in bases,v,live[p]))}
if mode=="say":
    for p,v in sorted(found.items()):print("NEW" if p in open_ else "old","own " if p in bases else "imports",len(v),p[-90:],open_.get(p,"")or"")
    print(len(found)-len(open_),"files old on live,",len(open_),"not");sys.exit(1 if open_ else 0)
b={}
for p in open_:
    if not os.path.isfile(L+p):print("no such file on live, so the stage's own:",p[-90:]);continue
    t=open(L+p,encoding="utf8").read();q=S+new+"/tree/"+p;os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"w",encoding="utf8").write(t+"\n");b[p]=hashlib.sha256(t.encode()).hexdigest()
like=json.load(open(S+joint+"/stage.json"));json.dump({**like,"id":new,"title":"CHECK ONLY, never landed: live's own text of files with type errors","bases":b,"deletes":[]},open(S+new+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);print(len(b),"files laid in",new)
