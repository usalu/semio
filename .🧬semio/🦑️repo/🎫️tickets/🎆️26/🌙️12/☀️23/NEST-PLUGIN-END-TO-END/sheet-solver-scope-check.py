from pathlib import Path
import json, sqlite3, subprocess, tempfile
plugin=Path('✏️s/🔌️plugins/🪺️nest')
source_path=next(path for path in (plugin/'🗿️artifacts/◻️2d').rglob('🦀️.rs') if path.parent.name=='🔍️inspection')
source=source_path.read_text(); fixture=json.loads(next(source_path.parent.rglob('solver-scope.json')).read_text())
start=source.index('fn sheet_scope_hint('); opening=source.index('{',start); end=opening+1; depth=1
while depth:
 depth+=(source[end]=='{')-(source[end]=='}'); end+=1
helper=source[start:end]
assert 'sheet_scope_hint(rules.linear.is_some(), locale)' in source
with sqlite3.connect(':memory:') as db:
 db.execute('create table hints (mode integer, lang text, value text)')
 for row in fixture['cases']:
  for lang in ('en','de'): db.execute('insert into hints values (?,?,?)',(row['curve'],lang,row[lang]))
 expected=db.execute('select mode,lang,value from hints order by mode,lang').fetchall()
driver=r'''
#[derive(Clone,Copy)] enum Locale { En, De }
mod semio_plugin { pub fn surface_name(locale:super::Locale,en:&'static str,de:&'static str)->&'static str { match locale {super::Locale::En=>en,super::Locale::De=>de} } }
HELPER
fn main(){for curve in [false,true] {for (code,locale) in [("de",Locale::De),("en",Locale::En)] {println!("{}|{}|{}",u8::from(curve),code,sheet_scope_hint(curve,locale).unwrap_or(""));}}}
'''.replace('HELPER',helper)
generated=Path(__file__).parent/'🗑️generated';generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as d:
 d=Path(d);(d/'test.rs').write_text(driver)
 subprocess.run(['rustup','run','stable','rustc','--edition=2021',str(d/'test.rs'),'-o',str(d/'test')],check=True)
 actual=[(int(mode),lang,text or None) for mode,lang,text in (row.split('|',2) for row in subprocess.check_output([str(d/'test')],text=True).splitlines())]
 assert actual == expected
print('2D sheet-scope guidance matches EN/DE mode fixture and SQLite.')
