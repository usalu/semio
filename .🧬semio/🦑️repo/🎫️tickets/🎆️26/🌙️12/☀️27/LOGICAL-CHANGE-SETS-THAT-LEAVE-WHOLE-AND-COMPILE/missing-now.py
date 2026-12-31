"""🧩️ Lists every relative reference in live sources that leads to no file, asks all reachable machines for those files by checksum, and writes one row per missing file. Reads only.
Usage: python3 -I missing-now.py <out.tsv> [--no-ask]"""
import collections,concurrent.futures,importlib.util,json,os,re,subprocess,sys,time
os.environ["SEMIO_REPO_SELF_REINSTALL"]="off"
ROOT="/Users/ueli/Documents/semio/";HERE=os.path.dirname(os.path.abspath(__file__))
source=open(HERE+"/half-sets.py",encoding="utf8").read().rsplit("\nmain()",1)[0]
half={"__name__":"half"};exec(compile(source,"half-sets.py","exec"),half)
R=os.path.expanduser("~/.local/share/semio/repo/g/f13dd8e56ed6eba9e05594ab897762c9965f540b17ab90b03841f32c0117909f/repo")
MACHINES=["g1-m%02d"%i for i in(1,2,3,6,7,8,10,11,14,15,16,17,18,20,21,22)]
def calm():
    """🤫️ Waits while the main session's mark file lies there."""
    while os.path.exists(os.path.expanduser("~/.local/share/semio/hub-slots/quiet")):time.sleep(10)
def one_question(machine):
    """🎟️ One question at a time per machine: whoever holds its file asks, the others wait."""
    import fcntl
    h=open(os.path.expanduser("~/.local/share/semio/mesh-one-"+machine.replace("g1-","")+".lock"),"w");fcntl.flock(h,fcntl.LOCK_EX);return h
def ask(machine,paths):
    calm()
    rows={};left=list(paths);last=None
    while left:
        part,left=left[:60],left[60:]
        for turn in range(2):
            try:
                with one_question(machine):out=subprocess.run([R,"fleet","mesh","call",machine,"read","--json","--language=en","--input="+json.dumps({"paths":part},ensure_ascii=False)],capture_output=True,text=True,timeout=120).stdout
                assert "\ufffd" not in out
                reply=json.loads(out[out.index("{"):]);result=reply.get("data",reply).get("result",reply);rows.update({row["path"]:row for row in result["rows"]});rest=result.get("rest") or []
                if len(rest)>=len(part):return machine,rows,f"{len(rest)} files were not handed out"
                left=rest+left;break
            except Exception as error:last=repr(error)[:160]
        else:return machine,rows,last
    return machine,rows,None
def main():
    listed=subprocess.run(["git","-c","core.fsmonitor=false","-c","core.quotepath=off","ls-files","-z"],cwd=ROOT,capture_output=True,env={**os.environ,"GIT_OPTIONAL_LOCKS":"0"}).stdout.decode().split("\0")
    paths=set(filter(None,listed))
    for line in open(HERE+"/🗑️generated/journal-paths.txt",encoding="utf8"):paths.add(line.rstrip("\n"))
    need=collections.defaultdict(list);read=0
    for path in sorted(paths):
        if not re.search(r"(\.(ts|tsx|mts|mjs|js|rs)|/Cargo\.toml)$",path) or half["SKIP"].search(path):continue
        try:text=open(ROOT+path,encoding="utf8").read()
        except(OSError,UnicodeDecodeError):continue
        read+=1
        for name in half["names"](path,text):
            if name.startswith("..") or half["SKIP"].search(name) or "$" in name or os.path.exists(ROOT+name):continue
            need[name].append(path)
    print(read,"sources read,",len(need),"names lead to no file",flush=True)
    names=sorted(need);have=collections.defaultdict(lambda:collections.defaultdict(list));silent=[]
    if "--no-ask" not in sys.argv and names:
        with concurrent.futures.ThreadPoolExecutor(4) as pool:
            for machine,rows,error in pool.map(lambda m:ask(m,names),MACHINES):
                if error:silent.append(f"{machine} {len(rows)} of {len(names)} answered: {error}")
                for name,row in rows.items():
                    if row.get("sha256"):have[name][row["sha256"]].append((machine,int(row["mtimeMs"])))
    print("not complete:",silent)
    with open(sys.argv[1],"w",encoding="utf8") as out:
        for name in names:
            versions="; ".join(f"{sha} "+",".join(f"{m}@{time.strftime('%d-%H:%M',time.localtime(t/1000))}" for m,t in owners) for sha,owners in have[name].items())
            test=all(re.search(r"🧪️tests|\.test\.|\.spec\.",p) for p in need[name])
            out.write("\t".join([str(len(have[name])),"test" if test else "source",name,versions,"|".join(need[name][:4])])+"\n")
    print(collections.Counter((min(len(have[n]),2)) for n in names))
main()
