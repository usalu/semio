"""📎 Independently checks attachment identity, descriptions and binary custody."""
import pathlib, sys, hashlib, json
import pymupdf, pypdf
LONG = 'k' * 513
DESC = 'é' * 300 + '-TAIL'
BODIES = {LONG: b'long\x00\xff', 'short.bin': b'short\x00\xff', 'added.bin': b'added\x01\xfe'}
def check(path, added):
    expected = [LONG, 'short.bin'] + (['added.bin'] if added else [])
    with pymupdf.open(path) as d:
        assert len(d) == 1 and set(d.embfile_names()) == set(expected)
        for key in expected: assert d.embfile_get(key) == BODIES[key]
        assert d.embfile_info(LONG)['filename'] == 'long.bin'
        assert d.embfile_info('short.bin')['description'] == DESC
    r = pypdf.PdfReader(path, strict=True)
    arr = r.trailer['/Root']['/Names']['/EmbeddedFiles']['/Names']
    pairs = {str(arr[i]): arr[i + 1].get_object() for i in range(0, len(arr), 2)}
    assert len(pairs) == len(expected) and set(pairs) == set(expected)
    for key in expected: assert pairs[key]['/EF']['/F'].get_object().get_data() == BODIES[key]
    assert str(pairs[LONG]['/F']) == 'long.bin' and str(pairs['short.bin']['/Desc']) == DESC
    print(json.dumps({"readers": ["pymupdf", "pypdf"], "longKeyBytes": len(LONG.encode()), "descriptionBytes": len(DESC.encode()), "attachmentCount": len(expected), "bytes": path.stat().st_size, "sha256": hashlib.sha256(path.read_bytes()).hexdigest()}))
def fixture(folder):
    folder.mkdir(parents=True, exist_ok=True)
    (folder / 'added.bin').write_bytes(BODIES['added.bin'])
    d = pymupdf.open(); d.new_page(width=200, height=200)
    d.embfile_add(LONG, BODIES[LONG], filename='long.bin', desc='Long identity')
    d.embfile_add('short.bin', BODIES['short.bin'], filename='short.bin', desc=DESC)
    d.save(folder / 'source.pdf'); d.close(); check(folder / 'source.pdf', False)
if __name__ == "__main__":
    if sys.argv[1] == 'fixture': fixture(pathlib.Path(sys.argv[2]))
    elif sys.argv[1] == 'check': check(pathlib.Path(sys.argv[2]), sys.argv[3] == 'added')
    elif sys.argv[1] == 'download': assert pathlib.Path(sys.argv[2]).read_bytes() == BODIES['short.bin']; print(json.dumps({"bytes": len(BODIES['short.bin']), "sha256": hashlib.sha256(BODIES['short.bin']).hexdigest()}))
    else: raise SystemExit('invalid command')
