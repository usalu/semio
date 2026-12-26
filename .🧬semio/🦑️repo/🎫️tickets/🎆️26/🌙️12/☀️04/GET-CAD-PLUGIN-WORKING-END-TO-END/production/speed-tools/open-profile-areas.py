import json,sys,collections,re
ev=json.load(open(sys.argv[1]))
prof={}
for e in ev:
    if e.get("name") not in ("Profile","ProfileChunk"): continue
    p=prof.setdefault((e["pid"],e["id"]),{"n":{},"s":[],"at":0})
    d=e["args"]["data"]
    if e["name"]=="Profile": p["at"]=d["startTime"]
    cp=d.get("cpuProfile",{})
    for n in cp.get("nodes",[]): p["n"][n["id"]]=(n["callFrame"].get("functionName",""),n.get("parent"))
    for i,s in enumerate(cp.get("samples",[])):
        p["at"]+=d["timeDeltas"][i]; p["s"].append((p["at"],s,d["timeDeltas"][i]/1000))
rest={"(idle)","(program)","(root)"}
g=max(prof.values(),key=lambda p:sum(ms for _,i,ms in p["s"] if p["n"].get(i,("",0))[0] not in rest))
def demangle(n):
    if not n.startswith("_R") and not n.startswith("["): return n
    parts=[]; i=0; L=len(n)
    while i<L:
        if n[i]=="C" and i+1<L and n[i+1]=="s":
            j=n.find("_",i+2); i=j+1 if j>0 else i+2; continue
        if n[i].isdigit():
            j=i
            while j<L and n[j].isdigit(): j+=1
            k=int(n[i:j])
            if j<L and n[j]=="_": j+=1
            w=n[j:j+k]
            if k>2 and re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*",w): parts.append(w); i=j+k; continue
            i=j; continue
        i+=1
    return "::".join(parts) if parts else n
cache={}
def stack(i):
    if i not in cache:
        out=[];j=i
        while j in g["n"]:
            out.append(demangle(g["n"][j][0])); j=g["n"][j][1]
        cache[i]=out
    return cache[i]
total=0; self_=collections.Counter(); inc=collections.Counter(); own=collections.Counter()
B=[("member_open (read, verify, dictionary, hydrate members)",r"member_open"),("store replacement / initializer",r"store_replacement|ArtifactStoreReplayInitializer|initialization_replay|store_initialization|InitializationJob"),("edit digest / canonical json",r"canonical|native_digest|Sha256|sha256"),("archive load lane (parent)",r"document_archive|archive_load|persisted_document_hydration|history_decode|retained_history"),("pack/json decode",r"pack_json|native_decoding|pack_value|record_decode"),("render/ui",r"render|ui_contract|ui_runtime|surface"),("retirement/close",r"retirement|close_step|retire")]
acc=collections.Counter()
for _,i,ms in g["s"]:
    st=stack(i)
    if not st or st[0] in rest: continue
    total+=ms; self_[st[0]]+=ms
    for name,rx in B:
        if any(re.search(rx,f) for f in st[:60]): acc[name]+=ms
    # overhead classes by the leaf
    leaf=st[0]
    for name,rx in [("job step ledger/grant/budget accounting",r"StepLedger|return_budget|OriginalReturnBudget|allocation_effect|grant|return_escrow|StepContext|job_context"),("clock reads",r"^now$|clock|Instant|lowerImport|operationClockUs"),("wasm compile / gc",r"^compile$|garbage"),]:
        if re.search(rx,leaf): own[name]+=ms; break
