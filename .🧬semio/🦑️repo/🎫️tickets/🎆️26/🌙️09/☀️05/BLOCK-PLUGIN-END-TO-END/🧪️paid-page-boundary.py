from pathlib import Path
import hashlib
import re

root = Path("🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🚚️batch-driver-behavior")
parent, child = root / "🦀️.rs", root / "🎟️paid-page/🦀️.rs"
assert hashlib.sha256(parent.read_bytes()).hexdigest() == "d00b12ff68776b0e1b9abcbce45e7fb0a032fca24ba1c4253b7194c098134ede"
assert hashlib.sha256(child.read_bytes()).hexdigest() == "8afb20631ee069fa4dd79fbdbc732f11d2179e8701f21e1c133167b660355f31"
assert "#[path = \"🎟️paid-page/🦀️.rs\"]" in parent.read_text()
source = child.read_text()
for name in ("offered_source_demand", "offer_page_source_step", "accept_page_source_step", "close_source_step", "complete_command_source_step"):
    assert f"fn {name}(" in source, name
for pair in re.findall(r"#\[path\s*=\s*\"([^\"]+)\"\]|include(?:_str|_bytes)?!\(\s*\"([^\"]+)\"", source):
    relative = next(item for item in pair if item)
    assert (child.parent / relative).is_file(), relative
print("paid-page authenticated pair and literal mounts match; no Rust execution")
