"""🔒 Observe ignored working variants that overlap the held queue."""
from collections import Counter
import hashlib,json,os,runpy,stat,unicodedata
from pathlib import Path

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
source=runpy.run_path(str(ticket/"held-queue-working-delta.py"))
ops=runpy.run_path(str(ticket/"queue-overlap-working-custody.py"))
pinned=source["pinned"]
ignored_sha="a1831e9bbd73eceee9f73d288c5fd396822e198dd45f96e85fd2e7768b357d1f"
scoped=json.loads(pinned(generated/"held-untracked-paths-1344.json",ignored_sha))
excluded=json.loads(pinned(source["VAULT"]/"protected-receive-paths-2545.json","a7735bd2a0ad02646eea529c08418d1d1b0a6f2cbb7250789be27c3b399856f3"))
if len(scoped["records"])!=207 or len(excluded)!=2545:
    raise ValueError("unexpected held cohort")
fold=lambda p:unicodedata.normalize("NFC",p).casefold()
protected={fold(path) for path in excluded}
parents=lambda p:{p[:i] for i,c in enumerate(p) if c=="/"}
protected_parents={q for p in protected for q in parents(p)}
root=Path.cwd()
pinned(root/".git/index",source["INDEX_SHA"])
records=[]
counts=Counter()
suffixes=Counter()
total=0
fd=os.open(root,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
try:
    for row in scoped["records"]:
        path=row["path"]
        if any(part in (".git",".cache",".claude","🗑️generated") for part in Path(path).parts):
            raise ValueError("private path escaped scope")
        dirs,parent,leaf=ops["parent_of"](fd,path)
        try:
            candidate=os.open(leaf,os.O_RDONLY|os.O_NOFOLLOW|getattr(os,"O_NONBLOCK",0),dir_fd=parent)
            try:
                before=os.fstat(candidate)
                if not stat.S_ISREG(before.st_mode) or before.st_size>2*1024**2 or total+before.st_size>16*1024**2:
                    raise ValueError("ignored variant exceeds regular-file scope")
                sha=ops["hash_file"](candidate)
                current=os.stat(leaf,dir_fd=parent,follow_symlinks=False)
                if ops["identity"](before)!=ops["identity"](current) or ops["identity"](before)!=ops["identity"](os.fstat(candidate)) or not ops["stable_dirs"](dirs):
                    raise ValueError("ignored working variant moved")
            finally:
                os.close(candidate)
        finally:
            for d,_,_ in reversed(dirs):
                os.close(d)
        total+=before.st_size
        working=["put",sha,before.st_size,bool(before.st_mode&0o100)]
        same=working==row["queue"]
        key=fold(path)
        already=key in protected or key in protected_parents or bool(parents(key)&protected)
        counts["sameQueue" if same else "different"]+=1
        counts["protectedDifferent" if already else "unprotectedDifferent"]+=not same
        if not same:
            suffix=Path(path).suffix.lower()
            suffixes[suffix if suffix in (".json",".ts",".txt",".md",".yaml",".yml",".svg",".png",".jpg",".wasm",".js",".rs",".zip",".toml") else "other"]+=1
            records.append({**row,"working":working,"protected":already})
finally:
    os.close(fd)
pinned(root/".git/index",source["INDEX_SHA"])
out=generated/"held-untracked-working-variants-1344.json"
with out.open("x") as f:
    json.dump({"selectionSha256":ignored_sha,"counts":counts,"workingBytes":total,"changedSuffixes":suffixes,"variants":records},f,ensure_ascii=False)
print({"counts":counts,"workingBytes":total,"changedSuffixes":suffixes,"sha256":hashlib.sha256(out.read_bytes()).hexdigest()})
