"""One round over all machines, by the read-only gate verb `read`: which have the stop in the four tests that write outside their folder. ONE = `fleet-status` alone (live's version with its helper, the version of 12:42 or a merge that carries the stop block of that version before the first test); FOUR = the helper and all four tests as on live. A machine counts only by files read on it."""
import base64,glob,hashlib,json,os,subprocess,time
root="/Users/ueli/Documents/semio/";S=os.path.expanduser("~/.local/share/semio/");W="🧰️framework/🔨️modules/🏃️process/🧪️testing/🏖️sandbox/🛑️stray/🟦️.ts"
tests=[p for p,b in json.load(open(S+"state-tests-stop-stage/stage.json"))["bases"].items() if b is not None and "🏖️sandbox" not in p];status=next(p for p in tests if "🚢️fleet-status" in p);paths=[W,*tests]
first=glob.glob("/Users/Shared/semio-store/v1/blobs/16/16fb2597f9e46986*")[0]
def stop(text):
    start=text.find("/** 🛑️");head=text.find("\ntest(");end=text.find("\n",text.find("if(strayState!==undefined)throw",start));return text[start:end] if 0<=start<end<head else None
block=stop(open(first,encoding="utf-8").read());assert block
text=open(root+status,encoding="utf-8").read();calls=[l for l in text[:text.find("\ntest(")].split("\n") if "requireOwnTestStateV1(" in l and not l.startswith("import")];assert calls
digest=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest();live={p:digest(root+p) for p in paths};old=digest(first);one,none,four,part,silent=[],[],[],[],[]
for number in range(1,23):
    origin=f"g1-m{number:02}"
    try:
        run=subprocess.run(["repo","fleet","mesh","call",origin,"read","--input=-","--json","--language=en"],input=json.dumps({"paths":paths},ensure_ascii=False).encode(),capture_output=True,cwd=root,timeout=60,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"}).stdout.decode(errors="replace")
        rows=dict(zip(paths,json.loads(run[run.index("{"):])["result"]["rows"]))
        if all("sha256" not in r and r.get("error")!="missing" for r in rows.values()): silent.append(origin+"(refuses)");continue
    except Exception: silent.append(origin);continue
    same={p for p in paths if rows[p].get("sha256")==live[p]};r=rows[status]
    text=base64.b64decode(r["base64"]).decode(errors="replace") if r.get("base64") else "";head=text[:max(0,text.find("\ntest("))];guarded=W in same and any(line in head for line in calls)
    has=status in same and W in same or guarded or r.get("sha256")==old or bool(r.get("base64")) and stop(base64.b64decode(r["base64"]).decode(errors="replace"))==block
    broken=status in same and W not in same
    (one if has else none).append(origin+("(helper missing: test cannot load)" if broken else ""))
    whole=len(same|({status} if guarded else set()))==len(paths);(four if whole else part).append(origin if whole else f"{origin}({len(same)}/5)")
print(time.strftime("%H:%M:%S"));print("ONE",len(one),*one);print("WITHOUT",len(none),*none);print("FOUR",len(four),*four);print("NOT ALL FOUR",len(part),*part);print("NO ANSWER",len(silent),*silent)
