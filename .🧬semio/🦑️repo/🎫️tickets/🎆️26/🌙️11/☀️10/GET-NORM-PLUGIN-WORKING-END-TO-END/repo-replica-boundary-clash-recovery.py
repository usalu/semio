from pathlib import Path
import hashlib
import io
import json
import os
import sys
import tarfile
import tempfile

root = Path.cwd()
replica = Path(sys.argv[1])
boundary = replica.parent / "🚧️boundary/🧬️schema/🔣️.json"
clash = replica / "⚖️clash/🟦️.ts"
tests = replica / "⚖️clash/🧪️tests/🟦️.ts"
store = Path("/Volumes/semio-store/v1")
expected = "2b6df84f0c0339c888359e4b685563637b6df4a30726de3d19e461af035462a4"
sha = lambda b: hashlib.sha256(b).hexdigest()
prior = {p: p.read_bytes() for p in (boundary, clash, tests)}
assert sha(prior[boundary]) == "80e60bd27535cfbf1af891fbbbadf7442e220d91783b2cda50fbb6798ef611d7"
assert sha(prior[clash]) == "e306ed92cd018d91d25d12eb0127e17ce328a5d6e1b600a9fb5307f911ed66a2"
peer = (store / "blobs" / expected[:2] / expected).read_bytes()
assert sha(peer) == expected
old, new = (json.loads(x)["definitions"] for x in (prior[boundary], peer))
assert set(new) - set(old) == {"GitPolicy"} and set(old) <= set(new)
assert old["LocalOnlyPolicy"]["const"] == new["LocalOnlyPolicy"]["const"]
assert all(old[k] == new[k] for k in old if k != "LocalOnlyPolicy")

def changed(source, first, second):
    assert source.count(first) == 1
    return source.replace(first, second)

c = prior[clash].decode()
before = "const order=[...entries].sort((left,right)=>left.hlc<right.hlc?1:left.hlc>right.hlc?-1:left.path<right.path?-1:1)"
c = changed(c, before, "const order=[...entries].sort((left,right)=>outranksV1(left,right)?-1:outranksV1(right,left)?1:0)")
place = "/** 🏆️ The structural conflict rule"
c = changed(c, place, """ /** 🥇️ Orders live entries by newest HLC and lexically earlier path on a tie. */
export function outranksV1(left:ClashEntryV1,right:ClashEntryV1):boolean{
 return left.hlc>right.hlc||left.hlc===right.hlc&&left.path<right.path;
}

""".lstrip()+place)
test = prior[tests].decode()
test = changed(test, "{clashKeyV1,clashV1,retiredV1,staleRepublishV1}", "{clashKeyV1,clashV1,outranksV1,retiredV1,staleRepublishV1}")
before = " for(const vector of fixture.vectors)expect<unknown>(Object.fromEntries(retiredV1(vector.entries)),vector.name).toEqual(vector.retired);"
test = changed(test, before, """ for(const vector of fixture.vectors){
  expect<unknown>(Object.fromEntries(retiredV1(vector.entries)),vector.name).toEqual(vector.retired);
  const entries=new Map(vector.entries.map(entry=>[entry.path,entry]));
  for(const [path,winner] of Object.entries(vector.retired)){
   expect(outranksV1(entries.get(winner)!,entries.get(path)!),vector.name).toBe(true);
   expect(outranksV1(entries.get(path)!,entries.get(path)!),vector.name).toBe(false);
  }
 }""")
candidate = {boundary:peer, clash:c.encode(), tests:test.encode()}
archive = Path.home() / ".local/share/semio/source-recovery/repo-replica-boundary-clash-2026-12-13-0020.tgz"
with archive.open("xb") as f:
    os.fchmod(f.fileno(),0o600)
    with tarfile.open(fileobj=f,mode="w:gz") as t:
        for kind, rows in (("live", prior), ("candidate", candidate)):
            for p,b in rows.items():
                member=tarfile.TarInfo(kind+"/"+str(p)); member.size=len(b); member.mode=0o600
                t.addfile(member,io.BytesIO(b))
with tarfile.open(archive,mode="r:gz") as t:
    for kind,rows in (("live",prior),("candidate",candidate)):
        for p,b in rows.items(): assert t.extractfile(kind+"/"+str(p)).read()==b
scratch=Path(__file__).parent/"🗑️generated"
scratch.mkdir(exist_ok=True)
assert all(p.read_bytes()==b for p,b in prior.items())
for p,b in candidate.items():
    assert p.resolve()==root/p and len(str(root/p).encode("utf-16-le"))//2<=256
    with tempfile.NamedTemporaryFile(dir=scratch,delete=False) as t:
        tmp=Path(t.name)
        t.write(b)
    try:
        tmp.chmod(p.stat().st_mode & 0o777)
        assert p.read_bytes()==prior[p]
        os.replace(tmp,p)
    finally:tmp.unlink(missing_ok=True)
assert all(p.read_bytes()==b for p,b in candidate.items())
print(sha(archive.read_bytes()))
