import json
import os
import shutil
import sys
import tempfile
from pathlib import Path

fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))["cargoHardLink"]
with tempfile.TemporaryDirectory(dir=sys.argv[2]) as scratch:
    directory = Path(scratch)
    cargo = directory / "compiled"
    published = directory / "scheduler"
    staging = directory / "staging"
    cargo.write_text(fixture["executable"], encoding="utf-8")
    cargo.chmod(0o755)
    os.link(cargo, published)
    before = published.stat()
    shutil.copy2(published, staging)
    os.replace(staging, published)
    after = published.stat()
    cargo.write_text("changed compiler output", encoding="utf-8")
    assert before.st_nlink == fixture["linksBefore"]
    assert after.st_nlink == fixture["linksAfter"]
    assert before.st_ino != after.st_ino
    assert before.st_mode == after.st_mode
    assert published.read_text(encoding="utf-8") == fixture["executable"]
    print(json.dumps({"links_before": before.st_nlink, "links_after": after.st_nlink, "preserved_mode": True, "independent_bytes": True}))
