"""📖 Compare a real ToUnicode range with independent PDF readers."""
import io
from pypdf import PdfReader
import fitz
from cmap_cursor import Cursor

cmap = b'''/CIDInit /ProcSet findresource begin
12 dict begin
begincmap
/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def
/CMapName /Test def
/CMapType 2 def
1 begincodespacerange
<0000> <FFFF>
endcodespacerange
1 beginbfrange
<0002> <0004> <007800790041>
endbfrange
endcmap
CMapName currentdict /CMap defineresource pop
end end
'''
content = b'BT /F1 12 Tf 10 100 Td <000200030004> Tj ET'
def stream(data):
    return b'<< /Length %d >>\nstream\n' % len(data) + data + b'\nendstream'
objects = [b'<< /Type /Catalog /Pages 2 0 R >>', b'<< /Type /Pages /Kids [3 0 R] /Count 1 >>', b'<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 300] /Resources << /Font << /F1 4 0 R >> >> /Contents 7 0 R >>', b'<< /Type /Font /Subtype /Type0 /BaseFont /Helvetica /Encoding /Identity-H /DescendantFonts [5 0 R] /ToUnicode 6 0 R >>', b'<< /Type /Font /Subtype /CIDFontType2 /BaseFont /Helvetica /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /DW 500 /FontDescriptor 8 0 R >>', stream(cmap), stream(content), b'<< /Type /FontDescriptor /FontName /Helvetica /Flags 32 /FontBBox [0 -200 1000 900] /ItalicAngle 0 /Ascent 800 /Descent -200 /CapHeight 700 /StemV 80 >>']
data = bytearray(b'%PDF-1.7\n')
offsets = [0]
for i, obj in enumerate(objects, 1):
    offsets.append(len(data))
    data.extend(f'{i} 0 obj\n'.encode() + obj + b'\nendobj\n')
xref = len(data)
data.extend(f'xref\n0 {len(offsets)}\n0000000000 65535 f \n'.encode())
for offset in offsets[1:]:
    data.extend(f'{offset:010} 00000 n \n'.encode())
data.extend(f'trailer\n<< /Size {len(offsets)} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n'.encode())
source = [{'low': 2, 'high': 4, 'text': 'xyA'}]
parts = []
for code in (2, 3, 4):
    cursor = Cursor(code.to_bytes(2, 'big'), source)
    while not cursor.done: cursor.step()
    parts.append(cursor.text())
expected = ''.join(parts)
reader = PdfReader(io.BytesIO(data)).pages[0].extract_text().strip()
with fitz.open(stream=bytes(data), filetype='pdf') as doc:
    mupdf = doc[0].get_text().strip()
assert reader == expected, (reader, expected)
assert mupdf == expected, (mupdf, expected)
print('pypdf and MuPDF:', repr(expected))
