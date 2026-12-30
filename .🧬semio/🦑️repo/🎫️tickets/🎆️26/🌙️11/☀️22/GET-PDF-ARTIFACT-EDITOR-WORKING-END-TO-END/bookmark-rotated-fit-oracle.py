import io, json, pathlib
import fitz
from pypdf import PdfWriter, PdfReader
from pypdf.generic import Fit, NullObject

writer = PdfWriter()
for crop in (False, True):
    for rotation in (0, 90, 180, 270):
        page = writer.add_blank_page(width=600, height=800)
        if crop:
            page.cropbox.lower_left = (40, 60)
            page.cropbox.upper_right = (560, 740)
        page.rotate(rotation)
        n = len(writer.pages) - 1
        for value in (200, 700):
            writer.add_outline_item(title=f'H{n}-{value}', page_number=n, fit=Fit.fit_horizontally(value))
        for value in (100, 400):
            writer.add_outline_item(title=f'V{n}-{value}', page_number=n, fit=Fit.fit_vertically(value))
        writer.add_outline_item(title=f'H{n}-null', page_number=n, fit=Fit.fit_horizontally(None))
        writer.add_outline_item(title=f'V{n}-null', page_number=n, fit=Fit.fit_vertically(None))
buffer = io.BytesIO()
writer.write(buffer)
data = buffer.getvalue()
reader = PdfReader(io.BytesIO(data))
assert len(reader.outline) == 48
for i in range(8):
    h1, h2, v1, v2, hn, vn = reader.outline[i * 6:i * 6 + 6]
    assert [int(h1.top), int(h2.top), int(v1.left), int(v2.left)] == [200, 700, 100, 400]
    assert isinstance(hn.top, NullObject) and isinstance(vn.left, NullObject)

doc = fitz.open(stream=data, filetype='pdf')
toc = doc.get_toc(simple=False)
result = []
for i in range(8):
    page = doc[i]
    m = page.transformation_matrix * page.rotation_matrix
    # Independent transformation of two parallel lines per destination parameter.
    hs = [[list(fitz.Point(x, y) * m) for x in (0, 600)] for y in (200, 700)]
    vs = [[list(fitz.Point(x, y) * m) for y in (0, 800)] for x in (100, 400)]
    quarter = page.rotation in (90, 270)
    axis_h, axis_v = (0, 1) if quarter else (1, 0)
    assert hs[0][0][axis_h] != hs[1][0][axis_h]
    assert vs[0][0][axis_v] != vs[1][0][axis_v]
    # Product source computes only y after transforming an H line, and x for V.
    collapsed_h = hs[0][0][1] == hs[1][0][1]
    collapsed_v = vs[0][1][0] == vs[1][1][0]
    assert collapsed_h == quarter and collapsed_v == quarter
    entries = toc[6*i:6*i+6]
    result.append(dict(crop=i >= 4, rotation=page.rotation, horizontal_lines=hs,
        vertical_lines=vs, product_h_coordinate_collapses=collapsed_h,
        product_v_coordinate_collapses=collapsed_v,
        mupdf_toc=[{k: str(v) for k, v in e[3].items()} for e in entries]))
root = pathlib.Path.cwd()
source = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧭️navigation/🦀️.rs'
s = source.read_text()
for snippet in ('let across = |x: f64| place(x, media[1].max(media[3])).0;', 'let down = |y: f64| place(media[0].min(media[2]), y).1;', 'upper.map_or(height / 2.0, down)', 'left.map_or(width / 2.0, across)', '[false, upper.is_some()]', '[left.is_some(), false]'):
    assert snippet in s, snippet
print(json.dumps(dict(pymupdf=fitz.VersionBind, pypdf=__import__('pypdf').__version__, cases=result), indent=2))
