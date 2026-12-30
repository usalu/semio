"""🛡️ Independent read-only oracle for a sealed static Pages installation."""
import hashlib
import json
from pathlib import Path
import re
import sys
import unicodedata

def sha(data):
    return hashlib.sha256(data).hexdigest()

def walk(root, checkout=False):
    found={}
    def scan(directory, prefix=""):
        for path in directory.iterdir():
            name=prefix+path.name
            if checkout and name==".git":
                if path.is_symlink() or not path.is_dir(): raise ValueError("invalid git directory")
                continue
            if path.is_symlink(): raise ValueError("symbolic link")
            if path.is_dir(): scan(path,name+"/")
            elif path.is_file():
                if checkout and (name in {".gitattributes",".gitignore","README.md"} or name.startswith(".github/workflows/")): continue
                found[name]=path
            else: raise ValueError("nonregular file")
    scan(root)
    return found

def check(source,target,seal,host):
    source,target=source.resolve(),target.resolve()
    if source==target or source in target.parents or target in source.parents: raise ValueError("overlapping directories")
    if not re.fullmatch(r"[a-z0-9-]+(?:\.[a-z0-9-]+)+",host): raise ValueError("invalid host")
    if seal.get("schema")!="semio.pdf.pages-static-site/v1" or seal.get("site")!=source.name or not re.fullmatch(r"[0-9a-f]{64}",str(seal.get("captureSha256"))): raise ValueError("invalid seal")
    source_files=walk(source)
    rows=sorted([[unicodedata.normalize("NFC",name),path.stat().st_size,sha(path.read_bytes())] for name,path in source_files.items()],key=lambda row:row[0].encode("utf-8"))
    digest=sha(json.dumps(rows,ensure_ascii=False,separators=(",",":")).encode())
    if digest!=seal.get("sha256") or len(rows)!=seal.get("files") or sum(row[1] for row in rows)!=seal.get("bytes"): raise ValueError("source seal mismatch")
    entries=[source_files[name] for name in ("index.html","🌐️.html") if name in source_files]
    if not entries or len({sha(path.read_bytes()) for path in entries})!=1: raise ValueError("entry mismatch")
    expected={}
    ignored={"index.html","🌐️.html","404.html","CNAME",".nojekyll"}
    for name,path in source_files.items():
        if name.endswith(".map"): raise ValueError("source map")
        if name not in ignored and path.name not in {"🧾️sources.json",".semio-pdf-site"}: expected[name]=sha(path.read_bytes())
    expected.update({"index.html":sha(entries[0].read_bytes()),"404.html":sha(entries[0].read_bytes()),".nojekyll":sha(b"")})
    git=target/".git"
    if git.is_symlink() or not git.is_dir(): raise ValueError("missing git directory")
    actual=walk(target,True)
    manifest=actual.pop(".semio-pdf-pages.json",None)
    if manifest is None: raise ValueError("missing deployment manifest")
    recorded=json.loads(manifest.read_text(encoding="utf-8"))
    spellings=tuple((host+end).encode("ascii") for end in ("","\n","\r\n"))
    if not isinstance(recorded,dict) or recorded.get("CNAME") not in {sha(value) for value in spellings}: raise ValueError("manifest host mismatch")
    retained={name:value[9:] for name,value in recorded.items() if isinstance(value,str) and value.startswith("retained:")}
    for name,value in retained.items():
        if name in expected or not re.fullmatch(r"🧶️bundles/(?:[^/]+/)*[^/]+-[A-Za-z0-9_-]{8}\.[a-z0-9]+",name) or not re.fullmatch(r"[0-9a-f]{64}",value): raise ValueError("invalid retained bundle")
    if set(actual)!=(set(expected)|set(retained)|{"CNAME"}): raise ValueError("checkout inventory mismatch")
    if actual["CNAME"].read_bytes() not in spellings: raise ValueError("installed host mismatch")
    if {name:value for name,value in recorded.items() if name not in retained}!={**expected,"CNAME":recorded["CNAME"]}: raise ValueError("manifest mismatch")
    expected.update(retained)
    if any(sha(actual[name].read_bytes())!=expected[name] for name in expected): raise ValueError("asset mismatch")
    return {"pass":True,"files":len(actual)}

if __name__=="__main__":
    try:
        source,target,seal,*rest=sys.argv[1:]
        print(json.dumps(check(Path(source),Path(target),json.loads(Path(seal).read_text(encoding="utf-8")),rest[0] if rest else "pdf.semio-tech.com")))
    except (ValueError,OSError,KeyError,TypeError) as error:
        print(str(error),file=sys.stderr)
        raise SystemExit(1)
