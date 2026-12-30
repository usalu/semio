"""🔖 Independently compare saved open and closed bookmark parents."""
import io
import json
from pathlib import Path
import fitz
from pypdf import PdfReader, PdfWriter

for opened in (False, True):
    writer = PdfWriter()
    writer.add_blank_page(width=200, height=300)
    parent = writer.add_outline_item(title='Parent', page_number=0, is_open=opened)
    writer.add_outline_item(title='Nested', page_number=0, parent=parent)
    buffer = io.BytesIO()
    writer.write(buffer)
    data = buffer.getvalue()
    reader = PdfReader(io.BytesIO(data))
    root = reader.trailer['/Root']['/Outlines'].get_object()
    item = root['/First'].get_object()
    count = item['/Count']
    assert (count > 0) == opened and abs(count) == 1
    assert reader.outline[0].title == 'Parent' and reader.outline[1][0].title == 'Nested'
    doc = fitz.open(stream=data, filetype='pdf')
    toc = doc.get_toc(simple=False)
    assert [row[1] for row in toc] == ['Parent', 'Nested']
    assert toc[0][3]['collapse'] is (not opened)
    doc.close()
    print(('open' if opened else 'closed') + ' parent count=' + str(count) + ' and MuPDF collapse=' + str(toc[0][3]['collapse']))

fixture = Path.cwd() / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/🧭️navigation/🧪️outline-indent.json'
for case in json.loads(fixture.read_text()):
    opened = case['open'] if case['children'] else True
    expected = case['children'] + ['Nested']
    assert opened is case['expectedOpen'] and expected == case['expected'], case
    writer = PdfWriter()
    writer.add_blank_page(width=200, height=300)
    parent = writer.add_outline_item(title='Parent', page_number=0, is_open=opened)
    for child in expected:
        writer.add_outline_item(title=child, page_number=0, parent=parent)
    output = io.BytesIO()
    writer.write(output)
    reader = PdfReader(io.BytesIO(output.getvalue()))
    root = reader.trailer['/Root']['/Outlines'].get_object()['/First'].get_object()
    assert (root['/Count'] > 0) is opened
    doc = fitz.open(stream=output.getvalue(), filetype='pdf')
    toc = doc.get_toc(simple=False)
    assert [row[1] for row in toc] == ['Parent'] + expected
    assert toc[0][3]['collapse'] is (not opened)
    doc.close()
print('three neutral bookmark nesting cases verified by pypdf and MuPDF')
