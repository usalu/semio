# 🌡️ Compare the real published-field dispatcher against an independent SQLite interpretation of the shared table.
import csv, pathlib, sqlite3, subprocess, sys
root = pathlib.Path.cwd() / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any'
ticket = pathlib.Path(__file__).parent
gen = ticket / '🗑️generated/vdi-part27'
gen.mkdir(parents=True, exist_ok=True)
source = root / '🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🦀️.rs'
fixture = root / '🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part27-module-connection.tsv'
program = '''#[path="SOURCE"] mod corrections;
fn main(){let file=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();for line in file.lines().skip(1){let row:Vec<_>=line.split('\\t').collect();if row[3]=="710.03"{continue}let fields:Vec<_>=row[4].split('|').map(str::to_string).collect();let result=corrections::published_record_fields(row[1].parse().unwrap(),row[3],&fields,row[2].parse().unwrap());let outcome=match result{None=>"none".into(),Some(v)=>v.invalid.iter().map(usize::to_string).collect::<Vec<_>>().join(",")};println!("{}\\t{}",row[0],outcome);}}'''.replace('SOURCE',str(source))
model = (root / '🧬️schema/📸️snapshot/📚️catalog-model/🦀️.rs').read_text()
def extract(marker):
    start = model.index(marker)
    opening = model.index('{', start)
    depth = 1
    for end in range(opening+1, len(model)):
        depth += (model[end] == '{') - (model[end] == '}')
        if depth == 0: return model[start:end+1]
    raise ValueError(marker)
stubs = """#[derive(Clone,Copy)] struct SheetId(u16);
struct RecordFamilyId(String); #[derive(Default)] struct ExtensionBag;
struct NativeRecord {family:RecordFamilyId,fields:Vec<String>,extensions:ExtensionBag}
struct CatalogueProduct {sheet:SheetId,title:(),records:Vec<NativeRecord>}
fn text_in(_: &(), _: &str)->String {"title".into()}
"""
guard = extract('pub fn record_700_projects_title') + extract('pub fn sync_titles_into_records')
program = program.replace('fn main(){', stubs+guard+'''
fn main(){let fields:Vec<String>=["700","1","","125"].into_iter().map(str::to_string).collect();let mut p=CatalogueProduct{sheet:SheetId(27),title:(),records:vec![NativeRecord{family:RecordFamilyId("700".into()),fields:fields.clone(),extensions:ExtensionBag}]};sync_titles_into_records(&mut p);assert_eq!(p.records[0].fields,fields);assert!(!record_700_projects_title(SheetId(26)));assert!(!record_700_projects_title(SheetId(27)));''')
(gen/'witness.rs').write_text(program)
subprocess.run([sys.argv[1],'--edition=2021',str(gen/'witness.rs'),'-o',str(gen/'witness')],check=True)
actual = dict(line.split('\t',1) for line in subprocess.check_output([str(gen/'witness'),str(fixture)],text=True).splitlines())
db=sqlite3.connect(':memory:')
db.execute('CREATE TABLE sample (name TEXT, sheet INTEGER, date INTEGER, family TEXT, type TEXT, idx TEXT, connection TEXT, pressure TEXT, temperature TEXT, spacing TEXT, expected TEXT) STRICT')
with fixture.open() as f:
    for row in csv.DictReader(f, delimiter='\t'):
        if row['family'] == '710.03': continue
        fields = row['fields'].split('|') + ['']*18
        db.execute('INSERT INTO sample VALUES (?,?,?,?,?,?,?,?,?,?,?)',(row['case'],int(row['sheet']),int(row['date']),row['family'],*fields[:5],fields[17],row['invalid']))
query='''SELECT name, expected, CASE WHEN sheet<>27 OR date<202507 OR family NOT IN ('700','710.04') THEN 'none' WHEN family='700' THEN trim((CASE WHEN type<>'700' THEN '1,' ELSE '' END) || (CASE WHEN idx='' OR idx GLOB '*[^0-9]*' OR CAST(idx AS INTEGER) NOT BETWEEN 1 AND 99999 THEN '2,' ELSE '' END) || (CASE WHEN spacing<>'' AND NOT json_valid('['||spacing||']') THEN '18,' ELSE '' END), ',') ELSE
 trim((CASE WHEN type<>'710.04' THEN '1,' ELSE '' END) ||
 (CASE WHEN idx='' OR idx GLOB '*[^0-9]*' OR CAST(idx AS INTEGER) NOT BETWEEN 1 AND 2147483647 THEN '2,' ELSE '' END) ||
 (CASE WHEN connection NOT IN ('1','2','3','4') THEN '3,' ELSE '' END) ||
 (CASE WHEN pressure<>'' AND NOT json_valid('['||pressure||']') THEN '4,' ELSE '' END) ||
 (CASE WHEN temperature<>'' AND NOT json_valid('['||temperature||']') THEN '5,' ELSE '' END), ',') END FROM sample'''
for name,expected,independent in db.execute(query):
    assert independent == expected == actual[name], (name, expected, independent, actual[name])
print(f'Production dispatcher and SQLite agree on {len(actual)} dated, scoped, boundary and format scenarios')
