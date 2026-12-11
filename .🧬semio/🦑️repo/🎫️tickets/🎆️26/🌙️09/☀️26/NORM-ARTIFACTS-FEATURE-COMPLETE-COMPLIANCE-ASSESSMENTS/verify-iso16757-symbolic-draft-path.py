from pathlib import Path
import sqlite3,subprocess
root=next(p.parent for p in Path(__file__).resolve().parents if p.name=='.🧬semio')
base=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any'
s=(base/'✏️editor/📐️symbolic-draft/🦀️.rs').read_text();start=s.index('pub(crate) fn resolve_path');end=s.index('\n}',start)+2
selector=(base/'🖐️handcrafted/🧮️projection/🦀️.rs').read_text();i=selector.index('pub fn selector_safe(');j=selector.index('\n}',i)+2
out=Path(__file__).parent/'🗑️generated';out.mkdir(exist_ok=True);h=out/'iso-symbolic-path.rs'
h.write_text('''use std::collections::BTreeMap;
struct Geometry {objects:BTreeMap<String,()>} struct Iso16757Snapshot {geometry:Geometry}
mod handcrafted {pub mod projection {%s}}
%s
fn main(){let doc=Iso16757Snapshot{geometry:Geometry{objects:BTreeMap::from([("geom-valve-50".into(),())])}};for p in ["geometry.objects.geom-valve-50.symbolicDraft","geometry.objects.missing.symbolicDraft","geometry.objects.bad.id.symbolicDraft","geometry.objects.geom-valve-50.shapeDraft"] {println!("{}",resolve_path(&doc,p).unwrap_or_default());}}
'''%(selector[i:j],s[start:end]))
subprocess.run(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc','--edition=2021',str(h),'-o',str(out/'iso-symbolic-path')],check=True)
actual=subprocess.check_output([str(out/'iso-symbolic-path')],text=True).splitlines();db=sqlite3.connect(':memory:');db.execute('create table geometry(id text)');db.execute("insert into geometry values ('geom-valve-50')")
expected=[]
for path in ['geometry.objects.geom-valve-50.symbolicDraft','geometry.objects.missing.symbolicDraft','geometry.objects.bad.id.symbolicDraft','geometry.objects.geom-valve-50.shapeDraft']:
 prefix='geometry.objects.'; suffix='.symbolicDraft';id=path[len(prefix):-len(suffix)] if path.startswith(prefix) and path.endswith(suffix) else ''
 safe=bool(id) and not any(x in id for x in '.[]=')
 found=db.execute('select exists(select 1 from geometry where id=?)',(id,)).fetchone()[0]
 expected.append(f'geometry.objects.{id}.symbolic' if safe and found else '')
assert actual==expected,(actual,expected)
print('Production symbolic draft routing agrees with SQLite ownership in 4 cases')
