"""🧪 Run public source snapshot mode cases against a short physical import closure."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
source, bun, binary, scratch, dependencies = (Path(arg).resolve(strict=True) for arg in sys.argv[1:6])
owner = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot")
imports = re.compile(r"""(?:\bfrom\s*(?:\(\s*)?|\bimport\s*(?:\(\s*)?|\brequire\(\s*|\bnew URL\(\s*)["'](\.{1,2}/[^"'\r\n]+)["']""")
with tempfile.TemporaryDirectory(prefix="pm-", dir=scratch) as area:
    physical = Path(area)
    needed = [source/owner/"🟦️.ts"]
    copied = set()
    while needed:
        path = needed.pop().resolve(strict=True)
        name = path.relative_to(source)
        if name in copied:
            continue
        copied.add(name)
        data = path.read_bytes()
        destination = physical/name
        assert len(str(destination)) <= 256
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(data)
        if path.suffix in (".ts", ".mjs", ".js"):
            needed.extend(child for relative in imports.findall(data.decode())
                          if (child := path.parent/relative).is_file())
    (physical/"node_modules").symlink_to(dependencies, target_is_directory=True)
    proof = physical/"proof.mjs"
    proof.write_bytes((ticket/"verify-public-snapshot-modes.mjs").read_bytes())
    environment = dict(os.environ, SEMIO_LANGUAGE="en", SEMIO_PROOF_TICKET=str(ticket))
    subprocess.run([bun, proof, physical/owner, binary, *sys.argv[6:]], cwd=physical,
                   env=environment, timeout=30, check=True)
