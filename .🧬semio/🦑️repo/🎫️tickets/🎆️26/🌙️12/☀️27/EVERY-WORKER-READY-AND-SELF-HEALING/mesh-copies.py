"""Reads once per worker, one after another, the worktree copies of the mesh program and the files its installer copies, and compares them with live. Read-only; a machine that refuses or does not answer is written down as unknown and not asked again. Shows what the healer copies, not what is installed."""
import base64,difflib,glob,hashlib,json,os,re,subprocess,time
T=os.path.dirname(os.path.abspath(__file__));os.chdir("/Users/ueli/Documents/semio");os.environ["SEMIO_REPO_SELF_REINSTALL"]="off";M="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/";sha=lambda b:hashlib.sha256(b).hexdigest()
P=[M+x for x in("🟨️.mjs","🧬️schema/🔣️.json","💽️statfs/🟨️.mjs","🔭️census/🟨️.mjs","🚨️emergency/🟨️.mjs","🚨️emergency/🧽️reclaim/🟨️.mjs","🛡️detach/🟨️.mjs","🧩️gate-closure/🟨️.mjs","🧭️reach/🟨️.mjs","🧹️build-outputs/🟨️.mjs","🧺️lost/🟨️.mjs","🩺️service/🟨️.mjs","🫀️holder/🟨️.mjs")]
P=[p for p in P if os.path.exists(p)]+["🧰️framework/🔨️modules/🏃️process/🆓️free-space/📖️statfs-reader/🟨️.mjs"]
live={p:open(p,"rb").read() for p in P};sent={}
for s in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in s: continue
    for l in open(s,encoding="utf-8",errors="replace"):
        if "🕸️mesh/" in l or "statfs-reader" in l:
            j=json.loads(l)
            if j.get("path") in live and j.get("sha256"): sent.setdefault(j["sha256"],(time.strftime("%d. %H:%M",time.localtime(int(j["hlc"].split("-")[0])/1000)),s.split("/")[6]))
o=["# 🕸️ The workers' own copies of the mesh program","",f"Read once per machine on 27 December 2026 from {time.strftime('%H:%M')} CET, one after another, `read` below the worktree. {len(P)} files: the program, its schema and what the installer copies. **This shows what the healer copies, not what is installed.** A machine with a higher number installed, like the hub (40), does not show here.","","| Worker | Same as live | Version in the text | Different or missing |","|---|---|---|---|"];D=[]
for i in(1,2,3,5,6,7,8,10,11,12,14,15,16,17,18,20,21,22):
    m=f"g1-m{i:02}"
    try:
        t=subprocess.run(["repo","fleet","mesh","call",m,"read","--json","--language=en","--input=-"],input=json.dumps({"paths":P},ensure_ascii=False).encode(),capture_output=True,timeout=120).stdout.decode(errors="replace");r=json.JSONDecoder().raw_decode(t[t.index('{"ok"'):])[0]["result"]["rows"];assert len(r)==len(P)
    except Exception as e: o.append(f"| {m} | unknown | unknown | no answer or refused ({type(e).__name__}) |");print(o[-1],flush=True);continue
    bad=[];v="?"
    for p,x in zip(P,r):
        n=p.split("🕸️mesh/")[-1] if "🕸️mesh/" in p else "📖️statfs-reader"
        if "sha256" not in x: bad.append(f"{n}: {x.get('error')}");continue
        b=base64.b64decode(x["base64"])
        if p==P[0]: v=(re.findall(rb"meshGateVersionV1=(\d+)",b) or [b"none"])[0].decode()
        if b!=live[p]:
            w=sent.get(x["sha256"]);bad.append(f"{n} ({x['sha256'][:8]}, {'sent '+w[0]+' by '+w[1] if w else 'NEVER SENT: its own text'})");d=[l for l in difflib.unified_diff(live[p].decode("utf-8","replace").split("\n"),b.decode("utf-8","replace").split("\n"),"live",m,lineterm="",n=0)]
            f=os.path.expanduser("~/.local/share/semio/mesh-copies-2026-12-27/")+m+"/"+p;os.makedirs(os.path.dirname(f),exist_ok=True);open(f,"wb").write(b);D+=["",f"## {m}: `{n}`","","```diff",*[l[:300] for l in d[:40]],*([f"… {len(d)-40} more lines"] if len(d)>40 else []),"```"]
    o.append(f"| {m} | {'yes' if not bad else f'{len(P)-len(bad)} of {len(P)}'} | {v} | {'; '.join(bad)} |");print(o[-1][:500],flush=True)
open(T+"/mesh-copies-2026-12-27.md","w",encoding="utf-8").write("\n".join(o+["","Differences start with `-` for live and `+` for the worker; lines are cut at 300 characters. Whole texts: `~/.local/share/semio/mesh-copies-2026-12-27/`."]+D)+"\n");print("done",len(P),"files")
