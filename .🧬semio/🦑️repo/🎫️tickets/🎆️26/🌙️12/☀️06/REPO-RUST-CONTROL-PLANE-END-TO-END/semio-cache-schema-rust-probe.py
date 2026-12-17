"""🔬 Exercise the same Semio schema with authenticated Rust dependencies."""
from hashlib import file_digest
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent.resolve()
compiler, sdk, capsule = (Path(arg).resolve(strict=True) for arg in sys.argv[1:])
files = capsule / "files"
roster = json.loads((capsule / "evidence.json").read_bytes())["files"]
receipt, = files.glob("libsemio_framework_repo_installation-*.rmeta.semio-deps")
names = {item.rsplit("-",1)[0]: item for item, _ in json.loads(receipt.read_bytes())["dependencies"]}
archives = []
for name in ("serde_json", "semio_framework_schema_validator"):
    for kind in (".rlib", ".rmeta"):
        archive = files / ("lib" + names[name] + kind)
        with archive.open("rb") as stream:
            assert not archive.is_symlink() and file_digest(stream,"sha256").hexdigest() == roster[archive.name]
        archives.append(f"--extern={name}={archive}")
root = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio").resolve(strict=True)
with tempfile.TemporaryDirectory(prefix="cache-schema-", dir=ticket/"🗑️generated") as temporary:
    executable = Path(temporary)/"law"
    env = {**os.environ,"SDKROOT":str(sdk),"TMPDIR":temporary,"TMP":temporary,"TEMP":temporary}
    target_lib = Path(subprocess.check_output([compiler,"--print","target-libdir"],text=True).strip())
    linker = target_lib.parent/"bin/rust-lld"
    subprocess.run([compiler,"--edition=2021",str(ticket/"semio-cache-schema-law.rs"),"-o",str(executable),
                    "-Ldependency="+str(files),*archives,"-Zunstable-options","-Clinker-flavor=darwin-lld",
                    "-Clinker="+str(linker)],check=True,env=env)
    subprocess.run([executable,root/"🧬️schema/🔣️.json",root/"🧪️tests/cache-file-shapes.json"],check=True,env=env)
