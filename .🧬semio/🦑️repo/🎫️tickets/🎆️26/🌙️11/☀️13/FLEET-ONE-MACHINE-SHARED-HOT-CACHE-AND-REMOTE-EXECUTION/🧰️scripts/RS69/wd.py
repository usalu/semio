import sys,json,subprocess,re
S,P=sys.argv[1],sys.argv[2]
R="/Users/ueli/Documents/semio/"
d=json.load(open(S+"/stage.json"));h=d["bases"][P]
b=S+"/base/"+h;t=S+"/tree/"+P;l=R+P
def wd(a,c,name):
    r=subprocess.run(["git","diff","--no-index","--word-diff=porcelain","--word-diff-regex=[A-Za-z0-9_$]+|[^A-Za-z0-9_$[:space:]]","-U0",a,c],capture_output=True,text=True).stdout
    print("=====",name)
    lines=r.splitlines();out=[]
    for ln in lines:
        if ln.startswith("@@"):out.append("\n"+ln)
        elif ln.startswith("+") and not ln.startswith("+++"):out.append("[+"+ln[1:]+"+]")
        elif ln.startswith("-") and not ln.startswith("---"):out.append("[-"+ln[1:]+"-]")
        elif ln.startswith(" ") or ln=="~":out.append(ln[1:] if ln!="~" else "\n")
    s="".join(out)
    s=re.sub(r"(?s)\n\n+","\n",s)
    print(s[:int(sys.argv[3]) if len(sys.argv)>3 else 5000])
wd(b,t,"stage intent (base->stage)")
wd(b,l,"live change (base->live)")
