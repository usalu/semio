"""🌳 Project a pinned remote Git tree onto the staged working delta."""
from collections import Counter,defaultdict
import hashlib,json,os,re,runpy,signal,subprocess,sys,threading
from pathlib import Path

ticket=Path(sys.argv[1])
source=runpy.run_path(str(ticket/"held-queue-working-delta.py"))
head="f7277870b18d964408cebef473913eea67e1f6ed"
remote_tree="0f2206291eb975a6c5df0d1199baa532476b6018"
vault=source["VAULT"]
idx=vault/("g1-m12-20261227-index-"+source["INDEX_SHA"][:16])
hold=Path.cwd()/".git/index"
git=["repo","tools","exec","--light","git","--","--no-optional-locks"]
env={k:v for k,v in os.environ.items() if not k.startswith("GIT_")}
env.update(GIT_INDEX_FILE=str(idx),GIT_NO_LAZY_FETCH="1",GIT_OBJECT_DIRECTORY=str(vault/"g1-m12-20261227-private-checkpoint-packs-1212/objects"),GIT_ALTERNATE_OBJECT_DIRECTORIES=str(vault/"g1-m12-20261227-local-git-pack-supplement-1225/objects"))
absent=("000000","0"*40)
counts=Counter()

def run(command,limit,seconds):
    """🧰 Bound command time and accepted output."""
    with subprocess.Popen(command,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,env=env,start_new_session=True) as child:
        timer=threading.Timer(seconds,lambda: os.killpg(child.pid,signal.SIGKILL))
        timer.start()
        try:
            data=child.stdout.read(limit+1)
            if len(data)>limit or child.wait()!=0:
                raise ValueError("tool output exceeded budget or command failed")
        finally:
            timer.cancel()
            if child.poll() is None:
                os.killpg(child.pid,signal.SIGKILL)
    return data

def raw_tree(tree):
    """🪵 Read a named tree from the verified private packs or authorized host."""
    local=subprocess.run(git+["cat-file","-t",tree],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,env=env,timeout=5)
    if local.returncode==0 and local.stdout.strip()==b"tree":
        counts["privateTrees"]+=1
        data=run(git+["ls-tree","-z",tree],2*1024**2,10)
        values=[]
        for row in data.split(b"\0"):
            if not row:
                continue
            meta,name=row.split(b"\t",1)
            mode,_,oid=meta.decode().split()
            values.append((name,mode,oid))
    else:
        if counts["hostedTrees"]>=64:
            raise OverflowError("hosted tree request ceiling reached")
        counts["hostedTrees"]+=1
        endpoint=f"repos/usalu/semio/git/trees/{tree}"
        query="{sha,truncated,tree:[.tree[] | {path,mode,sha}]}"
        reply=json.loads(run(["repo","tools","exec","--light","gh","--","api",endpoint,"--jq",query],2*1024**2,10))
        if reply["sha"]!=tree or reply["truncated"]:
            raise ValueError("hosted tree is truncated or differs")
        values=[(os.fsencode(r["path"]),r["mode"],r["sha"]) for r in reply["tree"]]
    if len({v[0] for v in values})!=len(values):
        raise ValueError("duplicate tree path")
    digest=bytearray()
    for name,mode,oid in sorted(values,key=lambda v:v[0]+(b"/" if v[1]=="040000" else b"")):
        if not name or b"/" in name or b"\0" in name or mode not in ("040000","100644","100755","120000","160000") or not re.fullmatch("[a-f0-9]{40}",oid):
            raise ValueError("invalid tree entry")
        digest.extend(mode.lstrip("0").encode()+b" "+name+b"\0"+bytes.fromhex(oid))
    if hashlib.sha1(f"tree {len(digest)}\0".encode()+digest).hexdigest()!=tree:
        raise ValueError("tree object digest differs")
    return {name:(mode,oid) for name,mode,oid in values}

def project(tree,pairs,result):
    """📍 Resolve exact archived entries without following any alternate name."""
    try:
        children=raw_tree(tree)
    except OverflowError:
        return
    grouped=defaultdict(list)
    for remaining,full in pairs:
        leaf,sep,rest=remaining.partition(b"/")
        row=children.get(leaf,absent)
        if not sep or row[0]!="040000":
            result[full]=row if not sep else absent
        else:
            grouped[row[1]].append((rest,full))
    for child,paths in grouped.items():
        project(child,paths,result)

source["pinned"](idx,source["INDEX_SHA"])
source["pinned"](hold,source["INDEX_SHA"])
raw=run(git+["diff","--raw","--no-renames","--no-abbrev","-z","--cached",head,"--"],8*1024**2,30)
tokens=raw.split(b"\0")
if tokens[-1] or len(tokens)!=13147:
    raise ValueError("wrong staged delta shape")
local={}
for header,path in zip(tokens[0:-1:2],tokens[1:-1:2]):
    oldmode,newmode,oldoid,newoid,state=header.decode().split(" ")
    local[path]=((oldmode[1:],oldoid),(newmode,newoid))
resolved={}
project(remote_tree,[(path,path) for path in sorted(local)],resolved)
records=[]
for path,(base,staged) in sorted(local.items()):
    archived=resolved.get(path)
    outcome="not_observed" if archived is None else "matches_staged" if archived==staged else "matches_checkout_base" if archived==base else "differs_from_both"
    counts[outcome]+=1
    records.append({"path":os.fsdecode(path),"base":base,"staged":staged,"archived":archived,"outcome":outcome})
source["pinned"](hold,source["INDEX_SHA"])
out=ticket/"🗑️generated/remote-tree-staged-projection-1259.json"
with out.open("x") as f:
    json.dump({"remoteTree":remote_tree,"counts":counts,"records":records},f,ensure_ascii=False)
print({**counts,"sha256":hashlib.sha256(out.read_bytes()).hexdigest()})
