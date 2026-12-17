from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess

root = Path(__file__).parent / "🗑️generated"
source = root / "native-paste-fault-close"
old = root / "packet-close-overlay"
overlay = Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b")
packet = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base") / "📋️native"
lexer = Path("🧰️framework/🔨️modules/🎒️pack/🔤️json/🔤️lexer")
applied = {row["path"]: row["candidate"] for row in json.loads((old / "applied.json").read_text())}
faults = {row["file"]: row for row in json.loads((source / "retirement.json").read_text())}
digest = lambda data: hashlib.sha256(data).hexdigest()
def state(path):
    return digest(path.read_bytes()) if path.is_file() else None

table = [
    (packet / "action_packet.rs", "action-packet.rs", faults["action-packet.rs"]["preimage"], faults["action-packet.rs"]["candidate"]),
    (lexer / "source-spans.rs", "source-spans.rs", faults["source-spans.rs"]["preimage"], faults["source-spans.rs"]["candidate"]),
    (packet / "🧪️tests/smoke.rs", "packet-fault-smoke.rs", applied[str(packet/"🧪️tests/smoke.rs")], None),
]
verified = []
for relative, name, prior, expected in table:
    dest, file = overlay / relative, source / name
    before, after = dest.read_bytes(), file.read_bytes()
    assert not dest.is_symlink() and dest.stat().st_nlink == 1
    assert not relative.exists() or not dest.samefile(relative)
    assert digest(before) == prior and expected in [None, digest(after)]
    verified.append((relative, dest, name, before, after, state(relative)))

for relative, dest, name, before, after, live in verified:
    saved = source / (name + ".preimage")
    with saved.open("xb") as file:
        file.write(before)
    stage = dest.with_name(".fault-stage")
    with stage.open("xb") as file:
        file.write(after)
    assert dest.read_bytes() == before and state(relative) == live
    os.replace(stage, dest)
    assert dest.read_bytes() == after and state(relative) == live

rustfmt = shutil.which("rustfmt") or str(Path.home() / ".cargo/bin/rustfmt")
for relative, dest, _, before, after, live in verified:
    subprocess.run([rustfmt, "--edition", "2024", "--emit", "stdout", "--config", "skip_children=true", str(dest)],
                   stdout=subprocess.DEVNULL, check=True)
rows = [{"path": str(path), "preimage":digest(before), "candidate":digest(after), "replica":live}
        for path, dest, name, before, after, live in verified]
(source / "overlay.json").write_text(json.dumps(rows, ensure_ascii=False, indent=2) + "\n")
print(rows)
