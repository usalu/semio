import json,os,sys,tomllib
from pathlib import PurePosixPath
def close(files,roots):
    def load(path):
        return tomllib.loads(files[path]) if path in files else None
    work=load("Cargo.toml")["workspace"]
    names={}
    for path in files:
        if path.endswith("/Cargo.toml") and path.count("/")==2:
            try:names[tomllib.loads(files[path])["package"]["name"]]=str(PurePosixPath(path).parent)
            except Exception:pass
    seen,pending=[],[names[name] for name in roots]
    while pending:
        directory=pending.pop()
        if directory in seen:continue
        seen.append(directory)
        document=tomllib.loads(files[directory+"/Cargo.toml"])
        for kind in("dependencies","dev-dependencies","build-dependencies"):
            for alias,value in document.get(kind,{}).items():
                base=directory
                if value.get("workspace"):value,base=work["dependencies"][alias],"."
                if "path" in value:pending.append(os.path.normpath(base+"/"+value["path"]))
    return sorted(directory+"/Cargo.toml" for directory in seen)
request=json.load(sys.stdin)
print(json.dumps(close(request["files"],request["packages"])))
