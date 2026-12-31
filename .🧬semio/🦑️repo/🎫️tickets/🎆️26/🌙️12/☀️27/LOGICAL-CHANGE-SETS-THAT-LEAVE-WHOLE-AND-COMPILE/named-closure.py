"""🕸️ Collects for each machine the code files that live's Rust names and does not have (from live-is-whole's table), and what these new files name in turn, as long as the machine has it. Reads the machines by the mesh, a few files each. Writes <machine>-named.json; prints when each was last written and what is nowhere. Usage: python3 -I named-closure.py <table.md> <out folder>"""
import base64,json,os,posixpath,re,sys,time
import importlib.util as u
T=os.path.dirname(os.path.abspath(__file__))+"/";L=T.split(".🧬semio/")[0];s=u.spec_from_file_location("m",T+"mesh_read.py");M=u.module_from_spec(s);s.loader.exec_module(M)
t=open(sys.argv[1],encoding="utf8").read().split("\n");S={}
for i,l in enumerate(t):
    if l.startswith("MISSING "):
        p=l[8:].strip();by=t[i+1].split()[-1] if i+1<len(t) else ""
        if p.endswith(".rs") and "🧪️" not in p and not p.startswith("🧰️framework/🔨️modules/🎒️pack/"):S.setdefault("g1-m18" if by=="g1-server" else by,set()).add(p)
for m,seed in S.items():
    have,todo,gone={},{p for p in seed if not os.path.exists(L+p)},[]
    while todo:
        r=M.read(m,sorted(todo),90,20)
        if r is None:print(m,"no clean answer");break
        nxt=set()
        for p in todo:
            x=r[p]
            if not x.get("base64"):gone.append((p,x.get("error")));continue
            b=base64.b64decode(x["base64"]);have[p]=x;d=posixpath.dirname(p)
            if p.endswith(".rs"):
                c=b.decode("utf8","replace");N=re.findall(r'#\[path\s*=\s*"([^"]+)"\]',c)+re.findall(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"',c)
                for q in N:
                    q=posixpath.normpath(d+"/"+q)
                    if q not in have and q not in todo and not os.path.exists(L+q):nxt.add(q)
        todo=nxt
    json.dump(sorted(have),open(os.path.join(sys.argv[2],m+"-named.json"),"w",encoding="utf8"),ensure_ascii=False)
    print(time.strftime("%T"),m,"named by live",len(seed),"| with what they name",len(have));[print("   ",x["sha256"][:8],time.strftime("%T",time.localtime(x["mtimeMs"]/1000)),p[-105:]) for p,x in sorted(have.items(),key=lambda i:i[1]["mtimeMs"])];[print("    NOT THERE",e,p[-105:]) for p,e in gone]
