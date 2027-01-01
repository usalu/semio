import hashlib,os,re,sys,time
J="🧰️framework/🔨️modules/🎒️pack/🔤️json/";P=[J+"🦀️.rs",J+"🧱️core/📦️packages/🦀️rust/Cargo.toml",J+"📥️decode/🫳️borrowed/🎟️paid-window/📦️packages/🦀️rust/Cargo.toml","Cargo.toml","🧰️framework/Cargo.toml","🌎️hub/Cargo.toml"];end=time.time()+8.3*3600;old={};known={}
def look(p):
    t=open(p,encoding="utf8").read() if os.path.isfile(p) else None;d=os.path.dirname(p)
    if t is None:return "-","GONE"
    h=hashlib.sha256(t.encode()).hexdigest()[:8]
    if p.endswith(".rs"):return h,str([q for q in re.findall(r'#\[path\s*=\s*"([^"]+)"\]',t) if not os.path.exists(d+"/"+q)] or "")
    if p=="🧰️framework/Cargo.toml" and "🎟️paid-window" not in t:return h,"the exclude line for paid-window is gone"
    m=re.search(r"^members\s*=\s*\[(.*?)^\]",t,re.S|re.M);x=[q for q in re.findall(r'"([^"*]+)"',m[1]) if not os.path.isfile((d+"/" if d else "")+q+"/Cargo.toml")] if m else []
    x+=[q for q in re.findall(r'path\s*=\s*"([^"]+)"',t) if p.startswith(J) and not os.path.exists(os.path.normpath(d+"/"+q))];return h,str(x[:4] or "")
for p in P:old[p],known[p]=look(p);print(time.strftime("%T"),"start",p[-46:],old[p],"KNOWN: "+known[p] if known[p] else "in order",flush=True)
while time.time()<end:
    for p in P:
        h,b=look(p)
        if h==old[p]:continue
        if b and b!=known[p]:
            time.sleep(45);h,b=look(p)
            if b and b!=known[p]:print(time.strftime("%T"),"WORSE FOR 45 s:",p,h,b,flush=True);sys.exit(2)
        print(time.strftime("%T"),p[-46:],old[p],"->",h,b or "in order",flush=True);old[p]=h;known[p]=b
    time.sleep(15)
