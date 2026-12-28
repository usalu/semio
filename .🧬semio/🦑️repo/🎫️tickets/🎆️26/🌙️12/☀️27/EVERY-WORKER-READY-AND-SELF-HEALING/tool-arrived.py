"""Says for workers whether a tool file has live's text there (gate verb `read`, read-only) and whether the worker serves with the implementation built from its present tree (record in the store). Arguments: file, workers."""
import hashlib,json,os,subprocess,sys,time
os.chdir("/Users/ueli/Documents/semio");os.environ["SEMIO_REPO_SELF_REINSTALL"]="off";F=sys.argv[1];L=hashlib.sha256(open(F,"rb").read()).hexdigest();h=lambda t:time.strftime("%H:%M:%S",time.localtime(t/1000));O="/Users/Shared/semio-store/v1/origins/"
for m in sys.argv[2:]:
    a="no answer"
    for _ in(1,2):
        try:
            t=subprocess.run(["lockf","-k","/private/tmp/claude-501/s/520699792670/scratchpad/mesh.lock","repo","fleet","mesh","call",m,"read","--json","--language=en","--input=-"],input=json.dumps({"paths":[F]},ensure_ascii=False).encode(),capture_output=True,timeout=300).stdout.decode(errors="replace");x=json.JSONDecoder().raw_decode(t[t.index('{"ok"'):])[0]["result"]["rows"][0];a=("ARRIVED" if x.get("sha256")==L else "old text "+str(x.get("sha256"))[:8] if "sha256" in x else str(x.get("error")))+(" written "+h(x["mtimeMs"]) if x.get("mtimeMs") else "");break
        except Exception as e: a="no answer "+type(e).__name__
    try: v=json.load(open(O+m+"/serving.json"));w=v["verdict"];s=f"{'serves' if w['serves'] else 'NOT serving'} {w['reason']} at {h(v['updatedMs'])} {w['en'][:170] if w['reason']!='sealed' else ''}"
    except Exception: s="no serving record"
    try: q=json.load(open(O+m+"/attest.json"))["queue"]["incoming"]
    except Exception: q="?"
    print(time.strftime("%T"),m,"|",a,"|",s,"| waiting",q,flush=True)
