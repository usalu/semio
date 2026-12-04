"""🧪 Compare real checkout row encoders on one immutable corpus."""
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
workspace = next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
owner = Path("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")
frozen, corpus, scratch = map(Path, sys.argv[1:4])
relative_import = re.compile(r"""(?:\bfrom\s*|\bimport\s*(?:\(\s*)?|\brequire\(\s*|\bnew URL\(\s*)["'](\.{1,2}/[^"'\r\n]+)["']""")

with tempfile.TemporaryDirectory(prefix="rows-", dir=scratch) as area:
    physical = Path(area)
    remaining = [workspace / owner]
    closure = {}
    while remaining:
        source = remaining.pop().resolve(strict=True)
        name = source.relative_to(workspace)
        if name in closure:
            continue
        data = source.read_bytes()
        destination = physical / name
        assert len(str(destination)) <= 256
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(data)
        closure[name] = hashlib.sha256(data).hexdigest()
        if source.suffix in (".ts", ".mjs", ".js"):
            remaining.extend(child for path in relative_import.findall(data.decode())
                             if (child := source.parent / path).is_file())
    assert all(hashlib.sha256((workspace / name).read_bytes()).hexdigest() == digest for name, digest in closure.items())
    command = ["node", "--expose-gc", ticket/"measure-checkout-rows.mjs", frozen/owner, corpus, physical/owner]
    results = json.loads(subprocess.check_output(command, cwd=physical, text=True, timeout=60))
    assert results["before"]["entries"] == results["after"]["entries"]
    assert results["before"]["digest"] == results["after"]["digest"]
    print(json.dumps({"runtime":subprocess.check_output(["node","--version"],text=True).strip(),
                      "closureFiles":len(closure),"currentOwnerSha256":closure[owner],**results}))
