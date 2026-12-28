from pathlib import Path
import json
import base64
import openpyxl

base = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures')
fixture = json.loads((base / 'picture.json').read_text())
workbook = openpyxl.load_workbook(base / 'picture.xlsx')
images = workbook[fixture['sheet']]._images
actual = [{'row': image.anchor._from.row + 1, 'column': image.anchor._from.col, 'name': image.anchor.pic.nvPicPr.cNvPr.descr, 'widthEmu': image.anchor.ext.cx, 'heightEmu': image.anchor.ext.cy} for image in images]
assert actual == fixture['pictures'], (actual, fixture['pictures'])
assert base64.b64encode(images[0]._data()).decode() == fixture['pngBase64']
print(f'openpyxl verified {len(actual)} picture anchors')
