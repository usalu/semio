"""🔎️ Content rules and static references of a proof site: `python3 -I check.py <site>`."""
import os,re,sys,gzip,urllib.parse
site=sys.argv[1]; bad=[]; files={}
for root,_,names in os.walk(site):
    for name in names:
        path=os.path.join(root,name); files[os.path.relpath(path,site)]=os.path.getsize(path)
for name,size in files.items():
    if size>=100_000_000: bad.append(f"too large {size} {name}")
    data=open(os.path.join(site,name),"rb").read()
    if name.endswith((".gz",".gz.bin")): data=gzip.decompress(data)
    for pattern in (rb"/Users/[A-Za-z]",rb"-----BEGIN [A-Z ]*PRIVATE KEY",rb"ueli"+rb"/Documents"):
        hit=re.search(pattern,data)
        if hit: bad.append(f"{pattern!r} in {name}: {data[max(0,hit.start()-40):hit.end()+60]!r}")
    if name.endswith((".js",".css",".html")):
        text=data.decode("utf8","replace")
        for ref in re.findall(r'(?:new URL\(|from\s*|import\s*\(?\s*|url\(|(?:src|href)=)["\'`](\.{0,2}/[^"\'`$)]+?\.(?:js|mjs|css|wasm|woff2?|ttf|svg|ico|png|json))["\'`)]',text):
            base="" if ref.startswith("/") else os.path.dirname(name)
            target=os.path.normpath(os.path.join(base,urllib.parse.unquote(ref).lstrip("/")))
            if target not in files and not os.path.exists(os.path.join(site,target)): bad.append(f"missing {ref} <- {name}")
print(len(files),"files,",sum(files.values()),"bytes,",len(bad),"findings")
for line in sorted(set(bad))[:60]: print(line[:400])
sys.exit(1 if bad else 0)
