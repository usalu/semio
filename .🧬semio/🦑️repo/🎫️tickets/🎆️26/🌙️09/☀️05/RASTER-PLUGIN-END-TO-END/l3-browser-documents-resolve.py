import re, subprocess, tempfile, pathlib
H=re.compile(r"^<<<<<<< l3\n(.*?)^\|\|\|\|\|\|\| base\n(.*?)^=======\n(.*?)^>>>>>>> live\n",re.S|re.M)
TOK=re.compile(r"\w+|\s|[^\w\s]")
def tokens(x): return "".join(t.replace("\\","\\\\").replace("\n","\\n")+"\n" for t in TOK.findall(x))
def untok(x): return "".join(re.sub(r"\\(\\|n)",lambda m:"\n" if m.group(1)=="n" else "\\",line) for line in x.split("\n"))
left=[]
tok_comma=",\n \n"
untokq=""
for f in pathlib.Path("tree/b").rglob("*"):
    if not f.is_file(): continue
    s=f.read_text(errors="surrogateescape")
    if "\n<<<<<<< l3\n" not in s: continue
    n=[0]
    def res(m):
        o,b,t=m.groups(); n[0]+=1
        with tempfile.TemporaryDirectory() as d:
            for k,v in (("o",o),("b",b),("t",t)): pathlib.Path(d,k).write_text(tokens(v),errors="surrogateescape")
            c=subprocess.run(["git","merge-file","-p",f"{d}/o",f"{d}/b",f"{d}/t"],capture_output=True)
        if c.returncode==0: return untok(c.stdout.decode("utf-8","surrogateescape"))
        out=c.stdout.decode("utf-8","surrogateescape")
        name=str(f)
        def pick(h):
            mine,theirs=h.group(1),h.group(3)
            if name.endswith("command-registry/🟦️.tsx") and "static" not in mine+theirs: pass
            if name.endswith(("shell-model/🟦️.tsx","route-and-chrome/🟦️.tsx")): return mine
            if name.endswith("command-registry/🟦️.tsx"):
                if "static-site" in mine: return mine.rstrip("\\n")+untokq+theirs
                return mine+tok_comma+theirs
            return mine+tok_comma+theirs
        inner=re.compile(r"^<<<<<<< [^\n]*\n(.*?)^()=======\n(.*?)^>>>>>>> [^\n]*\n",re.S|re.M)
        return untok(inner.sub(pick,out))
    f.write_text(H.sub(res,s),errors="surrogateescape")
print(len(left),"hunks left")
for f,n,r,out in left:
    print("=====",f[-80:],n,r)
    for m in re.finditer(r"^<<<<<<< .*?^>>>>>>> [^\n]*\n",out,re.S|re.M): print("  ", untok(m.group(0).replace("<<<<<<<","«").replace(">>>>>>>","»"))[:500].replace("\n","⏎")[:600])
