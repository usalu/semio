"""🎯️ Verifies compiler product waiting against a small physical Source view."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile


ticket = Path(__file__).resolve().parent
checkout = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
volume, repo, launch_checkout, dependencies = map(Path, sys.argv[1:5])
entry = next(checkout.glob(
    "🧰*/🛍*/🦑*/🔨*/📚*library/⚡*caching/🦀*cargo/🗃*unit-cache/"
    "🧵*lane/🏊*pool/🎯*product/🧪*tests/⏳*hold-and-wait/🟦*.ts"
))
producer = entry.parents[2] / "🟦️.ts"
generated = ticket / "🗑️generated" / "watch-graph-release"
previous = generated / "pre-admission-product-before.ts"
pattern = re.compile(r"""(?:\bfrom\s*|\bimport\s*(?:\(\s*)?|\brequire\(\s*|\bnew URL\(\s*)["'](\.{1,2}/[^"'\r\n]+)["']""")
with tempfile.TemporaryDirectory(prefix="claim-", dir=volume) as scratch:
    root = Path(scratch)
    (root / "node_modules").symlink_to(dependencies.resolve(strict=True), target_is_directory=True)
    for name in ("package.json", "📋️project.json", "MODULE.bazel"):
        shutil.copyfile(checkout / name, root / name)
    queue = list(entry.parent.glob("*"))
    files = {}
    while queue:
        path = queue.pop().resolve()
        relative = path.relative_to(checkout)
        if str(relative) in files or not path.is_file():
            continue
        data = path.read_bytes()
        files[str(relative)] = hashlib.sha256(data).hexdigest()
        target = root / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        if path.suffix in (".ts", ".js", ".mjs"):
            queue.extend(path.parent / match[1] for match in pattern.finditer(data.decode()))
    (generated / "product-lane-readonly-inputs.json").write_text(json.dumps(files, ensure_ascii=False))
    control = dict(os.environ, SEMIO_TEST_ARTIFACT_DIR=str(root), SEMIO_WORKSPACE_ROOT=str(root))
    command = [repo, "--repo", launch_checkout, "--lang=en", "tools", "exec", "--light", "bun", "--", "test", root / entry.relative_to(checkout)]
    if previous.is_file():
        target = root / producer.relative_to(checkout)
        current = target.read_bytes()
        target.write_bytes(previous.read_bytes())
        red = subprocess.run([*command, "-t", "a cold image is unchanged"], cwd=root, env=control, capture_output=True, timeout=30)
        target.write_bytes(current)
        (generated / "product-lane-readonly-red.log").write_bytes(red.stdout + red.stderr)
        if red.returncode != 1 or b"m/u/k" not in red.stderr:
            raise RuntimeError((red.stdout + red.stderr).decode(errors="replace"))
    green = subprocess.run(command, cwd=root, env=control, capture_output=True, timeout=40)
    (generated / "product-lane-readonly-green.log").write_bytes(green.stdout + green.stderr)
    print((green.stdout + green.stderr).decode(errors="replace"))
    sys.exit(green.returncode)
