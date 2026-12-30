from pathlib import Path
import hashlib
import json

ticket = Path(__file__).parent
objects = ticket / '🗑️generated/sheet-objects'
base = '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🖼️viewports'
source = base + '/🦀️.rs'
tests = base + '/🧪️tests/🔬️unit/🦀️.rs'
vectors = base + '/🧪️tests/🔬️unit/🧫️scale-handle.json'
draft = json.loads((ticket / '🗑️generated/sheet-draft-0749.json').read_text())
old = 'Drag::Scale { window, pad, scale, to, origin, travelled, .. } => {\n                *travelled = dist(*origin, pointer.at) >= DRAG_PIXELS * pointer.tolerance;'
new = 'Drag::Scale { window, pad, scale, to, origin, travelled, .. } => {\n                *travelled = (pointer.at[0] - origin[0]).abs() >= DRAG_PIXELS * pointer.tolerance;'
old_end = 'let end = [start[0] + case["delta"].as_f64().unwrap(), start[1]];'
new_end = 'let end = [start[0] + case["delta"].as_f64().unwrap(), start[1] + case["deltaY"].as_f64().unwrap_or_default()];'
old_move = 'tool.event(&mut context, &ToolEvent::Move(pointer(end)));\n        let expected = case["expected"].as_u64().map(|value| value as u32);'
new_move = 'if let Some(excursion) = case["excursion"].as_f64() {\n            tool.event(&mut context, &ToolEvent::Move(pointer([start[0] + excursion, start[1]])));\n        }\n        tool.event(&mut context, &ToolEvent::Move(pointer(end)));\n        let expected = case["expected"].as_u64().map(|value| value as u32);'

def transform(content, changes):
    for before, after in changes:
        if content.count(before) != 1:
            raise ValueError(f'anchor count {content.count(before)}: {before}')
        content = content.replace(before, after, 1)
    return content

planned = []
for path, changes in [(source, [(old, new)]), (tests, [(old_end, new_end), (old_move, new_move)])]:
    row = next(row for row in draft['changes'] if row['path'] == path)
    before = (objects / row['after']).read_bytes()
    assert hashlib.sha256(before).hexdigest() == row['after']
    projected = transform(before.decode(), changes).encode()
    live = Path(path).read_text()
    planned.append((path, row['after'], projected, transform(live, changes)))
row = next(row for row in draft['changes'] if row['path'] == vectors)
prior_vectors = (objects / row['after']).read_bytes()
assert hashlib.sha256(prior_vectors).hexdigest() == row['after']
assert Path(vectors).read_bytes() == prior_vectors
cases = json.loads(prior_vectors)
cases.extend([
    {'width': 20, 'cropped': True, 'scale': 60, 'grabOffset': 0, 'delta': 0, 'deltaY': 10, 'expected': None},
    {'width': 20, 'cropped': True, 'scale': 60, 'grabOffset': 0, 'delta': 0, 'excursion': -10, 'expected': None},
])
encoded = (json.dumps(cases, ensure_ascii=False, indent=2) + '\n').encode()
for path, before, projected, live in planned:
    Path(path).write_text(live)
    after = hashlib.sha256(projected).hexdigest()
    (objects / after).write_bytes(projected)
    print(f'{path}\ndraft {before} -> {after}\nlive {hashlib.sha256(live.encode()).hexdigest()}')
Path(vectors).write_bytes(encoded)
after = hashlib.sha256(encoded).hexdigest()
(objects / after).write_bytes(encoded)
print(f'{vectors}\ndraft {row["after"]} -> {after}')
