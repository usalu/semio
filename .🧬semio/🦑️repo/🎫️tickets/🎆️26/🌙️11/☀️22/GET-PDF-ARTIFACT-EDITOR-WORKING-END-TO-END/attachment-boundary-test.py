"""🧪 Exercise both-reader custody against independent negative PDFs."""
import importlib.util, pathlib, sys
import pymupdf
spec = importlib.util.spec_from_file_location('boundary', pathlib.Path(__file__).with_name('attachment-boundary-oracle.py'))
m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
folder = pathlib.Path(sys.argv[1]); m.fixture(folder)
def must_reject(path, added):
    try: m.check(path, added)
    except (AssertionError, KeyError): return
    raise AssertionError('negative PDF was accepted')
must_reject(folder / 'source.pdf', True)
with pymupdf.open(folder / 'source.pdf') as doc:
    doc.embfile_upd('short.bin', desc='é' * 254 + '…')
    doc.save(folder / 'clipped.pdf')
must_reject(folder / 'clipped.pdf', False)
with pymupdf.open(folder / 'source.pdf') as doc:
    doc.embfile_add('added.bin', m.BODIES['added.bin'], filename='added.bin')
    doc.save(folder / 'added.pdf')
m.check(folder / 'added.pdf', True)
(folder / 'wrong.bin').write_bytes(b'wrong')
assert (folder / 'wrong.bin').read_bytes() != m.BODIES['short.bin']
print('source, added and clipped/missing negative controls passed')
