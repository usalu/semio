from pathlib import Path
import re
import sys

ticket = Path(__file__).parent
names = ['retained-cancel-mark.DRAFT.patch', 'retained-cancel-exact.DRAFT.patch', 'retained-cancel-queued.DRAFT.patch', 'mounted-cancel-marker.DRAFT.patch', 'mounted-cancel-driver.DRAFT.patch']
initial = {}
staged = {}
for name in names:
    text = (ticket / name).read_text()
    for record in re.split(r'(?m)(?=^--- a/)', text):
        if not record.strip():
            continue
        lines = record.splitlines(keepends=True)
        path = Path(lines[0].removeprefix('--- a/').strip())
        if path not in initial:
            initial[path] = path.read_text() if path.exists() else None
            staged[path] = initial[path] or ''
        current = staged[path]
        for hunk in re.split(r'(?m)^@@[^\n]*\n', ''.join(lines[2:]))[1:]:
            rows = [line for line in hunk.splitlines(keepends=True) if line.startswith((' ', '-', '+'))]
            old = ''.join(line[1:] for line in rows if not line.startswith('+'))
            new = ''.join(line[1:] for line in rows if not line.startswith('-'))
            if old:
                if current.count(old) != 1:
                    raise ValueError(f'{name}: changed or ambiguous anchor in {path}')
                current = current.replace(old, new, 1)
            elif not current:
                current = new
            else:
                raise ValueError(f'{name}: unsupported insertion in {path}')
        staged[path] = current
for path, before in initial.items():
    observed = path.read_text() if path.exists() else None
    if observed != before:
        raise ValueError(f'concurrent edit in {path}')
if '--check' in sys.argv:
    print(f'{len(staged)} exact source anchors verified')
    raise SystemExit(0)
for path, content in staged.items():
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content)
    print(path)
