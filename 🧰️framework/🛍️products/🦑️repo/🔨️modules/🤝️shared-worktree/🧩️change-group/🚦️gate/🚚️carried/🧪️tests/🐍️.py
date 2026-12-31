"""🔮️ Second reading of the log vector: located errors by crate directory and built crates from the JSON lines."""
import json,posixpath,re,sys
F=json.load(open(sys.argv[1],encoding="utf8"));W=F["workspace"];errors,built={},[]
for line in F["log"].splitlines():
    if line.startswith("{"):
        row=json.loads(line)
        if row["reason"]=="compiler-artifact":built.append(row["package_id"].split("#")[1].split("@")[0])
for code,message,file,at in re.findall(r"(?m)^error(?:\[(E\d+)\])?: (.*)\n[ \t]*--> (.+):(\d+):\d+",F["log"]):
    file=file.split("/f/w/0/t/")[1] if "/f/w/0/t/" in file else posixpath.normpath(posixpath.join(W,file))
    owner=max((len(root),crate["name"]) for crate in F["crates"] for root in crate["roots"] if file.startswith(root+"/"))[1]
    errors[owner]={**({"code":code} if code else {}),"message":message,"file":posixpath.relpath(file,W),"line":int(at)}
print(json.dumps({"kind":"cargo","exitCode":F["exitCode"],"errors":errors,"built":built}))

