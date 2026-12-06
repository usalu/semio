"""🧊 Freeze the compiled snapshot clone subject and bind its current material roster."""
from pathlib import Path
import hashlib
import json
import shutil
import sys
ticket=Path(__file__).resolve().parent
root=next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
generated=ticket/"🗑️generated"
source=generated/"entry/debug/repo"
def digest(path):
    with path.open("rb") as stream:return hashlib.file_digest(stream,"sha256").hexdigest()
sha=digest(source)
target=generated/"cs"/("directory-clone-"+sha[:12])/"repo"
target.parent.mkdir(exist_ok=True)
if not target.exists():shutil.copy2(source,target)
assert digest(target)==sha
manifest=generated/"routes"/("directory-clone-"+sys.argv[1]+".json")
manifest.write_text(json.dumps({"path":str(target),"sha256":sha}))
print(sha)
