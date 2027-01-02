"""🐘️ Secures one file above 1 MiB of a Mac: reads it in parts through the mesh verb `read` (path, offset, length), starts over if it changes meanwhile, checks the sum of the whole, and lays it beside the copies of `secure-unsent.py` (`own-texts-secured/<mac>/<sum>` and `.path`). Reads only; a refusal ends it. Files that look like a key are not written. Usage: secure-large.py <m01> <path> "<dd.mm.yyyy HH:MM:SS>" """
import base64,hashlib,json,os,re,subprocess,sys,time
SECRET=re.compile(rb"-----BEGIN [A-Z ]*PRIVATE KEY-----|\bsk-ant-[A-Za-z0-9_-]{20,}|\bghp_[A-Za-z0-9]{30,}|\bgithub_pat_|\bAKIA[0-9A-Z]{16}\b")
def part(m,p,o):
    """🍰️ One part of at most 1 MiB, as the Mac answers it."""
    q=subprocess.run(["repo","fleet","mesh","call","g1-"+m,"read","--input=-","--json","--language=en"],input=json.dumps({"paths":[{"path":p,"offset":o,"length":1<<20}]},ensure_ascii=False).encode(),capture_output=True,timeout=120).stdout.decode()
    r=json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]
    if not r.get("ok") or not r["result"].get("rows"):raise SystemExit("refused: "+json.dumps(r)[:300])
    return r["result"]["rows"][0]
def whole(m,p,ask=part):
    """📖️ The whole text; three attempts if it changes."""
    for _ in range(3):
        b=b"";s=None
        while True:
            x=ask(m,p,len(b))
            if x.get("error") and x["error"]!="changed":raise SystemExit("refused: "+x["error"])
            if x.get("error") or s and x["sha256"]!=s:break
            s=x["sha256"];b+=base64.b64decode(x["base64"])
            if x.get("end"):
                if hashlib.sha256(b).hexdigest()==s:return b,s
                break
    raise SystemExit("it keeps changing or the sum is wrong")
if __name__=="__main__":
    m,p,t=sys.argv[1:4];b,s=whole(m,p)
    if SECRET.search(b):raise SystemExit("looks like a key, not written")
    f=os.path.expanduser(f"~/.local/share/semio/own-texts-secured/g1-{m}/{s}");os.makedirs(os.path.dirname(f),exist_ok=True)
    open(f+".new","wb").write(b);os.replace(f+".new",f);open(f+".path","w",encoding="utf8").write(p+"\n"+t+"\n");print(time.strftime("%T"),m,len(b),s,hashlib.sha256(open(f,"rb").read()).hexdigest()==s)
