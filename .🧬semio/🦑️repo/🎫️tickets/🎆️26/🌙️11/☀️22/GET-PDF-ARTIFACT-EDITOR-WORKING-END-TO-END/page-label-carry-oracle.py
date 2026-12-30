"""🏷️ Natural page labels and page identity checked by two PDF readers."""
import hashlib,json,pathlib,sys,pymupdf,pypdf
SOURCE=['X-4294967295','X-4294967296','X-4294967297'];TARGET=['T-1','T-2']
def inspect(path,labels,words):
 r=pypdf.PdfReader(path,strict=True);d=pymupdf.open(path);assert len(r.pages)==len(d)==len(words);assert r.page_labels==labels and [p.get_label() for p in d]==labels
 assert [p.extract_text().strip() for p in r.pages]==words and [p.get_text().strip() for p in d]==words
 d.close();return {'labels':labels,'words':words,'sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'readers':['pymupdf','pypdf']}
def fixture(folder):
 folder.mkdir(parents=True,exist_ok=True)
 for name,words,prefix,start in [('source',['SOURCE ONE','SOURCE TWO','SOURCE THREE'],'X-',4294967295),('target',['TARGET ONE','TARGET TWO'],'T-',1)]:
  d=pymupdf.open()
  for text in words:d.new_page(width=200,height=100).insert_text((20,50),text)
  d.xref_set_key(d.pdf_catalog(),'PageLabels',f'<< /Nums [0 << /S /D /P ({prefix}) /St {start} >>] >>');d.save(folder/(name+'.pdf'));d.close()
 return {'source':inspect(folder/'source.pdf',SOURCE,['SOURCE ONE','SOURCE TWO','SOURCE THREE']),'target':inspect(folder/'target.pdf',TARGET,['TARGET ONE','TARGET TWO'])}
if __name__=='__main__':
 mode=sys.argv[1];p=pathlib.Path(sys.argv[2]);print(json.dumps(fixture(p) if mode=='fixture' else inspect(p,SOURCE,['SOURCE ONE','SOURCE TWO','SOURCE THREE']) if mode=='source' else inspect(p,['T-1',*SOURCE,'T-2'],['TARGET ONE','SOURCE ONE','SOURCE TWO','SOURCE THREE','TARGET TWO'])))
