"""♻️ Brings complete action results of the set-aside cache indexes back as clones; the running cache server takes them in on its next pass. Never overwrites, moves or deletes an entry it did not add. Usage: python3 -I restore-index.py plan|apply|undo [--base=<folder>] [--from=<folder>] [--store=<folder>] [--list=<file>]"""
import collections,ctypes,glob,json,os,sys,time
options=dict(word[2:].split("=",1) for word in sys.argv[2:]);mode=sys.argv[1] if len(sys.argv)>1 else ""
BASE=options.get("base","/Users/ueli/Documents/semio/.cache/b").rstrip("/")+"/";V1="fleet/cache-server/v1/";STORE=options.get("store",os.path.expanduser("~/.cache/semio/cas/v1/o")).rstrip("/")+"/"
LIVE=BASE+"p/m/"+V1;FROM=options.get("from",os.path.expanduser("~/.local/share/semio/lost-cache-index-2026-12-27")).rstrip("/")+"/";LIST=options.get("list",os.path.join(os.path.dirname(os.path.abspath(__file__)),"restored-entries.json"));PARTS=((".meta/main/ac/",".json"),("main/ac/",""))
system=ctypes.CDLL(None,use_errno=True)
def clone(source,target):
    os.makedirs(os.path.dirname(target),exist_ok=True)
    if system.clonefile(os.fsencode(source),os.fsencode(target),0)!=0:
        code=ctypes.get_errno();raise OSError(code,os.strerror(code),target)
def stored():
    return {first+name.split(".")[0] for first in os.listdir(STORE) if len(first)==2 for name in os.listdir(STORE+first)}
def entries(root):
    top=root+".meta/main/ac"
    for first in os.listdir(top) if os.path.isdir(top) else ():
        for name in os.listdir(top+"/"+first):
            if name.endswith(".json"): yield first+"/"+name[:-5]
def choose():
    have=stored();chosen={}
    for root in sorted(glob.glob(FROM+"p-stranded-*/"+V1)):
        count=collections.Counter()
        for name in entries(root):
            count["entries"]+=1
            try: refs=json.load(open(root+".meta/main/ac/"+name+".json")).get("refs",[])
            except (OSError,ValueError): count["unreadable"]+=1;continue
            if not refs: count["without files"]+=1
            elif not all(ref in have for ref in refs): count["incomplete"]+=1
            elif not os.path.isfile(root+"main/ac/"+name): count["without content"]+=1
            else: count["complete"]+=1;chosen[name]=root
        print(root[len(FROM):].split("/")[0],dict(count),flush=True)
    live=set(entries(LIVE));new={name:root for name,root in chosen.items() if name not in live and not os.path.lexists(LIVE+"main/ac/"+name)}
    print("live",len(live),"| complete",len(chosen),"| not in the live index",len(new));return new
def apply():
    if os.path.exists(LIST): sys.exit("A list of restored entries exists already; undo it or name another. Nothing was changed.")
    new=choose();added=[]
    try:
        for name,root in new.items():
            for part,suffix in PARTS:
                target=LIVE+part+name+suffix
                try: clone(root+part+name+suffix,target)
                except FileExistsError: break
                row=os.stat(target);added.append([part+name+suffix,row.st_ino])
    finally:
        with open(LIST,"w") as file: json.dump(added,file)
    print("added",len(added),"files at",time.strftime("%H:%M:%S"))
def undo():
    gone=0
    for path,inode in json.load(open(LIST)):
        try:
            if os.lstat(LIVE+path).st_ino==inode: os.unlink(LIVE+path);gone+=1
        except FileNotFoundError: pass
    os.replace(LIST,LIST+".undone");print("taken out",gone,"files")
{"plan":choose,"apply":apply,"undo":undo}.get(mode,lambda:sys.exit(__doc__))()
