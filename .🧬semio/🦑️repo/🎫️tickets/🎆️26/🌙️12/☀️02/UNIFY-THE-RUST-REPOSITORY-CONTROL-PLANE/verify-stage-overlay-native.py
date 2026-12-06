"""⚖️ Validate the real bounded overlay worker with Python physical byte observations."""
from pathlib import Path
import json
import os
import signal
import subprocess
import sys
import tempfile
import time

repo, scratch, cases, contract = map(Path, sys.argv[1:])
fixture = json.loads(cases.read_bytes())
policy = json.loads(contract.read_bytes())["definitions"]["Protocol"]["const"]
command = [repo, policy["argument"]]

def run(request):
    return subprocess.run(command, input=json.dumps(request).encode(), capture_output=True, timeout=10)

def identities(root):
    return {entry.name: (entry.lstat().st_ino, entry.lstat().st_ctime_ns, entry.lstat().st_mtime_ns)
            for entry in root.iterdir()}

with tempfile.TemporaryDirectory(prefix="stage-content-", dir=scratch) as temporary:
    directory = Path(temporary)
    live, overlay, external = (directory / name for name in ("source", "overlay", "external"))
    for root in (live, overlay, external):
        root.mkdir()
    for row in fixture["cases"]:
        for root, content in ((live, row["live"]), (overlay, row["held"])):
            path = root / row["name"]
            path.write_text(content, encoding="utf-8")
            os.utime(path, (fixture["timestamp"],)*2)
    names = [row["name"] for row in fixture["cases"]]
    request = dict(version=1, source=str(live), target=str(overlay), paths=names)
    expected = [(live/name).read_bytes() == (overlay/name).read_bytes() for name in names]
    before = identities(live), identities(overlay)
    result = run(request)
    assert result.returncode == 0, (result.stderr, result.returncode)
    assert json.loads(result.stdout) == dict(version=1, matches=expected)
    assert (identities(live), identities(overlay)) == before
    for invalid in [dict(request, paths=["../external"]), dict(request, paths=[names[0]]*2),
                    dict(request, target=str(live)), dict(request, target=str(directory))]:
        result = run(invalid)
        assert result.returncode == 2 and not result.stdout, (invalid, result)
    if os.name != "nt":
        (external/"outside").write_bytes(b"untouchable")
        (live/"linked").symlink_to(external, target_is_directory=True)
        (overlay/"linked").mkdir()
        (overlay/"linked"/"outside").write_bytes(b"untouchable")
        result = run(dict(request, paths=["linked/outside"]))
        assert result.returncode == 0 and json.loads(result.stdout) == dict(version=1, matches=[None]), result
        stalled = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        try:
            stalled.stdin.write(b"{")
            stalled.stdin.flush()
            time.sleep(.15)
            started = time.monotonic()
            stalled.send_signal(signal.SIGINT)
            assert stalled.wait(timeout=3) == 130
            assert not stalled.stdout.read()
            print(json.dumps({"interruptMs": (time.monotonic()-started)*1000}))
        finally:
            if stalled.poll() is None:
                stalled.kill()
                stalled.wait()
            for stream in (stalled.stdin, stalled.stdout, stalled.stderr):
                stream.close()
    print(json.dumps({"matches": expected, "pathRefusals": 4, "unchangedPhysicalLeaves": len(names)*2}))
