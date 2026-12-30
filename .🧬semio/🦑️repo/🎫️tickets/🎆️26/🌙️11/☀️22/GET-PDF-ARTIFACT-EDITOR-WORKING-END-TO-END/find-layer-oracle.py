import hashlib,json,pathlib,sys,tempfile
import fitz
from pypdf import PdfReader
from pypdf.generic import ContentStream
root=pathlib.Path(__file__).parent
vectors={v['id']:v for v in json.loads((root/'replace-all-layer-vectors.json').read_text())}
initial={'A':'MARK A','B':'MARK B'}
def create(path,text):
 with fitz.open() as doc:
  a=doc.add_ocg('A',on=True);b=doc.add_ocg('B',on=False);page=doc.new_page(width=240,height=120)
  page.insert_text((20,40),text['A'],oc=a);page.insert_text((20,80),text['B'],oc=b);doc.save(path,no_new_id=True)
def check(path,stage):
 expected=initial if stage=='source' else vectors[stage]['expected'];reader=PdfReader(path,strict=True);assert len(reader.pages)==1
 oc=reader.trailer['/Root']['/OCProperties'];assert {str(r.get_object()['/Name']) for r in oc['/OCGs']}=={'A','B'}
 ops=ContentStream(reader.pages[0].get_contents(),reader).operations;assert sum(op==b'BDC' for _,op in ops)==2
 alltext=reader.pages[0].extract_text();assert sorted(alltext.splitlines())==sorted(expected.values()),(alltext,expected)
 observed={}
 with tempfile.TemporaryDirectory(dir=root/'🗑️generated') as d:
  for name in ['A','B']:
   with fitz.open(path) as doc:
    groups={v['name']:k for k,v in doc.get_ocgs().items()};assert set(groups)=={'A','B'};doc.set_layer(-1,on=[groups[name]],off=[groups['B' if name=='A' else 'A']]);view=pathlib.Path(d)/(name+'.pdf');doc.save(view)
   with fitz.open(view) as doc:observed[name]=doc[0].get_text().strip()
 assert observed==expected,(observed,expected);data=pathlib.Path(path).read_bytes()
 return {'stage':stage,'readers':['pypdf','pymupdf'],'layers':observed,'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest()}
mode,path=sys.argv[1:3];path=pathlib.Path(path)
if mode=='fixture':path.parent.mkdir(parents=True,exist_ok=True);create(path,initial);stage='source'
elif mode.startswith('reference-'):stage=mode.removeprefix('reference-');create(path,vectors[stage]['expected'])
else:stage=mode
print(json.dumps(check(path,stage)))
