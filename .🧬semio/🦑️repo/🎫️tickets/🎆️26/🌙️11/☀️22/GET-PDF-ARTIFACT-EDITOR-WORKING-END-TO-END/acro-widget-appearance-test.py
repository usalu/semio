import importlib.util, json, pathlib, sys
import pymupdf
from pypdf import PdfReader, PdfWriter
from pypdf.generic import NameObject

here = pathlib.Path(__file__).parent
spec = importlib.util.spec_from_file_location('widget_oracle', here / 'acro-widget-oracle.py')
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
target = here / '🗑️generated' / 'acro-widget-appearance-test'
target.mkdir(parents=True, exist_ok=True)
good = target / 'good.pdf'
bad = target / 'bad.pdf'
off = target / 'off.pdf'
mismatch = target / 'mismatch.pdf'
swapped = target / 'swapped.pdf'
oracle.fixture(good)
writer = PdfWriter(clone_from=good)
annotation = next(a.get_object() for a in writer.pages[0]['/Annots'] if a.get_object().get('/T') == 'agree')
normal = annotation['/AP']['/N'].get_object()
normal[NameObject('/Approved')] = normal.raw_get('/Off')
with bad.open('wb') as stream:
    writer.write(stream)

def old_check(path):
    doc = pymupdf.open(path)
    widgets = {w.field_name: w for w in doc[0].widgets()}
    assert widgets['address.name'].field_value == 'Ada'
    assert widgets['agree'].field_value == 'Approved'
    reader = PdfReader(str(path), strict=True)
    fields = reader.get_fields()
    assert fields['address.name'].get('/V') == 'Ada'
    assert str(fields['agree'].get('/V')) == '/Approved'
    annotation = next(a.get_object() for a in reader.pages[0]['/Annots'] if a.get_object().get('/T') == 'agree')
    assert str(annotation['/AS']) == '/Approved'
    normal = annotation['/AP']['/N'].get_object()
    assert '/Approved' in normal and '/Off' in normal
    assert len(doc[0].get_pixmap().samples) > 0

writer = PdfWriter(clone_from=good)
annotation = next(a.get_object() for a in writer.pages[0]['/Annots'] if a.get_object().get('/T') == 'agree')
normal = annotation['/AP']['/N'].get_object()
off_stream, on_stream = normal.raw_get('/Off'), normal.raw_get('/Approved')
normal[NameObject('/Off')], normal[NameObject('/Approved')] = on_stream, off_stream
with swapped.open('wb') as stream:
    writer.write(stream)
writer = PdfWriter(clone_from=good)
annotation = next(a.get_object() for a in writer.pages[0]['/Annots'] if a.get_object().get('/T') == 'agree')
annotation[NameObject('/AS')] = NameObject('/Off')
annotation[NameObject('/V')] = NameObject('/Off')
with off.open('wb') as stream:
    writer.write(stream)
writer = PdfWriter(clone_from=good)
annotation = next(a.get_object() for a in writer.pages[0]['/Annots'] if a.get_object().get('/T') == 'agree')
annotation[NameObject('/AS')] = NameObject('/Off')
with mismatch.open('wb') as stream:
    writer.write(stream)
controls = {'good': good, 'bad': bad, 'swapped': swapped}
for case in json.loads((here / 'acro-widget-appearance-cases.json').read_text()):
    path = controls[case['name']]
    for name, check in [('old', lambda: old_check(path)), ('current', lambda: oracle.check(path, 'Ada', 'Approved'))]:
        try:
            check()
            passed = True
        except AssertionError:
            passed = False
        assert passed is case[name], (case['name'], name, passed)
oracle.check(off, 'Ada', 'Off')
try:
    oracle.check(mismatch, 'Ada', 'Approved')
except AssertionError:
    pass
else:
    raise AssertionError('mismatched value and appearance state accepted')
print('old reader accepted identical and swapped states; strengthened reader rejects')
