"""🧪 Run neutral held-store metadata vectors against the anchored reader."""
from hashlib import sha256
import json
from pathlib import Path
import runpy
import tempfile

ticket = Path(__file__).parent
rows = json.loads((ticket / "held-blob-presence-cases.json").read_bytes())["cases"]
reader = runpy.run_path(str(ticket / "held-blob-presence.py"))
scan = reader["inspect_batch"]
verify = reader["verify_blob"]
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as directory:
    root = Path(directory)
    requests = []
    for row in rows:
        digest, fixture = row["digest"], row["fixture"]
        shard = root / digest[:2]
        target = shard / digest
        kind = fixture["kind"]
        if kind == "symlink-shard":
            shard.symlink_to(fixture["target"], target_is_directory=True)
        elif kind != "missing-shard":
            shard.mkdir()
            if kind == "file":
                target.write_text(fixture["text"])
            elif kind == "directory":
                target.mkdir()
            elif kind == "symlink":
                target.symlink_to(fixture["target"])
        requests.append((digest, row["expectedBytes"]))
    actual = scan(root, requests)
    assert [row["status"] for row in actual] == [row["status"] for row in rows], actual
print(len(rows), "anchored inventory vectors")

content = json.loads((ticket / "held-blob-presence-cases.json").read_bytes())["contentCases"]
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as directory:
    root = Path(directory)
    for row in content:
        digest, raw = row["digest"], row["text"]
        if raw is not None:
            (root/digest[:2]).mkdir(exist_ok=True)
            (root/digest[:2]/digest).write_bytes(raw.encode())
        matches = scan(root,[(digest,row["expectedBytes"])],verify)
        assert matches[0]["status"] == row["status"], matches
print(len(content), "streaming content vectors")

with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as directory:
    from unittest.mock import patch
    import os

    root=Path(directory)
    content_bytes=b"stable"
    digest=sha256(content_bytes).hexdigest()
    shard=root/digest[:2]
    shard.mkdir()
    target=shard/digest
    target.write_bytes(content_bytes)
    actual_read=os.read
    def race(fd,size):
        original=actual_read(fd,size)
        target.write_bytes(content_bytes+b"more")
        return original
    with patch.object(os,"read",race):
        result=scan(root,[(digest,len(content_bytes))],verify)
    assert result[0]["status"]=="unstable",result
    target.unlink()
    alias=root/"outside"
    alias.write_bytes(content_bytes)
    target.symlink_to(alias)
    result=scan(root,[(digest,len(content_bytes))],verify)
    assert result[0]["status"]=="unsafe",result
print("streaming reader refuses a changing file or symlink")


resume = reader["resumable_content"]
original = scan
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as directory:
    root = Path(directory)
    source = root/"store"
    destination = root/"receipts"
    destination.mkdir()
    requests=[]
    for number in range(18):
        raw=str(number).encode()
        digest=sha256(raw).hexdigest()
        shard=source/digest[:2]
        shard.mkdir(exist_ok=True,parents=True)
        (shard/digest).write_bytes(raw)
        requests.append((digest,len(raw)))
    calls=[]
    def interrupt(root,rows,read):
        calls.append(len(rows))
        if len(calls)>1:
            raise reader["ScanDeadline"]("synthetic interrupt")
        return original(root,rows,read)
    globals_for_resume=resume.__globals__
    globals_for_resume["STORE"]=source
    globals_for_resume["inspect_batch"]=interrupt
    try:
        resume(destination,0,requests,{"verified"})
    except reader["ScanDeadline"]:
        pass
    else:
        raise AssertionError("expected interrupt")
    assert calls==[16,2]
    calls.clear()
    rows=resume(destination,0,requests,{"verified"})
    assert calls==[2] and len(rows)==len(requests)
print("interrupted batch resumes from verified group")
