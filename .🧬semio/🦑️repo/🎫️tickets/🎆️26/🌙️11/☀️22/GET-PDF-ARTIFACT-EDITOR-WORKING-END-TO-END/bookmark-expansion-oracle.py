"""🔖 Verify bookmark order and open state independently with pypdf and MuPDF."""
import pathlib, sys, json, hashlib
import pymupdf
from pypdf import PdfReader, PdfWriter

def create(path, case, nested):
    w = PdfWriter(); w.add_blank_page(width=200, height=300)
    parent = w.add_outline_item(title='Parent', page_number=0, is_open=case != 'closed')
    if case == 'closed': w.add_outline_item(title='Prior', page_number=0, parent=parent)
    w.add_outline_item(title='Nested', page_number=0, parent=parent if nested else None)
    with open(path, 'wb') as f: w.write(f)
def check(path, case, nested):
    root = PdfReader(path, strict=True).trailer['/Root']['/Outlines'].get_object()
    parent = root['/First'].get_object(); assert parent['/Title'] == 'Parent'
    expected = (['Prior'] if case == 'closed' else []) + (['Nested'] if nested else [])
    children = []; item = parent.get('/First')
    while item:
        item = item.get_object(); children.append(str(item['/Title'])); item = item.get('/Next')
    assert children == expected, children
    if expected: assert int(parent['/Count']) == (-len(expected) if case == 'closed' else len(expected))
    else: assert int(parent.get('/Count', 0)) == 0
    next_item = parent.get('/Next')
    assert (str(next_item.get_object()['/Title']) if next_item else None) == (None if nested else 'Nested')
    with pymupdf.open(path) as d:
        toc = d.get_toc(simple=False)
        wanted = [(1, 'Parent')] + [(2, child) for child in expected] + ([] if nested else [(1, 'Nested')])
        assert [(row[0], row[1]) for row in toc] == wanted
        if expected: assert toc[0][3]['collapse'] is (case == 'closed')
    print(json.dumps({"case":case,"stage":"nested" if nested else "source","count":int(parent.get('/Count', 0)),"children":children,"readers":["pymupdf","pypdf"],"bytes":path.stat().st_size,"sha256":hashlib.sha256(path.read_bytes()).hexdigest()}))
if __name__ == '__main__':
    if sys.argv[1] == 'fixture':
        root = pathlib.Path(sys.argv[2]); root.mkdir(parents=True, exist_ok=True)
        for case in ('closed', 'leaf'):
            create(root / (case + '.pdf'), case, False); check(root / (case + '.pdf'), case, False)
    elif sys.argv[1] == 'check': check(pathlib.Path(sys.argv[2]), sys.argv[3], sys.argv[4] == 'nested')
    else: raise SystemExit('invalid command')
