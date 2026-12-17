import json
from pathlib import Path
import re
import sqlite3

base=Path('✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap')
any_=base/'🏅️standards/🔖️1/🪆️subsets/✳️any'
viewer=any_/'👁️viewer/📦️packages/🦀️rust'
root=(base/'🦀️.rs').read_text()
mirror=(viewer/'🪞️mirror/🦀️.rs').read_text()
manifest=(viewer/'Cargo.toml').read_text()
match=re.search(r'^semio-s-artifact-gis-gismap-mutations\s*=\s*\{\s*path\s*=\s*"([^"]+)"',manifest,re.M)
assert match is not None
provider=viewer/match.group(1)/'🪞️mirror/🦀️.rs'
provider_text=provider.read_text()
serializer=(any_/'🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs').read_text()
registry=(any_/'🚪️io/🦀️.rs').read_text()
fixture=json.loads(Path(__file__).with_name('gismap-viewer-exports.json').read_text())
pattern=r'pub use semio_s_artifact_gis_gismap_mutations::standards::v1::subsets::any::io::export::serializers::artifacts::(\w+);'
db=sqlite3.connect(':memory:')
db.execute('create table routes(owner text, name text)')
db.executemany('insert into routes values (?,?)',[(owner,name) for owner,source in [('root',root),('viewer',mirror)] for name in re.findall(pattern,source)])
for name in fixture['exports']:
    assert db.execute('select count(distinct owner) from routes where name=?',(name,)).fetchone()[0]==2,name
db.execute("delete from routes where owner='viewer' and name='txt'")
assert db.execute("select count(distinct owner) from routes where name='txt'").fetchone()[0]==1
provider_export=provider_text.split('pub mod export {',1)[1]
assert re.search(r'pub mod txt\s*\{.*?pub mod v_utf_8\s*\{.*?pub mod any\s*\{.*?pub use component::\*;',provider_export,re.S)
assert 'pub fn serialize_bytes(from: &GisMapSnapshot)' in serializer and 'print_dsl(from)' in serializer
assert all('"'+value+'"' in registry for value in fixture['txtDialect'].values())
print(f"{len(fixture['exports'])} canonical viewer routes matched SQLite; UTF-8 provider and dialect verified")
