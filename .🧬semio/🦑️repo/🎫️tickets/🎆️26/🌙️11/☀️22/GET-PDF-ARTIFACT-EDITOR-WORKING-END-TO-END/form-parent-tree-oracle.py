from pathlib import Path
import hashlib, json, runpy, sys, re, struct
import fitz
from pypdf import PdfReader, PdfWriter
from pypdf.generic import NameObject, NumberObject, NullObject

def check(path):
    pdf = PdfReader(path, strict=True)
    pages = list(pdf.pages)
    tree = pdf.root_object['/StructTreeRoot']
    figref = tree.raw_get('/K')
    figure = figref.get_object()
    mcr = figure['/K'][0]
    formref = mcr.raw_get('/Stm')
    resources = pages[0]['/Resources']['/XObject']
    names = [name for name in resources if resources.raw_get(name) == formref]
    used = [operands[0] for operands, opcode in pages[0].get_contents().operations if opcode == b'Do']
    if len(names) != 1 or used.count(names[0]) != 2 or mcr.raw_get('/Pg') != pages[0].indirect_reference:
        return False
    form = formref.get_object()
    if form.get('/Subtype') != '/Form' or form.get('/StructParents') != 2 or mcr.get('/MCID') != 5:
        return False
    owners = []
    seen = set()
    def visit(resources):
        xobjects = resources.get('/XObject')
        if xobjects is None: return
        for item in xobjects.get_object().values():
            ref = item if hasattr(item, 'idnum') else None
            obj = item.get_object()
            if obj.get('/Subtype') != '/Form': continue
            identity = (ref.idnum, ref.generation) if ref else id(obj)
            if identity in seen: continue
            seen.add(identity)
            if '/StructParents' in obj: owners.append(int(obj['/StructParents']))
            visit(obj.get('/Resources', {}))
    for page in pages:
        if '/StructParents' in page: owners.append(int(page['/StructParents']))
        visit(page['/Resources'])
    if len(owners) != len(set(owners)) or owners.count(2) != 1:
        return False
    nums = tree['/ParentTree']['/Nums']
    pairs = [(int(nums[i]), nums[i+1]) for i in range(0, len(nums), 2)]
    keys = [k for k, _ in pairs]
    if len(keys) != len(set(keys)) or keys.count(2) != 1:
        return False
    slot = dict(pairs)[2]
    page_slot = dict(pairs).get(1)
    return len(slot) > 5 and slot[5] == figref and page_slot is not None and len(page_slot) > 7 and page_slot[7] == figref

def pixels(path):
    with fitz.open(path) as doc:
        return [hashlib.sha256(struct.pack('>II', pix.width, pix.height) + pix.samples).hexdigest() for page in doc for pix in [page.get_pixmap(alpha=False)]]

def selftest():
    root = Path(__file__).parent
    out = root / '🗑️generated' / 'form-parent-tree'
    out.mkdir(parents=True, exist_ok=True)
    base = out / 'base.pdf'
    sys.argv = [str(root / 'form-mcr-scope-fixture.py'), str(base)]
    runpy.run_path(sys.argv[0], run_name='__main__')
    assert check(base)
    reference = pixels(base)
    for case in ('duplicate-key', 'missing-key', 'missing-slot', 'wrong-slot', 'wrong-stream'):
        w = PdfWriter(clone_from=str(base))
        pages = w.pages
        tree = w.root_object['/StructTreeRoot']
        nums = tree['/ParentTree']['/Nums']
        figure = tree['/K']
        if case == 'duplicate-key':
            pages[1][NameObject('/StructParents')] = NumberObject(2)
        elif case == 'missing-key':
            del pages[0]['/Resources']['/XObject']['/Reusable'].get_object()['/StructParents']
        elif case == 'missing-slot':
            nums[5][5] = NullObject()
        elif case == 'wrong-slot':
            nums[5][5] = pages[1].indirect_reference
        else:
            figure['/K'][0][NameObject('/Stm')] = pages[0]['/Resources']['/XObject'].raw_get('/PageRed')
        target = out / (case + '.pdf')
        with target.open('wb') as f: w.write(f)
        assert not check(target), case
        assert pixels(target) == reference, case
    print(json.dumps({'base':str(base), 'pixel_sha256':reference, 'accepted':'base', 'rejected':['duplicate-key','missing-key','missing-slot','wrong-slot','wrong-stream']}))
    

def compare(original, saved, title):
    original, saved = Path(original), Path(saved)
    assert check(original) and check(saved), 'Form identity or ParentTree mismatch'
    assert pixels(original) == pixels(saved), 'visible pages changed'
    pdf = PdfReader(saved, strict=True)
    assert str(pdf.metadata.title) == title, 'metadata edit missing'
    fig = pdf.root_object['/StructTreeRoot']['/K']
    mcr = fig['/K']
    assert mcr[1].raw_get('/Pg') == pdf.pages[1].indirect_reference and mcr[1]['/MCID'] == 7 and '/Stm' not in mcr[1]
    before, after = original.read_bytes(), saved.read_bytes()
    offsets = re.findall(rb'startxref\s+(\d+)\s+%%EOF', before)
    route = 'unclassified'
    latest = re.findall(rb'startxref\s+(\d+)\s+%%EOF', after)
    if offsets and latest and after.startswith(before):
        xref = int(latest[-1])
        header = after[xref:xref+4096].split(b'stream',1)[0]
        if xref >= len(before) and re.match(rb'\d+\s+\d+\s+obj\s*<<', header) and re.search(rb'/Type\s*/XRef\b',header) and re.search(rb'/Prev\s+' + offsets[-1] + rb'\b',header):
            route = 'incremental-append'
    return {'originalSha256':hashlib.sha256(before).hexdigest(),'savedSha256':hashlib.sha256(after).hexdigest(), 'pixels':pixels(saved), 'title':title, 'route':route, 'readers':['pypdf','pymupdf']}

if __name__ == '__main__':
    if len(sys.argv) == 1: selftest()
    elif len(sys.argv) == 5 and sys.argv[1] == 'compare': print(json.dumps(compare(*sys.argv[2:])))
    else: raise SystemExit('usage: form-parent-tree-oracle.py [compare ORIGINAL SAVED TITLE]')
