"""Author and independently reload the JPEG picture workbook."""
from io import BytesIO
from base64 import b64decode
from json import loads
from pathlib import Path
from zipfile import ZipFile
from PIL import Image
from openpyxl import Workbook, load_workbook
from openpyxl.drawing.image import Image as SheetImage

root = Path(__file__).resolve().parents[7]
out = Path(__file__).resolve().parent / '🗑️generated/jpg-oracle'
out.mkdir(parents=True, exist_ok=True)
base = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures'
spec = loads((base / 'picture-jpeg.json').read_text())
native = loads((root / '🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/🧪️tests/🧫️fixtures/🔣️.json').read_text())
payload = b64decode(next(case['base64'] for case in native['cases'] if case['name'] == 'color-baseline'))
(out / 'picture-jpeg.jpg').write_bytes(payload)
w = Workbook()
sheet = w.active
sheet.title = spec['sheet']
sheet.add_image(SheetImage(BytesIO(payload)), 'E3')
target = out / 'picture-jpeg.xlsx'
w.save(target)
loaded = load_workbook(target)[spec['sheet']]._images[0]
assert (loaded.anchor._from.row + 1, loaded.anchor._from.col) == (spec['row'], spec['column'])
assert loaded._data() == payload
with ZipFile(target) as package:
    assert package.read('xl/media/image1.jpeg') == payload
with Image.open(BytesIO(payload)) as decoded:
    assert decoded.format == 'JPEG' and decoded.size == (spec['width'], spec['height'])
    assert max(abs(a-b) for a,b in zip(decoded.getpixel((0,0)),spec['color'])) <= 3
print('Pillow and openpyxl verified JPEG pixels, dimensions, and worksheet anchor')
