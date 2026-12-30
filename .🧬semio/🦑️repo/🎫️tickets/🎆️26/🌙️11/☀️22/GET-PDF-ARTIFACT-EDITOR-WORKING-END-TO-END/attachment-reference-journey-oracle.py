import contextlib,hashlib,io,json,pathlib,runpy,sys
from pypdf import PdfReader
import fitz
HERE=pathlib.Path(__file__).parent
with contextlib.redirect_stdout(io.StringIO()): create=runpy.run_path(str(HERE/'attachment-reference-oracle.py'))['create']
def check(path,stage):
 r=PdfReader(path);expected={'source':{'held.txt':b'held: exact bytes','sibling.txt':b'sibling: exact bytes'},'removed':{'held.txt':b'held: exact bytes'}}[stage]
 assert set(r.attachments)==set(expected)
 assert all(r.attachments[k]==[v] for k,v in expected.items())
 ann=[a.get_object() for a in r.pages[0]['/Annots'] if a.get_object().get('/Subtype')=='/FileAttachment'];assert len(ann)==1
 spec=ann[0]['/FS'];assert str(spec['/F'])=='held.txt' and spec['/EF']['/F'].get_data()==expected['held.txt']
 doc=fitz.open(path);names=doc.embfile_names();assert set(names)==set(expected) and all(doc.embfile_get(k)==v for k,v in expected.items())
 xref=next(doc[0].annot_xrefs())[0] if False else doc[0].annot_xrefs()[0][0];t,v=doc.xref_get_key(xref,'FS');assert t=='xref';specno=int(v.split()[0]);assert doc.xref_get_key(specno,'F')==('string','held.txt');doc.close()
 data=path.read_bytes();return {'stage':stage,'readers':['pypdf','pymupdf'],'names':sorted(expected),'heldHex':expected['held.txt'].hex(),'attachmentReference':True,'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest()}
if sys.argv[1]=='fixture':
 folder=pathlib.Path(sys.argv[2]);folder.mkdir(parents=True,exist_ok=True);data,*_=create('annotation',None);path=folder/'source.pdf';path.write_bytes(data);print(json.dumps(check(path,'source')))
elif sys.argv[1]=='check':print(json.dumps(check(pathlib.Path(sys.argv[2]),sys.argv[3])))
else:raise SystemExit('fixture <folder> | check <pdf> source|removed')
