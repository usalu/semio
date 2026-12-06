"""🃏 Compile the standalone performance probe against the selected current workspace rlib."""
from pathlib import Path
import hashlib,shutil,subprocess,sys
ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
deps=generated/"entry/debug/deps"
rlib=max(deps.glob("libsemio_framework_repo_workspace-*.rlib"),key=lambda p:p.stat().st_mtime_ns)
rustc=Path(subprocess.check_output(["rustup","which","rustc"],text=True).strip())
digest=hashlib.sha256(rlib.read_bytes()).hexdigest()
dest=generated/("pattern-index-"+sys.argv[1])
subprocess.run([rustc,"--edition=2021",str(ticket/"benchmark-pattern-index.rs"),"-L","dependency="+str(deps),"--extern","semio_framework_repo_workspace="+str(rlib),"-o",str(dest)],check=True)
print(dest,digest)
