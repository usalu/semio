"""🧪️ Check frozen source witness rejection without running Cargo."""
import importlib.util
import json
import os
from pathlib import Path
import tempfile

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("fresh_source", HERE / "run-cad-fresh-component.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
cases = json.loads((HERE / "cad-fresh-source-cases.json").read_text())["cases"]
with tempfile.TemporaryDirectory(dir=HERE / "🗑️generated") as temporary:
    base = Path(temporary)
    for number, row in enumerate(cases):
        root = base / str(number)
        root.mkdir()
        source = root / "input.txt"
        source.write_text("right" if row["sourceMatches"] else "wrong")
        expected = module.digest_bytes(b"right")
        artifact = root / "Cargo.toml"
        artifact.write_text("[package]\n")
        receipt = {"consistent": row["consistent"], "digest": "sha256:" + ("a" if row["digestMatches"] else "b") * 64, "snapshotRoot": str(root), "liveRoot": str(module.owner.ROOT if row["liveRootMatches"] else base)}
        root.with_name(root.name + ".receipt.json").write_text(json.dumps(receipt))
        if row["ownerPresent"]:
            lock = root.with_name(root.name + ".lock")
            lock.mkdir()
            (lock / "owner").write_text(str(os.getpid() if row["ownerAlive"] else 2147483647))
        try:
            witness = module.attest_source(root, "sha256:" + "a" * 12, {Path("input.txt"): expected}, artifact)
            accepted = witness["fullSnapshot"] == "sha256:" + "a" * 64
        except (ValueError, OSError):
            accepted = False
        assert accepted == row["accepted"], row["name"]
print(f"{len(cases)} held-source cases passed")
