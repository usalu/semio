"""🧪️ Runs unchanged holder tests with a physically isolated module tree during a checkout volume outage."""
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
checkout = next(path for path in ticket.parents if (path/"Cargo.toml").is_file())
generated = ticket/"🗑️generated"
volume, bun, dependencies = map(Path,sys.argv[1:4])
suite = sys.argv[4] if len(sys.argv)>4 else "holder"
path, options = {
    "holder": ("🧰*/🛍*/🦑*/🔨*/📚*library/🏗*build/🗄*cas/🫂*holders/🧪*tests/🟦*.ts", []),
    "budget": ("🧰*/🛍*/🦑*/🔨*/📚*library/⚡*caching/💾*storage/🔒*enforcement/📦*budget/🧪*tests/reader.ts", []),
    "affected": ("🧰*/🛍*/🦑*/🔨*/📚*library/🏗*build/🧮*task-model/🗓*dry-run/🧪*tests/🟦*.ts", ["-t","admitted affected worker serves"]),
    "cargo-history": ("🧰*/🛍*/🦑*/🔨*/📚*library/⚡*caching/🦀*cargo/🗃*unit-cache/🧪*tests/🔁*churn/🟦*.ts", ["-t","lookup log rotates|evictions are counted"]),
}[suite]
entry = next(checkout.glob(path))
pattern = re.compile(r"""(?:\bfrom\s*|\bimport\s*(?:\(\s*)?|\brequire\(\s*|\bnew URL\(\s*)["'](\.{1,2}/[^"'\r\n]+)["']""")
with tempfile.TemporaryDirectory(prefix="holders-",dir=volume) as scratch:
    root = Path(scratch)
    (root/"node_modules").symlink_to(dependencies.resolve(strict=True),target_is_directory=True)
    for name in ("package.json","📋️project.json","MODULE.bazel"):
        shutil.copyfile(checkout/name,root/name)
    queue = [entry,*entry.parent.glob("*.py"),*entry.parent.glob("*.json")]
    files = {}
    while queue:
        path = queue.pop().resolve()
        relative = path.relative_to(checkout)
        if str(relative) in files: continue
        target = root/relative
        if not path.is_file(): continue
        data = path.read_bytes()
        files[str(relative)] = hashlib.sha256(data).hexdigest()
        target.parent.mkdir(parents=True,exist_ok=True)
        target.write_bytes(data)
        if path.suffix not in (".ts",".js",".mjs"): continue
        for match in pattern.finditer(data.decode()):
            dep = path.parent/match[1]
            if dep.is_file(): queue.append(dep)
    result = subprocess.run([bun,"test",*options,root/entry.relative_to(checkout)],cwd=root,env=dict(os.environ,SEMIO_TOOL_PYTHON=sys.executable,SEMIO_WORKSPACE_ROOT=str(root),REPO_ROOT=str(root)),capture_output=True,timeout=60)
    (generated/f"physical-{suite}-suite.log").write_bytes(result.stdout+result.stderr)
    (generated/f"physical-{suite}-suite-inputs.json").write_text(json.dumps(files,ensure_ascii=False))
    print(len(files),result.returncode,(result.stdout+result.stderr).decode(errors="replace")[-1100:])
    sys.exit(result.returncode)
