"""Asks machines one after another for a few files, read-only, saves every version and prints checksum, time and what each file names. Arguments: name of the folder of versions, machines separated by commas, files."""
import os as _o;_o.environ['SEMIO_REPO_SELF_REINSTALL']='off'
import base64,hashlib,json,os,re,subprocess,sys,time
N,M,P=sys.argv[1],sys.argv[2].split(","),sys.argv[3:];os.chdir("/Users/ueli/Documents/semio");S=os.path.expanduser("~/.local/share/semio/")+N+"/"
for m in M:
    for k in(1,2):
        try:
            t=subprocess.run(["lockf","-k","/private/tmp/claude-501/s/520699792670/scratchpad/mesh.lock","repo","fleet","mesh","call",m,"read","--json","--language=en","--input=-"],input=json.dumps({"paths":P},ensure_ascii=False).encode(),capture_output=True,timeout=300).stdout.decode(errors="replace");R=json.JSONDecoder().raw_decode(t[t.index('{"ok"'):])[0]["result"]["rows"];assert len(R)==len(P),"the machine left files out, ask for fewer";break
        except Exception as e: R=type(e).__name__
    if isinstance(R,str): print(time.strftime("%T"),m,"no answer",R,flush=True);continue
    for p,x in zip(P,R):
        if "sha256" not in x: print(time.strftime("%T"),m,x.get("error"),p[-50:],flush=True);continue
        b=base64.b64decode(x["base64"]);assert hashlib.sha256(b).hexdigest()==x["sha256"];f=S+m+"/"+p;os.makedirs(os.path.dirname(f),exist_ok=True);open(f,"wb").write(b);q=[os.path.normpath(os.path.join(os.path.dirname(p),n)) for n in re.findall(r'(?:#\[path\s*=\s*|include(?:_str|_bytes)?!\(\s*)"([^"]+)"',b.decode("utf-8","replace"))] if p.endswith(".rs") else []
        print(time.strftime("%T"),m,"HAS",x["sha256"][:8],len(b),"bytes",time.strftime("%d. %H:%M",time.localtime(x["mtimeMs"]/1000)),p[-50:],"| names",len(q),"not on live",[z for z in q if not os.path.exists(z)],flush=True)
