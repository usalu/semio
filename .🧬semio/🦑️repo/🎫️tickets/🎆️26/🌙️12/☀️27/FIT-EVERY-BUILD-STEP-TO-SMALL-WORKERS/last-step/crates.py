import sys,re,os,json
best={}
for p in open(sys.argv[2]):
    p=p.strip()
    try:
        with open(p,"rb") as f:
            if f.read(8)!=b"!<arch>\n":continue
            size=os.fstat(f.fileno()).st_size;mt=os.fstat(f.fileno()).st_mtime;o=8;name=None;wasm=None;sym=0
            while o<size:
                f.seek(o);hd=f.read(60);n=hd[:16].decode().strip();sz=int(hd[48:58])
                if n=="/":sym=sz
                elif n=="//":
                    m=re.search(rb"([a-z0-9_]+)-[0-9a-f]{16}\.[a-z0-9_]+\.[0-9a-f]+-cgu",f.read(min(sz,1<<16)));name=m and m[1].decode()
                    if not name:break
                elif wasm is None:
                    mg=f.read(4)
                    if mg==b"\0asm":wasm=True
                    elif mg in(b"\xcf\xfa\xed\xfe",):wasm=False
                    if wasm is not None:break
                o+=60+sz+(sz&1)
    except (OSError,ValueError):continue
    if wasm and name:best.setdefault(name,[]).append((mt,size,sym,p))
json.dump(best,open(sys.argv[3],"w"));print(len(best),"wasm crates above 700 KB")
