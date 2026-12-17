"""📦️ Recreate a reviewable patch only against the exact URI source base."""
from pathlib import Path
import difflib,hashlib
root=Path.cwd();ticket=Path(__file__).resolve().parent
path=Path('🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode/🎟️uri/📄️paged.rs')
source=(root/path).read_bytes()
assert hashlib.sha256(source).hexdigest()=='f1e1f0b514ef045434d239382567c6a05dc92ce5262fc7fbaa5700621c0b2a53','live URI base changed'
candidate=(ticket/'png-paged-uri-owned.DRAFT.rs').read_bytes()
patch=''.join(difflib.unified_diff(source.decode().splitlines(keepends=True),candidate.decode().splitlines(keepends=True),fromfile='a/'+str(path),tofile='b/'+str(path)))
(ticket/'png-paged-uri-owned.guarded.patch').write_text(patch)
print('base',hashlib.sha256(source).hexdigest(),'candidate',hashlib.sha256(candidate).hexdigest())
