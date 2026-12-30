"""🔖 Independently read a wide PDF outline beyond the panel cap."""
import io
import fitz
from pypdf import PdfReader, PdfWriter
from pypdf.generic import ArrayObject, DictionaryObject, NameObject, NumberObject, TextStringObject

count = 4105
writer = PdfWriter()
page = writer.add_blank_page(width=200, height=300)
root = DictionaryObject({NameObject('/Type'): NameObject('/Outlines'), NameObject('/Count'): NumberObject(count)})
root_ref = writer._add_object(root)
items = [DictionaryObject({NameObject('/Title'): TextStringObject('Bookmark ' + str(index)), NameObject('/Parent'): root_ref, NameObject('/Dest'): ArrayObject([page.indirect_reference, NameObject('/Fit')])}) for index in range(count)]
refs = [writer._add_object(item) for item in items]
for index, item in enumerate(items):
    if index: item[NameObject('/Prev')] = refs[index - 1]
    if index + 1 < count: item[NameObject('/Next')] = refs[index + 1]
root[NameObject('/First')], root[NameObject('/Last')] = refs[0], refs[-1]
writer._root_object[NameObject('/Outlines')] = root_ref
out = io.BytesIO()
writer.write(out)
data = out.getvalue()
reader = PdfReader(io.BytesIO(data), strict=True)
outline = reader.outline
assert len(outline) == count
assert outline[4095].title == 'Bookmark 4095' and outline[4096].title == 'Bookmark 4096' and outline[-1].title == 'Bookmark 4104'
assert all(reader.get_destination_page_number(outline[index]) == 0 for index in (0, 4095, 4096, 4104))
doc = fitz.open(stream=data, filetype='pdf')
toc = doc.get_toc()
assert len(toc) == count
assert [toc[index][1] for index in (0, 4095, 4096, 4104)] == ['Bookmark 0', 'Bookmark 4095', 'Bookmark 4096', 'Bookmark 4104']
assert all(toc[index][2] == 1 for index in (0, 4095, 4096, 4104))
doc.close()
print(f'pypdf and PyMuPDF read {count} ordered bookmarks, including both sides of 4096')
