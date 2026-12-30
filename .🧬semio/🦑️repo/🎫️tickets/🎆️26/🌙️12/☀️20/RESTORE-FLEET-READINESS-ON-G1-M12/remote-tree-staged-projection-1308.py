"""🌳 Project a pinned remote Git tree onto the staged working delta."""
from collections import Counter,defaultdict
import hashlib,json,os,re,runpy,signal,subprocess,sys,threading,time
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
deadline=time.monotonic()+100
recursive_cache={}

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

def raw_tree(tree,pairs):
    """🪵 Read a named tree from the verified private packs or authorized host."""
    if tree in recursive_cache:
        return recursive_cache.pop(tree)
    batch.stdin.write(tree.encode()+b"\n")
    batch.stdin.flush()
    fields=batch.stdout.readline(128).split()
    if fields[:2]==[tree.encode(),b"tree"] and len(fields)==3:
        counts["privateTrees"]+=1
        size=int(fields[2])
        if size>2*1024**2:
            raise ValueError("private tree exceeds byte ceiling")
        raw=batch.stdout.read(size)
        if len(raw)!=size or batch.stdout.read(1)!=b"\n":
            raise ValueError("incomplete private tree")
        values=[]
        offset=0
        while offset<len(raw):
            space=raw.index(b" ",offset)
            end=raw.index(b"\0",space)
            name=raw[space+1:end]
            mode=raw[offset:space].decode().zfill(6)
            values.append((name,mode,raw[end+1:end+21].hex()))
            offset=end+21
    elif fields==[tree.encode(),b"missing"]:
        if counts["hostedTrees"]>=256 or time.monotonic()>=deadline:
            raise OverflowError("hosted tree request ceiling reached")
        if all(full.count(b"/")-rest.count(b"/")>=3 for rest,full in pairs) and (len(pairs)>=2 or any(rest.count(b"/")>=3 for rest,_ in pairs)):
            explore_subtree(tree)
            if tree in recursive_cache:
                return recursive_cache.pop(tree)
        counts["hostedTrees"]+=1
        if counts["hostedTrees"]%25==0:
            print(json.dumps({"hostedTrees":counts["hostedTrees"],"privateTrees":counts["privateTrees"]}),flush=True)
        endpoint=f"repos/usalu/semio/git/trees/{tree}"
        query="{sha,truncated,tree:[.tree[] | {path,mode,sha}]}"
        reply=json.loads(run(["repo","tools","exec","--light","gh","--","api",endpoint,"--jq",query],2*1024**2,10))
        if reply["sha"]!=tree or reply["truncated"]:
            raise ValueError("hosted tree is truncated or differs")
        values=[(os.fsencode(r["path"]),r["mode"],r["sha"]) for r in reply["tree"]]
    else:
        raise ValueError("unexpected private Git tree envelope")
    return bind_tree(tree,values)

def bind_tree(tree,values):
    """🔏 Re-encode and verify a complete Git tree before resolving any member."""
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

def explore_subtree(tree):
    """🪵 Retrieve and verify a bounded complete hosted subtree when profitable."""
    if time.monotonic()>=deadline:
        return
    endpoint=f"repos/usalu/semio/git/trees/{tree}?recursive=1"
    query="{sha,truncated,tree:[.tree[] | {path,mode,sha}]}"
    counts["recursiveRequests"]+=1
    try:
        reply=json.loads(run(["repo","tools","exec","--light","gh","--","api",endpoint,"--jq",query],4*1024**2,12))
    except (ValueError,subprocess.TimeoutExpired):
        return
    if reply["sha"]!=tree or reply["truncated"]:
        return
    directories={b"":tree}
    groups=defaultdict(list)
    for row in reply["tree"]:
        path=os.fsencode(row["path"])
        parent,_,name=path.rpartition(b"/")
        groups[parent].append((name,row["mode"],row["sha"]))
        if row["mode"]=="040000":
            if path in directories:
                raise ValueError("duplicate hosted subtree path")
            directories[path]=row["sha"]
    if not groups.keys()<=directories.keys():
        raise ValueError("hosted tree has an unlisted parent")
    verified={oid:bind_tree(oid,groups.get(path,[])) for path,oid in directories.items()}
    counts["recursiveVerifiedTrees"]+=len(verified)
    recursive_cache.update(verified)

def project(tree,pairs,result):
    """📍 Resolve exact archived entries without following any alternate name."""
    try:
        children=raw_tree(tree,pairs)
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
prior=source["pinned"](ticket/"🗑️generated/remote-tree-staged-projection-1305.json","31137ae483adb5874feab3e29c59c5bc2470bb13111e97b8b3d93b60a1439bfc")
old=json.loads(prior)
if old["remoteTree"]!=remote_tree or len(old["records"])!=len(local):
    raise ValueError("earlier projection scope differs")
resolved={}
for row in old["records"]:
    path=os.fsencode(row["path"])
    if local[path]!=(tuple(row["base"]),tuple(row["staged"])):
        raise ValueError("staged input changed since earlier projection")
    if row["archived"] is not None:
        resolved[path]=tuple(row["archived"])
counts["reusedExactRows"]=len(resolved)
with subprocess.Popen(git+["cat-file","--batch"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,env=env,start_new_session=True) as batch:
    timer=threading.Timer(150,lambda: os.killpg(batch.pid,signal.SIGKILL))
    timer.start()
    try:
        project(remote_tree,[(path,path) for path in sorted(local) if path not in resolved],resolved)
        batch.stdin.close()
        if batch.wait(timeout=5)!=0:
            raise ValueError("private Git batch reader failed")
    finally:
        timer.cancel()
        if batch.poll() is None:
            os.killpg(batch.pid,signal.SIGKILL)
records=[]
for path,(base,staged) in sorted(local.items()):
    archived=resolved.get(path)
    outcome="not_observed" if archived is None else "matches_staged" if archived==staged else "matches_checkout_base" if archived==base else "differs_from_both"
    counts[outcome]+=1
    records.append({"path":os.fsdecode(path),"base":base,"staged":staged,"archived":archived,"outcome":outcome})
source["pinned"](hold,source["INDEX_SHA"])
out=ticket/"🗑️generated/remote-tree-staged-projection-1308.json"
with out.open("x") as f:
    json.dump({"remoteTree":remote_tree,"counts":counts,"records":records},f,ensure_ascii=False)
print({**counts,"sha256":hashlib.sha256(out.read_bytes()).hexdigest()})
