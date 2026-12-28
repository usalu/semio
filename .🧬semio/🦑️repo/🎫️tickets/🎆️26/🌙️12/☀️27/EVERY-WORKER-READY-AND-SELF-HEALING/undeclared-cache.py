"""Prints from the `collect.jsonl` of workers and the output of `repo cache gc` in `build-agent.log` (gate verb `log`, read-only) what the mesh's clean-up said about folders below `.cache` the cache ledger does not name, and the free space from the store. Arguments: workers."""
import json,os,subprocess,sys,time
os.environ["SEMIO_REPO_SELF_REINSTALL"]="off";os.chdir("/Users/ueli/Documents/semio");h=lambda t:time.strftime("%d. %H:%M",time.localtime(t/1000));O="/Users/Shared/semio-store/v1/origins/"
for m in sys.argv[1:]:
    try: d=json.load(open(O+m+"/host.json"))["disk"];f=f"{d['freeBytes']/2**30:.1f} GiB free"
    except Exception: f="free ?"
    try:
        o=subprocess.run(["repo","fleet","mesh","call",m,"log","--json","--language=en"],capture_output=True,timeout=170).stdout.decode(errors="replace");F=json.JSONDecoder().raw_decode(o[o.index('{"ok"'):])[0]["result"]["files"]
    except Exception as e: print(time.strftime("%T"),m,f,"no answer",type(e).__name__,flush=True);continue
    G=[(x["name"],l) for x in F if "build-agent" in x["name"] for l in x.get("tail") or [] if "ndeclared" in l]
    b=next((x for x in F if "build-agent" in x["name"]),{});B=[l[:16] for l in b.get("tail") or [] if l[:2]=="20"];print("      build-agent log",B[0] if B else "-","to",B[-1] if B else "-","UTC, lines with 'undeclared':",len(G),*["\n        "+l[:260] for _,l in G[:6]],flush=True)
    c=next((x for x in F if "collect.jsonl" in x["name"]),None);R=[]
    for l in (c or {}).get("tail") or []:
        try: R.append(json.loads(l))
        except Exception: pass
    U={}
    for r in R:
        if r.get("name")=="undeclared-cache" or "undeclared" in str(r.get("key")): U[(r.get("path"),r.get("state"))]=r
    print(time.strftime("%T"),m,f,"| log",len(R),"lines",h(R[0]["atMs"]) if R else "-","to",h(R[-1]["atMs"]) if R else "-","| undeclared",len(U),flush=True)
    for (p,s),r in U.items(): print("     ",h(r["atMs"]),s,p,f"{(r.get('bytes') or 0)/2**20:.0f} MiB",(r.get("en") or str(r.get("params")))[:330],flush=True)
