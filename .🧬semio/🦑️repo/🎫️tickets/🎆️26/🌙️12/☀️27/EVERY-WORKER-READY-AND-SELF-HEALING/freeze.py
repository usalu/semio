"""Prints the state of a stage for handing over: every file with the first 16 digits of its checksum, whether its base still is live's text, files missing or not listed, and one checksum over all; writes the list to `frozen-<stage>.txt` here. Usage: freeze.py <stage>. With a second argument `check` it compares with the written list."""
import hashlib,json,os,sys
s=sys.argv[1];S=os.path.expanduser("~/.local/share/semio/"+s+"/");T=os.path.dirname(os.path.abspath(__file__));h=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
j=json.load(open(S+"stage.json"));b=j["bases"];rows=[f"{(h(S+'tree/'+p) or 'missing')[:16]}  {p}" for p in sorted(b)]
tree={os.path.relpath(os.path.join(r,f),S+"tree") for r,_,F in os.walk(S+"tree") for f in F}
print(s,len(b),"files, moved bases",[p[-70:] for p,x in b.items() if h(p)!=x],"not listed",sorted(tree-set(b)),"deletes",j.get("deletes"))
text="\n".join(rows)+"\n";print("over all",hashlib.sha256(text.encode()).hexdigest()[:16]);f=f"{T}/frozen-{s}.txt"
if len(sys.argv)>2: print("unchanged" if open(f,encoding="utf-8").read()==text else "CHANGED since the freeze")
else: open(f,"w",encoding="utf-8").write(text)
