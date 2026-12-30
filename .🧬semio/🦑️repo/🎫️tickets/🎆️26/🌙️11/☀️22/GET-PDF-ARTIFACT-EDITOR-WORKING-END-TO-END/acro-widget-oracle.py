import importlib.util, pathlib, sys
import pymupdf
from pypdf import PdfReader

here = pathlib.Path(__file__).parent

def fixture(path):
    spec = importlib.util.spec_from_file_location('acro_fixture', here / 'acro-form-fixture.py')
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    path.parent.mkdir(parents=True, exist_ok=True)
    module.build(path)
    doc = pymupdf.open(path)
    widget = next(w for w in doc[0].widgets() if w.field_name == 'agree')
    body = doc.xref_object(widget.xref, compressed=True)
    assert '/Yes' in body
    doc.update_object(widget.xref, body.replace('/Yes', '/Approved'))
    tmp = path.with_name('acro-widget-next.pdf')
    doc.save(tmp, garbage=0, deflate=False, no_new_id=True)
    doc.close()
    tmp.replace(path)

def check(path, expected_text, expected_check):
    doc = pymupdf.open(path)
    widgets = {w.field_name: w for w in doc[0].widgets()}
    assert widgets['address.name'].field_value == expected_text, widgets['address.name'].field_value
    assert widgets['agree'].field_value == expected_check, widgets['agree'].field_value
    reader = PdfReader(str(path), strict=True)
    fields = reader.get_fields()
    assert fields['address.name'].get('/V') == expected_text
    assert str(fields['agree'].get('/V')) == '/' + expected_check
    annotation = next(a.get_object() for a in reader.pages[0]['/Annots'] if a.get_object().get('/T') == 'agree')
    assert str(annotation['/AS']) == '/' + expected_check
    normal = annotation['/AP']['/N'].get_object()
    assert '/Approved' in normal and '/Off' in normal, list(normal)
    images = []
    for state in ('Off', 'Approved'):
        render = pymupdf.open(stream=path.read_bytes(), filetype='pdf')
        page = render[0]
        widget = next(w for w in page.widgets() if w.field_name == 'agree')
        rect = widget.rect
        render.xref_set_key(widget.xref, 'AS', '/' + state)
        page = render.reload_page(page)
        pixmap = page.get_pixmap(matrix=pymupdf.Matrix(2, 2), clip=rect, annots=True)
        images.append((pixmap.width, pixmap.height, pixmap.n, pixmap.samples))
        render.close()
    assert images[0][:3] == images[1][:3] and images[0][3] != images[1][3], 'checkbox on and off appearances render identically'
    assert sum(sample < 128 for sample in images[1][3]) > sum(sample < 128 for sample in images[0][3]), 'checked appearance lacks additional dark marks'
    print('pymupdf+pypdf', expected_text, expected_check, 'checkbox states render distinctly')

if __name__ == "__main__":
    path = pathlib.Path(sys.argv[2])
    if sys.argv[1] == 'fixture':
        fixture(path)
        check(path, 'Ada', 'Approved')
    elif sys.argv[1] == 'check':
        check(path, sys.argv[3], sys.argv[4])
    else:
        raise SystemExit('fixture <pdf> | check <pdf> <text> <Approved|Off>')
