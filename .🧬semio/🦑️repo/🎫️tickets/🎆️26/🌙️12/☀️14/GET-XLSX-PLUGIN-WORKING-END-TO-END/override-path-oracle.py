"""Compare the actual Rust override cursor with Python and openpyxl package output."""
from io import BytesIO
from json import loads
from pathlib import Path
from random import Random
from struct import pack
from subprocess import check_output
from zipfile import ZipFile
from xml.etree import ElementTree as ET
from openpyxl import Workbook

here=Path(__file__).resolve().parent
fixture=here.parents[6]/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📘️workbook-selection/🧪️tests/override-path.json'
cases=loads(fixture.read_text())
def word(value):return pack('<I',value)
def text(value):
 data=value.encode();return word(len(data))+data
def check(path,overrides,declared=None,check_declared=False):
 expected=next((i for i,name in enumerate(overrides) if name=='/'+path),None)
 if check_declared: assert expected==declared
 payload=text(path)+word(len(overrides))+b''.join(text(name) for name in overrides)
 actual=check_output([here/'🗑️generated/override-path-probe'],input=payload).decode().splitlines()
 assert actual==[str(expected) if expected is not None else 'none']*4,(path,actual,expected)
for case in cases: check(case['path'],case['overrides'],case['index'],True)
rng=Random(1701);alphabet='abcXYZ/ö🟩'
for _ in range(100):
 path=''.join(rng.choice(alphabet) for _ in range(rng.randrange(24)))
 overrides=[''.join(rng.choice(alphabet) for _ in range(rng.randrange(24))) for _ in range(rng.randrange(12))]
 if rng.randrange(2): overrides.insert(rng.randrange(len(overrides)+1),'/'+path)
 check(path,overrides)
w=Workbook();w.active.title='First';w.create_sheet('Second');buffer=BytesIO();w.save(buffer)
with ZipFile(buffer) as package:
 root=ET.fromstring(package.read('[Content_Types].xml'))
 overrides=[element.attrib['PartName'] for element in root if element.tag.endswith('}Override')]
 assert '/xl/worksheets/sheet2.xml' in overrides
 check('xl/worksheets/sheet2.xml',overrides,overrides.index('/xl/worksheets/sheet2.xml'),True)
print(f'actual source agrees with {len(cases)} neutral cases, 100 independent random cases, and openpyxl override order at four grants')