print("busy",round(total))
print("-- inclusive by area (overlapping)")
for k,v in acc.most_common(): print(f"{v:8.0f} ms {100*v/total:5.1f} %  {k}")
print("-- self by kind")
for k,v in own.most_common(): print(f"{v:8.0f} ms {100*v/total:5.1f} %  {k}")
print("-- self top (demangled)")
for k,v in self_.most_common(20): print(f"{v:8.0f} ms {100*v/total:5.1f} %  {k[:150]}")
def short(f):
    p=f.split("::")
    crates=[x for x in p if x.startswith("semio")]
    rest=[x for x in p if not x.startswith("semio")]
    return (crates[0].replace("semio_framework_","fw_").replace("semio_plugin_","pl_").replace("semio_os_","os_") if crates else "")+":"+"::".join(rest[-3:])
def tree(rx,title,depth=14,skip=r"StepContext|StepLedger|return_budget|allocation_effect|job_context|async_support|poll_fn|callback|work_action|loan"):
    agg=collections.Counter(); tot=0
    for _,i,ms in g["s"]:
        st=stack(i)
        if not st or st[0] in rest: continue
        if not any(re.search(rx,f) for f in st): continue
        tot+=ms
        for f in dict.fromkeys(short(x) for x in st if not re.search(skip,x)): agg[f]+=ms
    print(f"\n== inclusive within {title}: {tot:.0f} ms")
    for k,v in agg.most_common(45):
        if v<0.995*tot: print(f"{v:7.0f} {100*v/tot:5.1f}% {k[:170]}")
tree(r"store_replacement_admission_and_member_drive|drive_store_replacement|initialization_replay","store replacement / initializer")
tree(r"pack_json","pack json decode")
AREAS=[("wasm compile",r"^compile$"),("boot: interaction specs from JSON",r"parsed_specs|create_cad_app"),("member open: history read, verify, dictionary",r"member_open.*(history|MemberHistory|dictionary|selection|receiving)|MemberHistory"),("member open: rest (genesis, snapshot, hydrate)",r"member_open|MemberOpenOperation|drive_member_open|hydration"),("store initializer (replay authority)",r"initialization_replay|ArtifactStoreInitialization|drive_initializer|native_digest|seed_history"),("store replacement: rest",r"store_replacement"),("parent archive load",r"document_archive|archive_load|retained_history|history_decode"),("render and publish",r"surface_render|render_dirty|reconcile|ui_runtime|scene"),("retire / close",r"retirement|close_step|retire"),("maintenance ladder: walk and quote",r"maintenance")]
excl=collections.Counter(); long_=collections.Counter()
starts={}; windows=[]
for e in ev:
    m=re.match(r"turn-(start|end) (\S+) (.*)$",e.get("name",""))
    if not m: continue
    if m[1]=="start": starts[m[2]]=e["ts"]
    elif m[2] in starts and e["ts"]-starts[m[2]]>=500000: windows.append((starts[m[2]],e["ts"],m[3]))
for at,i,ms in g["s"]:
    st=stack(i)
    if not st or st[0] in rest: continue
    j="; ".join(st)
    name=next((n for n,rx in AREAS if any(re.search(rx,f) for f in st)),"other")
    excl[name]+=ms
    if any(a<=at<=b for a,b,_ in windows): long_[name]+=ms
print("\n== exclusive areas (whole opening)")
for k,v in excl.most_common(): print(f"{v:8.0f} ms {100*v/total:5.1f} %  {k}")
print("== exclusive areas inside the turns of 500 ms or more:",len(windows),"turns,",round(sum(b-a for a,b,_ in windows)/1000),"ms")
for k,v in long_.most_common(): print(f"{v:8.0f} ms  {k}")
for a,b,k in sorted(windows):
    c=collections.Counter()
    for at,i,ms in g["s"]:
        if a<=at<=b:
            st=stack(i)
            if st and st[0] not in rest: c[next((n for n,rx in AREAS if any(re.search(rx,f) for f in st)),"other")]+=ms
    print(f"  {(a-windows[0][0])/1e6:6.1f}s {k:16} {(b-a)/1000:6.0f} ms: "+", ".join(f"{n.split(':')[0]}/{n.split(':')[-1].strip()[:22]} {v:.0f}" for n,v in c.most_common(2)))
