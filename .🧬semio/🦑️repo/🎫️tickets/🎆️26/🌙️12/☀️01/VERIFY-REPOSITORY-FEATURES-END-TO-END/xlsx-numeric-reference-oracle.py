"""🔎 Independent XML, SQLite and formulas checks for reference fixtures."""
from pathlib import Path
import json,sqlite3,sys,sysconfig,xml.etree.ElementTree as ET
cache=Path.home()/'.cache/uv/archive-v0';ext=sysconfig.get_config_var('EXT_SUFFIX')
sys.path[:0]=[str(p) for p in cache.glob('*') if (p/'numpy'/'_core'/('_multiarray_umath'+ext)).is_file()][:1]+[str(p) for p in cache.glob('*') if any((p/m/'__init__.py').is_file() for m in ('formulas','schedula','regex'))]
import formulas
cases=json.loads(Path(__file__).with_name('xlsx-numeric-reference-cases.json').read_text())['cases']
xml='<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1"><c r="A1"><v>2</v></c></row><row r="2"><c r="B2"><v>3</v></c></row><row r="10"><c r="AA10"><v>7.5</v></c></row><row r="1048576"><c r="XFD1048576"><v>9</v></c></row></sheetData></worksheet>'
root=ET.fromstring(xml);ns={'x':'http://schemas.openxmlformats.org/spreadsheetml/2006/main'}
db=sqlite3.connect(':memory:');db.execute('create table cells (coordinate text primary key, value real not null)')
for cell in root.findall('.//x:c',ns):db.execute('insert into cells values (?,?)',(cell.attrib['r'],float(cell.find('x:v',ns).text)))
for case in cases:
 key=case['formula'].replace('$','').upper();row=db.execute('select value from cells where coordinate=?',(key,)).fetchone();assert row==(case['value'],),(case,row)
 if key!='XFD1048576':
  function=formulas.Parser().ast('='+case['formula'])[1].compile();assert list(function.inputs)==[key],case
  assert float(function(case['value']))==case['value'],case
print(f"XML and SQLite matched {len(cases)} references; formulas matched {len(cases)-1}")
