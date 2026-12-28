"""🔗️ Merges our crates back into a Cargo.lock that a peer replaced: keeps the peer's file, adds the packages only ours has (when their manifest is in the tree) and takes our entry for the crates we split. Usage: <our older lock> <lock in the tree> [--write]."""
import os,re,subprocess,sys
ours,path=sys.argv[1:3]; OWN=re.compile(r"semio-s-artifact-draw-|semio-hub-draw|semio-plugin-decl-(views|empty-state)$")
def read(p):
    head,*blocks=open(p,encoding="utf8",newline="").read().split("[[package]]\n"); return head,[(re.search(r'name = "([^"]+)"',b).group(1),re.search(r'version = "([^"]+)"',b).group(1),b.rstrip("\n")) for b in blocks]
head,theirs=read(path); _,mine=read(ours); have={(n,v) for n,v,_ in theirs}; my={(n,v):b for n,v,b in mine}
found=subprocess.run(["grep","-rhoE",r'^name = "semio-[^"]+"',"🧰️framework","✏️s","🌎️hub","--include=Cargo.toml"],capture_output=True,text=True).stdout; tree=set(re.findall(r'"([^"]+)"',found))
added=[(n,v,b) for n,v,b in mine if (n,v) not in have and n in tree and OWN.match(n)]
out=[]; changed=[]
for n,v,b in theirs:
    if OWN.match(n) and (n,v) in my and my[(n,v)]!=b: changed.append(n); b=my[(n,v)]
    out.append((n,v,b))
out=sorted(out+added,key=lambda r:(r[0],[int(x) if x.isdigit() else x for x in re.split(r"[.+-]",r[1])]) if False else r[0])
print("added",[n for n,_,_ in added]); print("our entry for",changed)
names={n for n,_,_ in out}; dangling=[(n,d.split()[0]) for n,_,b in out for d in re.findall(r'^ "([^"]+)",',b,re.M) if d.split()[0] not in names]; print("dangling",dangling[:8])
if "--write" in sys.argv and not dangling:
    s=head+"".join("[[package]]\n"+b+"\n\n" for _,_,b in out); s=s.rstrip("\n")+"\n"; open(path+".tmp-draw","w",encoding="utf8",newline="").write(s); os.replace(path+".tmp-draw",path); print("written",len(out))
