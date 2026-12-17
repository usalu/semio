from pathlib import Path
import os
import re

name = "semio-framework-value-native-decoding-retirement"
ticket = Path(__file__).parent
for path in (Path("🧰️framework/Cargo.lock"), Path("✏️s/Cargo.lock")):
    original = path.read_text()
    assert original.count('\nname = "' + name + '"\n') == 1
    pattern = r'(?ms)^\[\[package\]\]\nname = "' + re.escape(name) + r'"\n.*?(?=^\[\[package\]\]|\Z)'
    updated, count = re.subn(pattern, "", original)
    assert count == 1
    updated = updated.replace(' "' + name + '",\n', "")
    assert name not in updated
    temporary = ticket / ("retired-decoder-" + str(os.getpid()) + ".tmp")
    temporary.write_text(updated)
    temporary.chmod(path.stat().st_mode)
    if path.read_text() != original:
        temporary.unlink()
        raise RuntimeError(f"Concurrent lock edit: {path}")
    os.replace(temporary, path)
