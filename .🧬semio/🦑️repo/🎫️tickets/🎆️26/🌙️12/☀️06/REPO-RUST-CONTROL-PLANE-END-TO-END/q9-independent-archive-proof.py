"""🧾️ Independently verify the q9 archive custody while its producer still runs."""

from hashlib import sha256
import json
import os
from pathlib import Path
import stat

ticket = Path(__file__).resolve().parent
capture = ticket / "🗑️generated/ia-1wZ0mO"
root = capture / "files"
expected = "d1388457341a1ab25b875cdf72e9824196a53753d080e4ae9161a350c5d99b26"
cut = "2ffbc2852ae30632c51bca5846627039ae000fe7d822233a58eb073f5b39068f"
producer = "20261216T221909916Z-63413-4hgrlk"
witness = "20261216T231509869Z-17683-yc2ygn"
runs = Path(".cache/f/runs")
assert capture.resolve(strict=True) == capture and root.resolve(strict=True) == root
terminal = json.loads((runs / witness / "run.json").read_text())
assert terminal["id"] == witness and terminal["state"] == "finished" and terminal["exitCode"] == 0
raw = (capture / "evidence.json").read_bytes()
assert sha256(raw).hexdigest() == expected
proof = json.loads(raw)
assert proof["producer"] == producer and proof["sourceDigest"] == cut
assert proof["version"] == 1 and Path(proof["source"]).name == cut[:12]
state = json.loads((runs / producer / "run.json").read_text())
assert state["id"] == producer and terminal["startedAtMs"] >= state["startedAtMs"]
if state["state"] == "running":
    os.kill(state["pid"],0)
else:
    assert state["state"] == "failed" and terminal["finishedAtMs"] <= state["finishedAtMs"]

marker = ".semio-artifact.json"
published = json.loads((root / marker).read_bytes())
files = proof["files"]
assert len(files) == 404 and set(files) | {marker} == {item.name for item in root.iterdir()}
assert published["version"] == 1 and published["owner"] == "qualification:exact-installer-archives"
assert sorted(published["files"]) == sorted(files)
assert proof["installation"] in files and proof["installation"].removesuffix(".rmeta")+".rlib" in files
assert len(proof["direct"]) == len(set(proof["direct"])) == 3

total = 0
for name, digest in files.items():
    path = root / name
    assert path.parent == root and path.name == name and path.resolve(strict=True) == path
    observed = path.lstat()
    assert stat.S_ISREG(observed.st_mode) and observed.st_nlink == 1 and observed.st_size <= 64 * 1024 * 1024
    identity = lambda st: (st.st_dev,st.st_ino,st.st_size,st.st_mtime_ns,st.st_ctime_ns,st.st_nlink)
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW)
    with os.fdopen(fd,"rb") as stream:
        assert identity(os.fstat(stream.fileno())) == identity(observed)
        checksum = sha256()
        for block in iter(lambda: stream.read(1024 * 1024),b""):
            checksum.update(block)
        assert checksum.hexdigest() == digest, name
        assert identity(os.fstat(stream.fileno())) == identity(observed)
    assert identity(path.lstat()) == identity(observed)
    total += observed.st_size
assert total == 90658963
print(json.dumps({"producer":producer,"witness":witness,"source":cut,"evidence":expected,
    "physicalFiles":len(files),"bytes":total,"directDependencies":len(proof["direct"]),
    "systemUnits":len(proof["system"])}))
