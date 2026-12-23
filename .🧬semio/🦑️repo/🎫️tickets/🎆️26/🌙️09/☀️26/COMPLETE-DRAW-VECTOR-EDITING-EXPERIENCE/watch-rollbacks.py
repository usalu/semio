"""🕰️ Remembers every content of the files changed today and ends with a finding when one returns to an earlier content; all contents stay in the keep folder."""
import os,time,hashlib,json,sys
K="/private/tmp/claude-501/s/246139639898/scratchpad/keep"; os.makedirs(K,exist_ok=True); J=K+"/history.json"
roots=("✏️s/🔌️plugins/🖍️draw","🧰️framework/🔨️modules","🧰️framework/📦️packages","🧰️framework/🛍️products/💻️os"); ext=(".rs",".ts",".tsx",".json",".toml",".sql",".proto",".graphql",".mjs")
t0=time.mktime((2026,12,22,14,0,0,0,0,-1)); H=json.load(open(J)) if os.path.exists(J) else {}; stamp={}
while True:
    found=[]
    for r in roots:
        for d,ds,fs in os.walk(r):
            ds[:]=[x for x in ds if x not in("node_modules","target","🗑️generated","🗂️schema-document-index","🤖️generated")]
            for f in fs:
                if not f.endswith(ext) or "🗺️surface/🎨️paint" in d: continue
                p=os.path.join(d,f)
                try: st=os.stat(p)
                except OSError: continue
                if st.st_mtime<t0 and p not in H or st.st_size>4_000_000 or stamp.get(p)==(st.st_mtime_ns,st.st_size): continue
                try: b=open(p,"rb").read()
                except OSError: continue
                stamp[p]=(st.st_mtime_ns,st.st_size); h=hashlib.sha256(b).hexdigest(); v=H.setdefault(p,[])
                if v and v[-1]==h: continue
                if h in v: found.append((p,h,v[-1]))
                v.append(h)
                if not os.path.exists(f"{K}/{h}"): open(f"{K}/{h}","wb").write(b)
    json.dump(H,open(J+".tmp","w")); os.replace(J+".tmp",J)
    if found: [print("ROLLED BACK",p,"now",h[:12],"was",o[:12],flush=True) for p,h,o in found]; break
    time.sleep(20)
