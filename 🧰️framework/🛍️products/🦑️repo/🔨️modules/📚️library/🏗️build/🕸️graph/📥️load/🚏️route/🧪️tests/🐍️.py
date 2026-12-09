import json,re,sys,os
fixture=json.load(open(sys.argv[1]))
here=os.path.dirname(os.path.abspath(sys.argv[1]))
def authority(row): return row["root"] if row["sourceRoot"] is None else row["sourceRoot"]
def generation(row): return (not row["baseline"]) and row["sourceRoot"] is None
calls=fixture["registryCalls"]
text=open(os.path.normpath(os.path.join(here,calls["file"])),encoding="utf8").read()
found=[]
start=0
while True:
    at=text.find(calls["callee"],start)
    if at<0: break
    i=at+len(calls["callee"]);depth=1;arg=""
    while depth:
        c=text[i]
        if c=="(": depth+=1
        elif c==")":
            depth-=1
            if depth==0: break
        if c=="," and depth==1: break
        arg+=c;i+=1
    found.append(arg.strip())
    start=at+1
print(json.dumps({"authority":{r["id"]:authority(r) for r in fixture["authorityRoot"]},"generation":{r["id"]:generation(r) for r in fixture["generation"]},"registryArguments":found},ensure_ascii=False))
