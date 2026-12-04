import json, pathlib, struct, sys, time

store=pathlib.Path(sys.argv[1]) / 'v1' / 'origins'
files=sorted(store.glob('*/metrics/t?.ring'))
old={}
for run in range(3):
    start=time.monotonic()
    groups={}
    for path in files:
        group=groups.setdefault(path.name,dict(files=0,bytes=0,same=0,rows=0,headerMs=0))
        observed=time.monotonic()
        try:
            with open(path,'rb') as ring:
                head=ring.read(64)
                facts=path.stat()
        except OSError:
            continue
        group['headerMs']+=round((time.monotonic()-observed)*1000)
        signature=(facts.st_ino,facts.st_size,facts.st_mtime_ns,facts.st_ctime_ns)
        group['files']+=1
        group['bytes']+=facts.st_size
        if len(head)==64 and head[:4]==b'SMRG':
            count,row=struct.unpack_from('<I',head,12)[0],struct.unpack_from('<I',head,24)[0]
            group['rows']+=count
        if old.get(path)==signature:group['same']+=1
        old[path]=signature
    print(json.dumps({"run":run,"wallMs":round((time.monotonic()-start)*1000),"tiers":groups}),flush=True)
