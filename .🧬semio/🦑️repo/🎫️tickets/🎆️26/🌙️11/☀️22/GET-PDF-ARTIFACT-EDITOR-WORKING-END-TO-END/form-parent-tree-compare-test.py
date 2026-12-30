from pathlib import Path
import importlib.util,sys
from pypdf import PdfWriter
from pypdf.generic import NameObject,NumberObject,NullObject
root=Path(__file__).parent
spec=importlib.util.spec_from_file_location('identity',root/'form-parent-tree-oracle.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
out=root/'🗑️generated'/'form-parent-tree';base=out/'base.pdf';assert base.is_file()
for mode in ('valid','duplicate','missing-key','missing-slot','wrong-slot','wrong-stream'):
 w=PdfWriter(clone_from=str(base));w.add_metadata({'/Title':'Metadata witness'})
 pages=w.pages;tree=w.root_object['/StructTreeRoot'];figure=tree['/K'];nums=tree['/ParentTree']['/Nums']
 if mode=='duplicate':pages[1][NameObject('/StructParents')]=NumberObject(2)
 elif mode=='missing-key':del pages[0]['/Resources']['/XObject']['/Reusable'].get_object()['/StructParents']
 elif mode=='missing-slot':nums[5][5]=NullObject()
 elif mode=='wrong-slot':nums[5][5]=pages[1].indirect_reference
 elif mode=='wrong-stream':figure['/K'][0][NameObject('/Stm')]=pages[0]['/Resources']['/XObject'].raw_get('/PageRed')
 path=out/('external-'+mode+'.pdf')
 with path.open('wb') as f:w.write(f)
 try:m.compare(base,path,'Metadata witness');ok=True
 except (AssertionError,KeyError,ValueError,TypeError):ok=False
 assert ok==(mode=='valid'),mode
assert m.compare(base,out/'external-valid.pdf','Metadata witness')['route']=='unclassified'
increment=out/'external-increment.pdf'
w=PdfWriter(str(base), incremental=True);w.add_metadata({'/Title':'Metadata witness'})
with increment.open('wb') as f:w.write(f)
assert m.compare(base,increment,'Metadata witness')['route']=='incremental-append'
try:m.compare(base,out/'external-valid.pdf','Wrong title');raise AssertionError('missing title refusal')
except AssertionError as e:
 assert 'metadata edit missing' in str(e)
print('external identity and metadata checks: valid accepted, five corruptions and wrong title rejected')
