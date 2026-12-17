#!/usr/bin/env python3
"""🧪 Prepare a sentinel test from the exact linked R2 window source."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
archive = generated / "canvas-borrowed-lanes-r2-dec12.zip"
assert sha256(archive.read_bytes()).hexdigest() == "af8a48620538622a8159898f688a075dbcaa503971dd8963a43cebd93c2dbbb1"
out = generated / "cbtest-window_transient"
response, = out.glob("semio_plugin_window_transient-*.rsp")
lines = response.read_text().splitlines()
root, = (Path(line) for line in lines if line.endswith(".rs") and "semio_plugin_window_transient-" in line)
source = root.read_text()
adapter = (ticket / "canvas-borrowed-lanes-dec12.rs").read_text()
with ZipFile(archive) as staged:
    path, = (item for item in staged.namelist() if item.endswith("/🪟️window/🦀️.rs"))
    assert adapter in staged.read(path).decode()
assert source.count(adapter) == 1
sentinel = out / "canvas-limit-sentinel.rs"
sentinel.write_text(source + "\n" + (ticket / "canvas-borrowed-limit-sentinel-dec12.rs").read_text())
binary = out / "canvas-limit-sentinel"
rewritten = [str(sentinel) if line == str(root) else str(binary) if line == str(out / "canvas-window-test") else line for line in lines]
assert rewritten != lines
(out / "canvas-limit-sentinel.rsp").write_text("\n".join(rewritten) + "\n")
print("prepared", sha256(sentinel.read_bytes()).hexdigest())
