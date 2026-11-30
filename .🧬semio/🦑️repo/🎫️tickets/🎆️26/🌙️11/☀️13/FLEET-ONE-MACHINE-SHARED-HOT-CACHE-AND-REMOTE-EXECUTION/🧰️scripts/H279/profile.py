import os,sys,json,time,collections,glob,subprocess
R=os.path.expanduser("~/.cache/semio/cas/v1")
now=time.time()
pinned=set()
for f in glob.glob(R+"/p/*.json"):
    try:pinned.update(json.load(open(f)).get("digests",[]))
    except Exception:pass
held={os.path.basename(os.path.dirname(d))+os.path.basename(d) for d in glob.glob(R+"/k/*/??/*")}
buckets=collections.defaultdict(lambda:collections.Counter());samples=collections.defaultdict(list)
def magic(p):
    b=open(p,"rb").read(24)
    if b[:4]==b"\x7fELF":return "elf"
    if b[:4] in(b"\xcf\xfa\xed\xfe",b"\xca\xfe\xba\xbe"):return "macho"
    if b[:4]==b"rust":return "rmeta"
    if b[:8]==b"!<arch>\n":return "ar"
    if b[:2]==b"\x1f\x8b":return "gzip"
    if b[:4]==b"\x00asm":return "wasm"
    if b[:4]==b"PK\x03\x04":return "zip"
    if b[:1] in(b"{",b"["):return "json"
    if all(32<=c<127 or c in(9,10,13) for c in b):return "text"
    return "bin"
for sh in os.listdir(R+"/o"):
    for n in os.listdir(f"{R}/o/{sh}"):
        p=f"{R}/o/{sh}/{n}";h=sh+n
        try:st=os.lstat(p)
        except OSError:continue
        age=(now-st.st_mtime)/60
        if age<10 or age>180:continue
        c="pinned" if h in pinned else "held" if h in held else "unref"
        m=magic(p);sz=st.st_size
        sb="<4K" if sz<4096 else "<64K" if sz<65536 else "<1M" if sz<1<<20 else "<16M" if sz<1<<24 else ">=16M"
        k=(c,m,sb);buckets[k]["n"]+=1;buckets[k]["b"]+=sz
        if len(samples[k])<2:samples[k].append(p)
for k,v in sorted(buckets.items(),key=lambda x:-x[1]["b"])[:25]:print(k,v["n"],round(v["b"]/2**20),"MiB",samples[k][0][-30:])
