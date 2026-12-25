import json,subprocess,os,base64,hashlib,sys,tempfile
root="/Users/ueli/Documents/semio"; D="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🗃️census"
def call(verb,arg):
    p=subprocess.run(["repo","fleet","mesh","call","g1-m01",verb,"--language=en","--input="+json.dumps(arg,ensure_ascii=False)],capture_output=True,text=True,timeout=200,cwd=root)
    t=p.stdout
    if "{" not in t: raise SystemExit(f"{verb} failed {p.returncode} {p.stderr[-300:]}")
    return json.JSONDecoder().raw_decode(t[t.find("{\n"):] if "{\n" in t else t[t.find("{"):])[0]["result"]
files=[];todo=[D]
while todo:
    r=call("listing",{"dirs":todo}); todo=[]
    assert not r["truncated"],r["truncated"]
    for row in r["rows"]:
        for e in row["entries"]:
            p=row["dir"]+"/"+e[0]
            (todo if e[1]=="d" else files).append(p)
print("\n".join(files))
rows=call("read",{"paths":files})["rows"]
got={}
for x in rows:
    assert "base64" in x,(x["path"],x.get("error"))
    b=base64.b64decode(x["base64"]); assert hashlib.sha256(b).hexdigest()==x["sha256"]; got[x["path"]]=b
assert set(got)==set(files)
for p in sorted(files,key=lambda q:(q.endswith("census/🟦️.ts"),q)):
    q=os.path.join(root,p)
    if os.path.lexists(q): print("EXISTS, left",p); continue
    os.makedirs(os.path.dirname(q),exist_ok=True)
    with open(q,"xb") as f: f.write(got[p])
    print("placed",len(got[p]),p[len(D)+1:])
