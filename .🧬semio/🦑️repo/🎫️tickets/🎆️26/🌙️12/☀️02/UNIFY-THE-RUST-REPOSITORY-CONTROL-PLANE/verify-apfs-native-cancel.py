"""🛑 Stop a real snapshot clone actor and verify its private staging is reaped."""
import json, os, signal, subprocess, tempfile, time
from pathlib import Path
base = Path(__file__).resolve().parent / "🗑️generated"
binary = os.environ["SEMIO_NATIVE_CLONE_TEST_REPO"]
with tempfile.TemporaryDirectory(prefix="clone-stop-", dir=base) as raw:
    root = Path(raw); source = root / "source"; source.mkdir()
    for i in range(10):
        branch = source / str(i); branch.mkdir()
        for j in range(400): (branch / str(j)).write_bytes(b"a")
    readonly = source / "readonly"; readonly.mkdir()
    for i in range(10): (readonly / str(i)).write_bytes(b"r")
    readonly.chmod(0o555)
    target = root / "destination"
    child = subprocess.Popen([binary, "--clone-source-snapshot-v1"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    child.stdin.write(json.dumps({"source":str(source),"target":str(target)}).encode()); child.stdin.close()
    deadline = time.monotonic() + 10
    found = []
    while time.monotonic() < deadline and child.poll() is None:
        found = list(root.glob(f".repo-clone-{child.pid}-*"))
        if found and (found[0] / "tree/readonly").is_dir() and (found[0] / "tree/readonly").stat().st_mode & 0o777 == 0o555 and any((found[0] / "tree/readonly").iterdir()): break
        found = []
        time.sleep(0.001)
    assert found and child.poll() is None, "worker completed before active staging was observed"
    child.send_signal(signal.SIGTERM)
    status = child.wait(timeout=15)
    result = {"exit":status,"stageSeen":True,"readOnlyNonemptySeen":True,"stageRemaining":[p.name for p in root.glob(".repo-clone-*")],"targetExists":target.exists(),"sourceFiles":sum(1 for p in source.rglob("*") if p.is_file())}
    (base / "routes/apfs-native-active-cancel-v4.json").write_text(json.dumps(result, indent=2)+"\n")
    print(json.dumps(result))
    readonly.chmod(0o755)
    assert status == 130 and not result["stageRemaining"] and not result["targetExists"] and result["sourceFiles"] == 4010
