import sys,os,re,subprocess,json
# usage: RS84-chk.py <stage dir> <tipdir> : exports of tip missing in stage tree + bun syntax check of every touched .ts
S,T=sys.argv[1:3]
pat=re.compile(r"export\s+(?:declare\s+)?(?:async\s+)?(?:const|let|function\*?|class|type|interface|enum)\s+([A-Za-z0-9_$]+)")
bad=0
for dp,_,fs in os.walk(S+"/tree"):
    for f in fs:
        a=dp+"/"+f;p=os.path.relpath(a,S+"/tree");t=T+"/"+p
        if f.endswith(".json"):
            try:json.load(open(a,encoding="utf8"))
            except Exception as e:print("BAD JSON",p[-70:],e);bad+=1
        if not f.endswith(".ts") and not f.endswith(".rs"):continue
        if f.endswith(".ts"):
            r=subprocess.run(["bun","build","--no-bundle",a],capture_output=True,text=True)
            if r.returncode:print("SYNTAX",p[-70:],r.stderr[:200]);bad+=1
        if os.path.exists(t):
            ta=set(pat.findall(open(t,encoding="utf8").read()));sa=set(pat.findall(open(a,encoding="utf8").read()))
            if ta-sa:print("MISSING EXPORTS",p[-70:],sorted(ta-sa));bad+=1
print("chk done bad=",bad)
