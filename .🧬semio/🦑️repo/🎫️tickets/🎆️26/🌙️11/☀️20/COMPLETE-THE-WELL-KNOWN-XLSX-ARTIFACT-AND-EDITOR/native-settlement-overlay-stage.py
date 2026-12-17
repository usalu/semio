from pathlib import Path
import hashlib
import json
import os

root = Path(__file__).parent / "🗑️generated" / "native-settlement"
overlay = Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b")
manifest = lambda name: json.loads((root / (name + ".json")).read_text())
digest = lambda data: hashlib.sha256(data).hexdigest()

regression = manifest("regression")
bridge = manifest("bridge-regression")
context = manifest("context")
cases = [
    (context["path"], "owned-context.rs", context["preimage"], context["candidate"]),
    (regression["path"], "owner-succession-bridge.rs", bridge["base"], bridge["candidate"]),
]
verified = []
for relative, candidate, expected_before, expected_after in cases:
    dest, live = overlay / relative, Path(relative)
    assert not dest.is_symlink() and dest.stat().st_nlink == 1 and not dest.samefile(live)
    before, after = dest.read_bytes(), (root / candidate).read_bytes()
    assert (digest(before), digest(after)) == (expected_before, expected_after)
    verified.append((dest, live, before, after, digest(live.read_bytes()), candidate))

for dest, live, before, after, live_sha, candidate in verified:
    saved = root / (candidate + ".original")
    with saved.open("xb") as out:
        out.write(before)
    temporary = dest.with_name("native-settlement.stage")
    with temporary.open("xb") as out:
        out.write(after)
    assert dest.read_bytes() == before
    os.replace(temporary, dest)
    assert dest.read_bytes() == after and digest(live.read_bytes()) == live_sha
    print(dest, digest(after), "replica", live_sha)
