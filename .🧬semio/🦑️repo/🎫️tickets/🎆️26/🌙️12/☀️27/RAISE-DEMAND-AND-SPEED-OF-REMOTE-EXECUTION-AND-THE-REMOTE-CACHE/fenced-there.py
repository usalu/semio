"""🚧️ Whether a carried TEST would run inside the fence on a machine: live on the hub holds the fence, the machine has exactly these texts on its disk (its own signed read), and its agent runs what lies on its disk. Exit 0 only when all three hold; anything unread counts as no. Usage, from the checkout root on the hub: python3 -I fenced-there.py <machine>"""
import hashlib,json,os,subprocess,sys,time
W=sys.argv[1];C="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/";R=C+"🚀️offload/🛰️remote-operation/"
P=[C+"👷️worker/🟦️.ts",R+"👷️worker/🟦️.ts",R+"🧳️carried-source/🟦️.ts",R+"🧳️carried-source/🧬️schema/🔣️.json",R+"🧳️carried-source/🚧️fence/🟦️.ts",R+"🧳️carried-source/🚧️fence/🧬️schema/🔣️.json",C+"🚀️offload/🔬️checkout-test/🚧️fence/🟦️.ts",C+"🚀️offload/🔬️checkout-test/🚧️fence/🧬️schema/🔣️.json"]
def no(why):print(f"{time.strftime('%T')} {W}: no carried test, {why}");sys.exit(1)
if not all(map(os.path.exists,P)):no("the fence is not live on the hub")
text=lambda p:open(p,encoding="utf8").read()
if "openCarriedFenceV1" not in text(P[1]) or '"unfenced"' not in text(P[2]) or "auxiliary" not in text(P[0]):no("the fence is not live on the hub")
want={p:hashlib.sha256(open(p,"rb").read()).hexdigest() for p in P}
try:
    r=subprocess.run(["repo","--language=en","fleet","mesh","call",W,"read","--input="+json.dumps({"paths":P},ensure_ascii=False)],capture_output=True,text=True,timeout=90,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"});t=r.stdout+r.stderr
    rows=json.JSONDecoder().raw_decode(t[t.index("{"):])[0];has={x["path"]:x.get("sha256") for x in rows.get("result",rows)["rows"]}
except (subprocess.TimeoutExpired,ValueError,KeyError,TypeError) as e:no(f"its files could not be read ({type(e).__name__})")
old=[p[len(C):] for p in P if has.get(p)!=want[p]]
if old:no(f"{len(old)} of {len(P)} files are not there yet: "+", ".join(old)[:300])
code=json.load(open(f"/Users/Shared/semio-store/v1/origins/{W}/sidecar-code.json"));agent=code["roles"]["agent"]
if time.time()-code["atMs"]/1000>240 or agent["running"]!=agent["disk"] or agent.get("staleSinceMs"):no("its agent does not run the text on its disk yet")
print(f"{time.strftime('%T')} {W}: a carried test runs inside the fence")
