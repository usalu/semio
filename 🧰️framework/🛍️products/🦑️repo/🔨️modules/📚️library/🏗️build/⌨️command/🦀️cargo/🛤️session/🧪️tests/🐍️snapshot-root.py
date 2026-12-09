import json,posixpath,sys

def manifest(words,cwd):
    head=words[:words.index("--")] if "--" in words else words
    explicit=None
    for i,word in enumerate(head):
        if word=="--manifest-path" and i+1<len(head):
            explicit=head[i+1];break
    if explicit is None:
        for word in head:
            if word.startswith("--manifest-path="):
                explicit=word[len("--manifest-path="):];break
    return posixpath.normpath(posixpath.join(cwd,explicit or "Cargo.toml"))

def source(root,manifest_path,overlay):
    base=posixpath.normpath(overlay.strip()) if overlay and overlay.strip() else None
    if base and manifest_path.startswith(base+"/"):return base
    return root

rows=json.load(open(sys.argv[1],encoding="utf8"))
for row in rows:
    got=manifest(row["words"],row["cwd"])
    assert got==row["manifest"],(row["name"],got)
    assert source(row["root"],got,row["overlay"])==row["source"],row["name"]
print("ok",len(rows))
