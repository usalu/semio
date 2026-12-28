"""🗂️ Lists what a folder with backups contains, archives included, and changes nothing in it.

    python3 setup-contents.py <folder>          writes path, size, time and SHA-256 of every file and of every file inside
                                                *.tar, *.tar.gz, *.tgz and *.zip to `setup-contents/list-<n>.tsv` beside this script
    python3 setup-contents.py <folder> --take   copies the contents whose SHA-256 stand in `setup-wanted.txt` beside this script
                                                to `setup-contents/files/<sha256>`

Only the folder is read; files whose names look like keys or passwords are listed by name only, without a checksum, and never copied."""
import hashlib,io,os,re,sys,tarfile,time,zipfile
HERE=os.path.dirname(os.path.abspath(__file__));OUT=os.path.join(HERE,"setup-contents");PART=900000;BLOCK=1<<20
SECRET=re.compile(r"(^|/)(\.env[^/]*|[^/]*\.(pem|key|p12|pfx|keychain[^/]*|sqlite[^/]*)|id_(rsa|ed25519|ecdsa)[^/]*|[^/]*(secret|password|credential|token)[^/]*)$",re.I)
if len(sys.argv)<2 or not os.path.isdir(os.path.expanduser(sys.argv[1])): sys.exit(__doc__)
ROOT=os.path.abspath(os.path.expanduser(sys.argv[1]));TAKE="--take" in sys.argv[2:]
WANT=set(open(os.path.join(HERE,"setup-wanted.txt"),encoding="utf-8").read().split()) if TAKE else set()
os.makedirs(os.path.join(OUT,"files") if TAKE else OUT,exist_ok=True)
if not TAKE:
    for name in os.listdir(OUT):
        if re.fullmatch(r"list-\d+\.tsv",name): os.remove(os.path.join(OUT,name))
state={"part":0,"size":PART,"file":None,"rows":0,"errors":0,"taken":0,"said":time.time()}
def text(value): return value.encode("utf-8","surrogateescape").decode("utf-8","replace").replace("\t"," ").replace("\n"," ")
def row(where,path,size,when,digest):
    line="\t".join((digest,str(size),time.strftime("%Y-%m-%dT%H:%M:%S",time.localtime(when)),text(where),text(path)))+"\n";data=line.encode()
    if state["size"]+len(data)>PART:
        if state["file"]: state["file"].close()
        state["part"]+=1;state["size"]=0;state["file"]=open(os.path.join(OUT,"list-%d.tsv"%state["part"]),"wb")
    state["file"].write(data);state["size"]+=len(data);state["rows"]+=1
def handle(stream,where,path,size,when):
    if SECRET.search(path):
        if not TAKE: row(where,path,size,when,"name-only")
        return
    digest=hashlib.sha256();kept=[] if TAKE and size<=BLOCK*64 else None
    while True:
        block=stream.read(BLOCK)
        if not block: break
        digest.update(block)
        if kept is not None: kept.append(block)
        if time.time()-state["said"]>5: state["said"]=time.time();print("  %d files so far, now in %s"%(state["rows"],text(where or path)),flush=True)
    if not TAKE: row(where,path,size,when,digest.hexdigest())
    elif digest.hexdigest() in WANT and kept is not None:
        target=os.path.join(OUT,"files",digest.hexdigest())
        if not os.path.exists(target):
            with open(target,"wb") as file: file.write(b"".join(kept))
            state["taken"]+=1
def problem(where,error):
    state["errors"]+=1;print("  could not read %s: %s"%(text(where),error),flush=True)
    if not TAKE: row("",where,0,0,"unreadable")
for folder,names,files in os.walk(ROOT):
    names[:]=sorted(name for name in names if name!=".git")
    for name in sorted(files):
        full=os.path.join(folder,name);path=os.path.relpath(full,ROOT)
        try:
            if os.path.islink(full) or not os.path.isfile(full): continue
            info=os.stat(full)
            with open(full,"rb") as stream: handle(stream,"",path,info.st_size,info.st_mtime)
        except OSError as error: problem(path,error);continue
        try:
            if re.search(r"\.(tar|tar\.gz|tgz|tar\.bz2|tar\.xz)$",name,re.I):
                with tarfile.open(full,"r|*",encoding="utf-8",errors="surrogateescape") as archive:
                    for entry in archive:
                        if entry.isfile() and not os.path.basename(entry.name).startswith("._"): handle(archive.extractfile(entry),path,entry.name,entry.size,entry.mtime)
            elif re.search(r"\.zip$",name,re.I):
                with zipfile.ZipFile(full) as archive:
                    for entry in archive.infolist():
                        if not entry.is_dir():
                            with archive.open(entry) as stream: handle(stream,path,entry.filename,entry.file_size,time.mktime(entry.date_time+(0,0,-1)))
        except Exception as error: problem(path,error)
if state["file"]: state["file"].close()
print("done: %d contents copied to %s"%(state["taken"],os.path.join(OUT,"files")) if TAKE else "done: %d files listed in %d part(s) in %s, %d not readable. Nothing in %s was changed."%(state["rows"],state["part"],OUT,state["errors"],ROOT))
