"""🐍️ Independently group original Cargo test arguments by owning workspace."""
import json, sys
v=json.load(open(sys.argv[1],encoding="utf8"))
groups={}
for part in v["parts"]:
    package=next(item for item in v["packages"] if item["package"]==part["package"])
    groups.setdefault(package.get("workspace","Cargo.toml"),[]).append(part)
out=[]
for workspace,parts in groups.items():
    args=["cargo","--store=shared","--configuration=prototype","--","test"]
    if workspace!="Cargo.toml": args += ["--manifest-path",workspace]
    for name in dict.fromkeys(part["package"] for part in parts): args += ["-p",name]
    args += ["--lib","--no-fail-fast","--"]
    args += list(dict.fromkeys(f for part in parts for f in part["filters"]))
    out.append({"workspace":workspace,"args":args+["--exact"]})
print(json.dumps(out,ensure_ascii=False))
