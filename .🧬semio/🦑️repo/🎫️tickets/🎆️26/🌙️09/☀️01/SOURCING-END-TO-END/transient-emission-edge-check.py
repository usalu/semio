from pathlib import Path
import tomllib

root = Path.cwd()
manifest = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission/📦️packages/🦀️rust/Cargo.toml'
package = tomllib.loads(manifest.read_text())
owner = (manifest.parent / package['dependencies']['semio-plugin-window-transient']['path']).resolve()
target = tomllib.loads((owner / 'Cargo.toml').read_text())
assert target['package']['name'] == 'semio-plugin-window-transient'
assert target['package']['version'] == '0.1.0'
source = (owner / target['lib']['path']).resolve().read_text()
assert '#[path = "🫧️transient/🦀️.rs"]\npub mod window_transient;' in source
assert 'pub use ephemeral_write::{EphemeralWrite,' in (owner / '../../🫧️transient/🦀️.rs').resolve().read_text()
locks = ["✏️s/Cargo.lock","✏️s/🔌️plugins/🪵️sourcing/🏭️bridge/Cargo.lock","✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/Cargo.lock","✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🧱️slabs/Cargo.lock","✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪟️windows/Cargo.lock","✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪵️beams/Cargo.lock","🌎️hub/🧩️compositions/🪵️sourcing/Cargo.lock","Cargo.lock","🌎️hub/Cargo.lock"]
for filename in locks:
    data = tomllib.loads((root / filename).read_text())
    emission = [p for p in data['package'] if p['name'] == 'semio-plugin-decl-emission']
    transient = [p for p in data['package'] if p['name'] == 'semio-plugin-window-transient']
    assert len(emission) == len(transient) == 1, filename
    assert transient[0]['version'] == '0.1.0' and 'source' not in transient[0], filename
    assert emission[0]['dependencies'].count('semio-plugin-window-transient') == 1, filename
print(f'canonical source and {len(locks)} lock identities verified')
