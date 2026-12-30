from pathlib import Path
import hashlib
import json

ticket = Path(__file__).parent
draft = json.loads((ticket / '🗑️generated/sheet-draft-0737.json').read_text())
base = '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🖼️viewports'
source = base + '/🦀️.rs'
tests = base + '/🧪️tests/🔬️unit/🦀️.rs'
vectors = base + '/🧪️tests/🔬️unit/🧫️scale-handle.json'
replacements = [
    ('Scale { id: String, window: PaperRect, pad: f64, scale: u32, to: u32 },', 'Scale { id: String, window: PaperRect, pad: f64, scale: u32, to: u32, origin: P, travelled: bool },'),
    ('self.drag = Drag::Scale { id: placed.viewport.clone(), window: placed.window, pad, scale: placed.scale, to: placed.scale };', 'self.drag = Drag::Scale { id: placed.viewport.clone(), window: placed.window, pad, scale: placed.scale, to: placed.scale, origin: pointer.at, travelled: false };'),
    ('Drag::Scale { window, pad, scale, to, .. } => {\n                let (old, new) = ((window.width - *pad).max(1.0), (pointer.at[0] - window.x - *pad).max(1.0));', 'Drag::Scale { window, pad, scale, to, origin, travelled, .. } => {\n                *travelled = dist(*origin, pointer.at) >= DRAG_PIXELS * pointer.tolerance;\n                let old = (window.width - *pad).max(1.0);\n                let new = (old + pointer.at[0] - origin[0]).max(1.0);'),
    ('Drag::Scale { id, scale, to, .. } if to != scale => Step::write', 'Drag::Scale { id, scale, to, travelled: true, .. } if to != scale => Step::write'),
    ('Drag::Scale { id, to, scale, .. } if to != scale => arranged_ghost', 'Drag::Scale { id, to, scale, travelled: true, .. } if to != scale => arranged_ghost'),
]

test = '''#[test]
fn the_scale_handle_uses_pointer_displacement_and_ignores_clicks() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("🧫️scale-handle.json")).expect("scale handle vectors");
    for case in vectors.as_array().expect("cases") {
        let mut rig = rig();
        let placed = rig.inference.sheet_layouts.get_mut("sh-plans").unwrap().viewports.iter_mut().find(|placed| placed.viewport == "vp-ground").unwrap();
        placed.window.width = case["width"].as_f64().unwrap();
        placed.cropped = case["cropped"].as_bool().unwrap();
        placed.scale = case["scale"].as_u64().unwrap() as u32;
        let handle = [placed.window.right(), placed.window.bottom()];
        let start = [handle[0] + case["grabOffset"].as_f64().unwrap(), handle[1]];
        let end = [start[0] + case["delta"].as_f64().unwrap(), start[1]];
        let mut context = rig.context(selected(&["vp-ground"]));
        let mut tool = Arrange::default();
        assert!(tool.event(&mut context, &ToolEvent::Down(pointer(start))).mutations.is_empty());
        tool.event(&mut context, &ToolEvent::Move(pointer(end)));
        let expected = case["expected"].as_u64().map(|value| value as u32);
        assert_eq!(!tool.preview(&context).is_empty(), expected.is_some(), "{case}");
        let released = tool.event(&mut context, &ToolEvent::Up(pointer(end)));
        match expected {
            None => assert!(released.mutations.is_empty(), "{case}"),
            Some(scale) => {
                let [ModelMutation::SetViewport(set)] = released.mutations.as_slice() else { panic!("one set-viewport: {released:?}") };
                assert_eq!((set.scale, set.crop.as_ref()), (Some(scale), None), "{case}");
            }
        }
    }
}

'''
cases = [
    {'width': 20, 'cropped': True, 'scale': 50, 'grabOffset': -4, 'delta': 0, 'expected': None},
    {'width': 20, 'cropped': True, 'scale': 60, 'grabOffset': 0, 'delta': 0, 'expected': None},
    {'width': 20, 'cropped': True, 'scale': 50, 'grabOffset': -4, 'delta': -1, 'expected': None},
    {'width': 20, 'cropped': True, 'scale': 50, 'grabOffset': -4, 'delta': -10, 'expected': 100},
    {'width': 20, 'cropped': True, 'scale': 50, 'grabOffset': 0, 'delta': -10, 'expected': 100},
    {'width': 30, 'cropped': False, 'scale': 50, 'grabOffset': -4, 'delta': -10, 'expected': 100},
]

def transform(content, changes):
    for before, after in changes:
        if content.count(before) != 1:
            raise ValueError(f'anchor count {content.count(before)}: {before}')
        content = content.replace(before, after, 1)
    return content

test_anchor = '#[test]\nfn a_context_menu_selects_the_viewport_under_the_pointer_and_keeps_the_selection_elsewhere()'
output = {}
for path, changes in [(source, replacements), (tests, [(test_anchor, test + test_anchor)])]:
    change = next(row for row in draft['changes'] if row['path'] == path)
    original = (ticket / '🗑️generated/sheet-objects' / change['after']).read_bytes()
    if hashlib.sha256(original).hexdigest() != change['after']:
        raise ValueError('draft object hash mismatch')
    projected = transform(original.decode(), changes).encode()
    output[path] = (change['after'], projected)
    live = Path(path).read_text()
    transform(live, changes)

vector_bytes = (json.dumps(cases, ensure_ascii=False, indent=2) + '\n').encode()
for path, changes in [(source, replacements), (tests, [(test_anchor, test + test_anchor)])]:
    live = Path(path)
    live.write_text(transform(live.read_text(), changes))
    before, projected = output[path]
    digest = hashlib.sha256(projected).hexdigest()
    (ticket / '🗑️generated/sheet-objects' / digest).write_bytes(projected)
    print(f'{path}\ndraft {before} -> {digest}\nlive {hashlib.sha256(live.read_bytes()).hexdigest()}')
Path(vectors).write_bytes(vector_bytes)
print(f'{vectors}\nnew {hashlib.sha256(vector_bytes).hexdigest()}')
