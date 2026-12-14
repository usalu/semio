from pathlib import Path
import re, tomllib
root=Path.cwd()
module=root/'🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📥️lifted'
with (module/'📦️packages/🦀️rust/Cargo.toml').open('rb') as f: manifest=tomllib.load(f)
dep=(module/'📦️packages/🦀️rust'/manifest['dependencies']['semio-os-store-canonical-json']['path']).resolve()
with (dep/'Cargo.toml').open('rb') as f: owner=tomllib.load(f)
assert owner['package']['name']=='semio-os-store-canonical-json'
source=(dep/owner['lib']['path']).resolve().read_text()
assert re.search(r'#\s*\[path\s*=\s*"([^"]+)"\]\s*pub mod batch_digest\s*;',source)
path=re.search(r'#\s*\[path\s*=\s*"([^"]+)"\]\s*pub mod batch_digest\s*;',source).group(1)
digest=(dep/owner['lib']['path']).resolve().parent/path
body=digest.read_text()
for symbol in ('ArtifactStoreBatchMessage','ArtifactStoreBatchDigest','admit_artifact_batch_digest'):
    assert re.search(r'pub (?:trait|fn) '+symbol+r'\b',body)
wire=(module/'🧵️operation-wire/🦀️.rs').read_text()
assert 'use semio_os_store_canonical_json::{batch_digest,ArtifactCanonicalJson};' in wire
assert 'crate::batch_digest::' not in wire and len(re.findall(r'(?<![A-Za-z0-9_])batch_digest::', wire))==5
print('canonical batch owner and wire references verified')
