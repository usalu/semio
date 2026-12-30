"""🧪 Reject reordered comparison source independently."""
import importlib.util,pathlib,sys,pymupdf
s=importlib.util.spec_from_file_location('wide',pathlib.Path(__file__).with_name('compare-wide-oracle.py'));m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
d=pathlib.Path(sys.argv[1]); proof=m.fixture(d);assert proof['changes']==105 and proof['omitted']==5
with pymupdf.open(d/'after.pdf') as doc:
    doc.move_page(0,2);doc.save(d/'reordered.pdf')
try:m.verify(d/'reordered.pdf','after')
except AssertionError:pass
else:raise AssertionError('reordered pages accepted')
print('105 changes and reordered negative validated')
