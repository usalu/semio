"""📎️ Makes a shadow of stages with the base texts beside them, as taken-back.py wants them; the base of a file is live's text or that of a stage named earlier. Usage: python3 -I with-bases.py <empty target folder> <stage>…"""
import hashlib,json,os,shutil,sys
T,*names=sys.argv[1:];L=os.path.expanduser("~/.local/share/semio/");h=lambda b:hashlib.sha256(b).hexdigest();known={}
for n in names:
    s=L+n+"/";d=T+"/"+n+"/";os.makedirs(d+"base");shutil.copytree(s+"tree",d+"tree");shutil.copy(s+"stage.json",d+"stage.json")
    for p,x in json.load(open(s+"stage.json"))["bases"].items():
        if x is None:continue
        for b in[known.get(p),open(p,"rb").read() if os.path.exists(p) else None]:
            if b is not None and h(b)==x:open(d+"base/"+x,"wb").write(b);break
        else:print("no base text for",n,p[-70:])
    for r,_,f in os.walk(s+"tree"):
        for q in f:
            p=os.path.relpath(os.path.join(r,q),s+"tree");known[p]=open(os.path.join(r,q),"rb").read()
