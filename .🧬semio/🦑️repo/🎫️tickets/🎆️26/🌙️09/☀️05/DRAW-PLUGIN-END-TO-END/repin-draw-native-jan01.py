"""📌️ Pin a Draw retry after the previous producer and stage are terminal."""
import argparse
import json
import os
from pathlib import Path
import runpy
from tempfile import NamedTemporaryFile

ticket = Path(__file__).resolve().parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("old_native")
parser.add_argument("old_stage")
parser.add_argument("native")
args = parser.parse_args()
stage = runpy.run_path(str(ticket / "watch-draw-release-candidate-dec30.py"))
command = stage["PRODUCERS"][0][1]
read = stage["producer_record"]
previous = read(args.old_native)
stale_stage = read(args.old_stage)
retry = read(args.native)
assert previous.get("id") == args.old_native and previous.get("command") == command
assert previous.get("state") in {"failed", "finished"} and previous.get("exitCode") != 0
assert stale_stage.get("id") == args.old_stage and "watch-draw-release-candidate-dec30.py" in stale_stage.get("command", "")
assert stale_stage.get("state") in {"failed", "finished"} and stale_stage.get("exitCode") != 0
assert retry.get("id") == args.native and retry.get("command") == command and retry.get("state") == "running"
assert not (ticket / "🗑️generated" / "r0548").exists()
assert not (ticket / "🗑️generated" / "r0548-promoting.json").exists()
path = ticket / "draw-release-required-sources.json"
raw = path.read_bytes()
policy = json.loads(raw)
assert policy["nativeProducer"] == {"id": args.old_native, "command": command}
policy["nativeProducer"] = {"id": args.native, "command": command}
temporary = None
try:
    with NamedTemporaryFile(mode="w", encoding="utf-8", dir=path.parent, prefix=".draw-native-", suffix=".json", delete=False) as stream:
        temporary = Path(stream.name)
        json.dump(policy, stream, ensure_ascii=False, indent=2)
        stream.write("\n")
        stream.flush()
        os.fsync(stream.fileno())
    assert path.read_bytes() == raw
    temporary.replace(path)
finally:
    if temporary is not None:
        temporary.unlink(missing_ok=True)
print(f"Pinned Draw native retry {args.native}", flush=True)
