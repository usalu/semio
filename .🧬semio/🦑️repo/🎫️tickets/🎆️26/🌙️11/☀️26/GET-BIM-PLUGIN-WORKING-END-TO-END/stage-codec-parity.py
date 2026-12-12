from pathlib import Path
from difflib import unified_diff
import hashlib

root = Path.cwd()
ticket = Path(__file__).parent
targets = {
    '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎬️media-slots/🦀️.rs': ('d125058a24a0fca54ebacc2e3954ec313a5f64d1cb51eb7757116dc89d4aa19f', '#[value(rename_all="camelCase")]', '#[value(rename_all="camelCase",deny_unknown_fields)]'),
    '🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/💼️job/📥️source/🦀️.rs': ('b517267697aab5b83f3e97a571a73bdf37bd51f75e8be2c169404fcccd206fc4', '#[value(crate="::semio_framework_value",rename_all="camelCase")]', '#[value(crate="::semio_framework_value",rename_all="camelCase",deny_unknown_fields)]'),
}
parts = []
for path, (digest, old, new) in targets.items():
    data = (root / path).read_bytes()
    assert hashlib.sha256(data).hexdigest() == digest
    source = data.decode()
    assert source.count(old) == 2
    changed = source.replace(old, new)
    parts.extend(unified_diff(source.splitlines(keepends=True), changed.splitlines(keepends=True), fromfile='a/'+path, tofile='b/'+path))
(ticket / 'codec-parity-staged.patch').write_text(''.join(parts))
print('staged 4 strictness flags from exact pinned sources')
