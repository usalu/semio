from pathlib import Path
import json
from lxml import etree

root = Path(__file__).resolve().parents[7]
engine = root / '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine'
fixture = next(engine.glob('🎯️targets/🧊️wgpu/⚓️shell-dock/🧪️tests/*scene-support.json'))
cases = json.loads(fixture.read_text())
doc = etree.Element('cases')
for case in cases:
    etree.SubElement(doc, 'case', **{k: str(v).lower() for k, v in case.items()})
for case in doc:
    expected = bool(case.xpath("@kind = 'world-3d' and @window = @selected and @fill != 'resources'"))
    assert expected == (case.get('enabled') == 'true'), case.get('name')
files = list(engine.rglob('🦀️.rs'))
uses = [(p, p.read_text()) for p in files if 'advertise_native_scene_resources(' in p.read_text() and '🧪️tests' not in str(p)]
assert len(uses) == 3
helper = [s for p, s in uses if 'pub fn advertise_native_scene_resources(' in s]
assert len(helper) == 1 and 'kind != semio_ui_declaration::ui::SurfaceKind::World3d' in helper[0]
assert all('advertise_native_scene_resources(&mut window_view, &window_id, &kind.body_key, kind.surface_kind)' in s for p, s in uses if 'pub fn advertise_native_scene_resources(' not in s)
print(f'{len(cases)} fixture cases and both native call sites verified')
