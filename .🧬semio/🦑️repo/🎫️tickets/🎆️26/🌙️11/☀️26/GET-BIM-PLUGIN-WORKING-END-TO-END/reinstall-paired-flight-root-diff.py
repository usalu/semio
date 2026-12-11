from pathlib import Path
from difflib import unified_diff

repo = Path.cwd()
ticket = Path(__file__).parent
root = Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission')
paths = [root / '🔁️reinstall/🦀️.rs', root / '🧬️schema/🔁️reinstall.json', root / '🧪️tests/🔁️reinstall/🔣️.json']
patch = []
for i, path in enumerate(paths):
    before = (repo / path).read_text().splitlines(keepends=True)
    after = (ticket / '🗑️generated' / f'lost{i}').read_text().splitlines(keepends=True)
    patch.extend(unified_diff(before, after, fromfile=f'a/{path}', tofile=f'b/{path}'))
(ticket / 'reinstall-paired-flight-root-recovered.patch').write_text(''.join(patch))
print(f'Wrote {len(patch)} diff lines')
