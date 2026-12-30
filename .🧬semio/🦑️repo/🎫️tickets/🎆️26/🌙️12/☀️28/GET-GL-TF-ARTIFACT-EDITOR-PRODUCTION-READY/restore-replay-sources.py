"""📦 Restore absent sources from an authenticated peer read without overwriting live files."""
from pathlib import Path
import base64
import hashlib
import json
import os
import sys
import tempfile


def recover(receipt, sources, peer, anchor_digest):
    text = receipt.read_text()
    start = next(index for index, line in enumerate(text.splitlines()) if line.lstrip().startswith("{"))
    packet, _ = json.JSONDecoder().raw_decode("\n".join(text.splitlines()[start:]))
    assert packet["ok"] and packet["target"] == peer and packet["verb"] == "read"
    rows = {row["path"]: row for row in packet["result"]["rows"]}
    assert rows[sources[0]]["sha256"] == anchor_digest
    root = Path.cwd().resolve()
    pending = []
    for name in sources:
        row = rows[name]
        data = base64.b64decode(row["base64"], validate=True)
        assert row["bytes"] == len(data), name
        assert row["sha256"] == hashlib.sha256(data).hexdigest(), name
        text = data.decode("utf-8")
        if Path(name).suffix == ".json":
            assert isinstance(json.loads(text), dict), name
        target = root / name
        assert target.resolve().is_relative_to(root), name
        if target.exists():
            assert target.read_bytes() == data, f"Peer and live source differ: {name}"
            print(f"Identical live source: {name}")
        else:
            pending.append((target, data))
    for target, data in pending:
        target.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.NamedTemporaryFile(dir=receipt.parent, delete=False) as staged:
            temporary = Path(staged.name)
            staged.write(data)
            staged.flush()
            os.fsync(staged.fileno())
        try:
            os.chmod(temporary, 0o644)
            try:
                os.link(temporary, target)
            except FileExistsError:
                assert target.read_bytes() == data, f"A different source arrived during recovery: {target.relative_to(root)}"
                print(f"Identical source arrived: {target.relative_to(root)}")
            else:
                print(f"Restored authenticated source: {target.relative_to(root)}")
        finally:
            temporary.unlink()


if __name__ == "__main__":
    recover(Path(sys.argv[1]), json.loads(sys.argv[2]), sys.argv[3], sys.argv[4])
