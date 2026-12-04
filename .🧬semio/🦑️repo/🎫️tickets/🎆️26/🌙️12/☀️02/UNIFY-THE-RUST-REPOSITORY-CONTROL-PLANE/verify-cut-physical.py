"""🔏️ Independently verify the exact snapshot rows, file bytes, executable classification and link text."""
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
from pathlib import Path
import json,os,stat,sys,time

origin,root,expected=Path(sys.argv[1]).resolve(),Path(sys.argv[2]).resolve(),sys.argv[3]
started=time.monotonic()
rows_path=root/'.snapshot.rows'
receipt_path=root/'.snapshot.json'
receipt_bytes=receipt_path.read_bytes()
receipt=json.loads(receipt_bytes)
assert root.parent==origin/'.cache/s' and root.name==expected[:12]
assert receipt['digest']==expected and Path(receipt['origin'])==origin
rows=rows_path.read_bytes()
assert sha256(rows).hexdigest()==expected
wanted={}
for line in rows.decode().splitlines():
    kind,name,*facts=line.split('\t')
    assert kind in ('l','f') and len(facts)==(2 if kind=='f' else 1)
    assert name not in wanted and not name.startswith('/') and set(name.split('/')).isdisjoint({'','.','..'})
    if kind=='f':assert facts[1] in ('x','-')
    wanted[name]=(kind,*facts)
def stamp(info):
    return info.st_dev,info.st_ino,info.st_mode,info.st_size,info.st_mtime_ns,info.st_ctime_ns
def check(item):
    path,name=item
    row=wanted[name]
    before=os.lstat(path)
    if row[0]=='l':
        assert stat.S_ISLNK(before.st_mode) and os.readlink(path)==row[1],name
        assert stamp(os.lstat(path))==stamp(before),name
        return 0
    assert stat.S_ISREG(before.st_mode) and ((os.name!='nt' and (before.st_mode & 0o111)!=0)==(row[2]=='x')),name
    fd=os.open(path,os.O_RDONLY|getattr(os,'O_BINARY',0)|getattr(os,'O_NOFOLLOW',0)|getattr(os,'O_NONBLOCK',0))
    with os.fdopen(fd,'rb') as stream:
        assert stamp(os.fstat(fd))==stamp(before),name
        digest=sha256()
        for block in iter(lambda:stream.read(1<<20),b''):digest.update(block)
        assert stamp(os.fstat(fd))==stamp(before) and digest.hexdigest()==row[1],name
    assert stamp(os.lstat(path))==stamp(before),name
    return before.st_size
seen=set()
def listing():
    directories=[root]
    while directories:
        directory=directories.pop()
        with os.scandir(directory) as entries:
            for entry in entries:
                path=Path(entry.path)
                if path in (rows_path,receipt_path):continue
                if entry.is_dir(follow_symlinks=False):
                    directories.append(path)
                else:
                    name=path.relative_to(root).as_posix()
                    assert name in wanted and name not in seen,name
                    seen.add(name)
                    yield path,name
from itertools import islice
entries=listing()
with ThreadPoolExecutor(max_workers=8) as pool:
    size=0
    while group:=list(islice(entries,512)):
        size+=sum(pool.map(check,group))
assert seen==wanted.keys() and size==receipt['bytes']
assert sum(row[0]=='f' for row in wanted.values())==receipt['files']
assert len(seen)-receipt['files']==receipt['links']
assert rows_path.read_bytes()==rows and receipt_path.read_bytes()==receipt_bytes
print(json.dumps(dict(source=expected,files=receipt['files'],links=receipt['links'],bytes=size,executable=sum(r[0]=='f' and r[2]=='x' for r in wanted.values()),seconds=round(time.monotonic()-started,3))))
