from hashlib import sha256
from pathlib import Path

live = Path.cwd()
cut = Path('/Users/ueli/.lv/o/3f08/c/8c8aeb089d9a')
for path in ['🌎️hub/🧩️compositions/🪵️sourcing', '✏️s/🔌️plugins/🪵️sourcing']:
    def files(root):
        return {p.relative_to(root): sha256(p.read_bytes()).hexdigest() for p in (root / path).rglob('*') if p.is_file() and not p.is_symlink()}
    a, b = files(cut), files(live)
    changed = sorted(str(p) for p in a.keys() | b.keys() if a.get(p) != b.get(p))
    print(path, 'held', len(a), 'live', len(b), 'changed', len(changed), *changed, sep='\n')
