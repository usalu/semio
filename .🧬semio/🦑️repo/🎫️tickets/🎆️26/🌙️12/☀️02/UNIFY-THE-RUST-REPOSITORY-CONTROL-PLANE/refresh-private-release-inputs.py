"""📸️ Refresh the private release checkout from an authenticated live cut without recopying unchanged members."""
import argparse,fcntl,hashlib,json,os,shutil,stat,tempfile
from pathlib import Path,PurePosixPath

ticket=Path(__file__).resolve().parent
live=next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
private=Path("/Volumes/semio-exec-proof/q")
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument("previous")
parser.add_argument("subject")
parser.add_argument("--apply",action="store_true")
args=parser.parse_args()

def cut_rows(origin,key):
    assert len(key)==12 and all(c in "0123456789abcdef" for c in key)
    root=origin/".cache/s"/key
    receipt=json.loads((root/".snapshot.json").read_bytes())
    raw=(root/".snapshot.rows").read_bytes()
    digest=hashlib.sha256(raw).hexdigest()
    assert root.resolve()==root and digest==receipt["digest"] and digest[:12]==key and receipt["origin"]==str(origin)
    rows={}
    generated_links=[]
    for line in raw.decode().split("\n")[:-1]:
        fields=line.split("\t");kind,name=fields[:2]
        path=PurePosixPath(name)
        assert not path.is_absolute() and ".." not in path.parts and str(path)==name and name not in rows
        if kind=="l":
            target=Path(fields[2])
            if path.name=="node_modules" or target.is_absolute() and target.name=="node_modules" and origin/".cache/b/d/m/j" in target.parents:
                generated_links.append(name)
                continue
            assert not target.is_absolute(),f"Private owner required for absolute input link: {name}"
        assert kind in ("f","l")
        rows[name]=tuple(fields[0:1]+fields[2:])
    return root,digest,rows,generated_links

def value(path):
    try:s=path.lstat()
    except FileNotFoundError:return None
    if stat.S_ISLNK(s.st_mode):return ("l",os.readlink(path))
    assert stat.S_ISREG(s.st_mode),path
    with path.open("rb") as stream:
        digest=hashlib.sha256()
        for block in iter(lambda:stream.read(1024*1024),b""):digest.update(block)
        return ("f",digest.hexdigest(),"x" if s.st_mode&0o111 else "-")

def member(root,name):
    path=root/name
    assert path.parent.resolve()==path.parent
    return path

old,old_id,previous,old_links=cut_rows(private,args.previous)
new,new_id,upcoming,source_links=cut_rows(live,args.subject)
assert live!=private and private.resolve()==private
work=private/".cache/qualification"
with (work/"refresh.lock").open("a+b") as lock:
    fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
    changes=sorted(n for n in previous.keys()|upcoming.keys() if previous.get(n)!=upcoming.get(n))
    for n in changes:
        dest=member(private,n)
        assert value(dest) in (previous.get(n),upcoming.get(n)),f"Private input drifted: {n}"
        if n in upcoming:
            assert value(member(new,n))==upcoming[n],f"Source input drifted: {n}"
    if args.apply:
        for n in changes:
            dest=member(private,n)
            if value(dest)==upcoming.get(n):continue
            if n not in upcoming:
                dest.unlink();continue
            dest.parent.mkdir(parents=True,exist_ok=True)
            kind,*body=upcoming[n]
            with tempfile.TemporaryDirectory(prefix=".private-",dir=dest.parent) as stage:
                item=Path(stage)/"input"
                if kind=="l":item.symlink_to(body[0])
                else:
                    source=member(new,n)
                    with item.open("xb") as out,source.open("rb") as stream:
                        shutil.copyfileobj(stream,out)
                    item.chmod(0o555 if body[1]=="x" else 0o444)
                assert value(item)==upcoming[n]
                os.replace(item,dest)
        assert all(value(member(private,n))==upcoming.get(n) for n in changes)
print(json.dumps(dict(previous=old_id,source=new_id,sourceMembers=len(upcoming),previousDependencyBindings=len(old_links),sourceDependencyBindings=len(source_links),changes=len(changes),applied=args.apply)))
