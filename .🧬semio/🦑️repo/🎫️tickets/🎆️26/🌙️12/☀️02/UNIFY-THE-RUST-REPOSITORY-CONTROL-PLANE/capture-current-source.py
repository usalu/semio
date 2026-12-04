"""📸️ Run the maintained checkout capturer with exact physical modules and a bounded test process."""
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
checkout = next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
origin = Path(os.environ.get("SEMIO_CAPTURE_ORIGIN",checkout)).resolve(strict=True)
assert origin==checkout or origin.name=="q" and origin.parent.is_mount() and (origin/".cache/qualification/refresh.lock").is_file()
generated = ticket/"🗑️generated"
evidence = generated / os.environ.get("SEMIO_CHECKPOINT_NAME","")
assert evidence == generated or evidence.parent == generated and evidence.name.isidentifier()
evidence.mkdir(exist_ok=True)
volume, bun = map(Path,sys.argv[1:3])
prior = sys.argv[3]
entry = next(origin.glob("🧰*/🔨*/🏃*process/🏗*build/📸*checkout-snapshot/🟦*.ts"))
pattern = re.compile(r"""(?:\bfrom\s*|\bimport\s*(?:\(\s*)?|\brequire\(\s*|\bnew URL\(\s*)["'](\.{1,2}/[^"'\r\n]+)["']""")
action=sys.argv[4] if len(sys.argv)>4 else "capture-current-source"
assert action in ("capture-current-source","retire-prior-checkout")
with tempfile.TemporaryDirectory(prefix="cap-",dir=volume) as temp:
    root = Path(temp)
    queue = [entry]
    seen = {}
    while queue:
        path = queue.pop().resolve()
        name = path.relative_to(origin)
        if str(name) in seen: continue
        target = root/name
        target.parent.mkdir(parents=True,exist_ok=True)
        data = path.read_bytes()
        target.write_bytes(data)
        seen[str(name)] = hashlib.sha256(data).hexdigest()
        if path.suffix in (".ts",".mjs",".js"):
            for value in pattern.findall(data.decode()):
                child = path.parent/value
                if child.is_file():queue.append(child)
    external = Path(os.environ.get("SEMIO_CAPTURE_DEPENDENCIES",volume/"n/test-deps-e07d4f2d0b/node_modules")).resolve(strict=True)
    owned = (volume/"authorize-source/node_modules").resolve(strict=True)
    modules = root/"node_modules"
    modules.mkdir()
    for package in external.iterdir():
        if package.name != "@semio-tech":
            (modules/package.name).symlink_to(package,target_is_directory=package.is_dir())
    (modules/"@semio-tech").symlink_to(owned/"@semio-tech",target_is_directory=True)
    (evidence/"current-source-capture-modules.json").write_text(json.dumps(seen))
    env = dict(os.environ,SEMIO_SOURCE_ORIGIN=str(origin),SEMIO_PREVIOUS_CUT=prior,
               SEMIO_CAPTURE_REPORT=str(evidence/"current-source-capture.json"))
    with (evidence/"current-source-capture.log").open("wb") as log:
        proc=subprocess.run([bun,"-e",(ticket/(action+".ts")).read_text()],cwd=root,
                            env=env,stdout=log,stderr=subprocess.STDOUT,timeout=630)
    sys.exit(proc.returncode)
