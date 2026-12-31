"""🔗️ Adds dependency edges to the Cargo.lock files of a stage without starting Cargo: every lock of live that lists <crate> gets the edges to <dependency,…>, in Cargo's order, only when the dependency is listed there exactly once. Refuses anything else. Bases are live's sums at the time of the call. The proof is a compile with --locked.
Usage, from the checkout root: python3 -I lock-edges.py [--only=<lock path>] <stage folder> <crate>=<dependency,…> [<crate>=…]"""
import hashlib,json,os,re,subprocess,sys
ONLY=next((a[7:] for a in sys.argv if a.startswith('--only=')),None);sys.argv=[a for a in sys.argv if not a.startswith('--only=')]
S,asked=sys.argv[1].rstrip("/"),[(a.split("=")[0],a.split("=")[1].split(",")) for a in sys.argv[2:]];J=json.load(open(S+"/stage.json"))
def key(l):return l.strip().strip('",').split(" ")
for p in subprocess.run(["git","ls-files","-z","--","*Cargo.lock"],capture_output=True,text=True,check=True).stdout.split("\0"):
    if not p or not os.path.isfile(p) or ONLY and p!=ONLY:continue
    raw=open(p,"rb").read();t=raw.decode();new=t
    for crate,want in asked:
        for m in list(re.finditer(r'\[\[package\]\]\nname = "'+re.escape(crate)+r'"\n.*?(?=\n\[\[package\]\]|\Z)',new,re.S))[:2]:
            block=m.group(0);d=re.search(r"dependencies = \[\n(.*?)\n\]",block,re.S);assert d,(p,crate,"no dependencies")
            for w in want:assert new.count(f'name = "{w}"\n')==1,(p,w,"not exactly once")
            lines=d.group(1).split("\n");names=[key(l)[0] for l in lines];assert names==sorted(names),(p,"order unknown")
            for w in want:
                if w not in names:i=sum(n<w for n in names);lines.insert(i,f' "{w}",');names.insert(i,w)
            new=new.replace(block,block.replace(d.group(0),"dependencies = [\n"+"\n".join(lines)+"\n]"),1)
    if new!=t:
        q=f"{S}/tree/{p}";os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"w").write(new);J["bases"][p]=hashlib.sha256(raw).hexdigest();print(p,"+",new.count("\n")-t.count("\n"),"lines")
json.dump(J,open(S+"/stage.json","w"),ensure_ascii=False,indent=1)
