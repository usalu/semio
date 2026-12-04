import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

binary, scratch = sys.argv[1:]

def encode(path):
    row = {"version":1,"path":path,"operation":"delete","base":None,"hlc":"1796305200000-000000-g1-a"}
    return json.dumps(row).encode()+b"\n"

def cursor(size):
    return {"segment":0,"bytes":size}

with tempfile.TemporaryDirectory(prefix="span-witness-", dir=scratch) as root:
    root = Path(root)
    store = root / "source"
    workspace = root / "workspace"
    journal = store / "v1/origins/g1-a/segments/000000000000.jsonl"
    journal.parent.mkdir(parents=True)
    (workspace / ".cache/f").mkdir(parents=True)
    first, second = encode("old-a"), encode("old-b")
    journal.write_bytes(first+second)
    environment = {key:value for key,value in os.environ.items() if key != "SEMIO_MACHINE_STATE_DIRECTORY"}
    def observe(data, head):
        request = {"workspace":str(workspace),"ranges":[{"origin":"g1-a","start":cursor(0),"to":cursor(head),"head":cursor(head)}]}
        child = subprocess.run([binary,"--read-fleet","replica-gaps",str(store),"1796305200000"],input=json.dumps(request).encode(),capture_output=True,env=environment,timeout=8)
        frames = [json.loads(row) for row in child.stdout.splitlines()]
        expected = []
        end = 0
        for line in data[:head].splitlines(keepends=True):
            end += len(line)
            item = json.loads(line)
            expected.append({"path":item["path"],"end":cursor(end),"ms":int(item["hlc"][:13])})
        assert child.returncode==0 and frames[-2:]==[{"type":"window","origin":"g1-a","available":True},{"type":"complete","complete":True}],(frames,child.stderr)
        assert [event for frame in frames[:-2] for event in frame["events"]]==expected,frames
    head = len(first+second)
    observe(first+second,head)
    witness, = (workspace/".cache/f/gw").glob("*.data")
    original_witness = witness.stat().st_mtime_ns
    observe(first+second,head)
    assert witness.stat().st_mtime_ns==original_witness
    raw = json.loads(witness.read_text())
    raw["body"] = raw["body"].replace("old-b","fake-b")
    witness.write_text(json.dumps(raw))
    observe(first+second,head)
    assert witness.read_text().find("fake-b")==-1
    source_revision = journal.stat()
    replacement = encode("new-b")
    assert len(second)==len(replacement)
    journal.write_bytes(first+replacement)
    os.utime(journal, ns=(source_revision.st_atime_ns,source_revision.st_mtime_ns))
    observe(first+replacement,head)
    observe(first+replacement,len(first))
    def unavailable():
        request = {"workspace":str(workspace),"ranges":[{"origin":"g1-a","start":cursor(0),"to":cursor(head),"head":cursor(head)}]}
        child = subprocess.run([binary,"--read-fleet","replica-gaps",str(store),"1796305200000"],input=json.dumps(request).encode(),capture_output=True,env=environment,timeout=8)
        frames = [json.loads(row) for row in child.stdout.splitlines()]
        assert child.returncode==0 and frames[-2:]==[{"type":"window","origin":"g1-a","available":False},{"type":"complete","complete":True}],(frames,child.stderr)
    journal.write_bytes((first+replacement).replace(b'"version": 1',b'"version": 7',1))
    unavailable()
    journal.unlink()
    unavailable()
    print(json.dumps({"reused":True,"changedAtSameMtime":True,"corruptReceiptRefused":True,"changedHeadInvalidates":True,"corruptOrMissingSourceUnavailable":True}))
