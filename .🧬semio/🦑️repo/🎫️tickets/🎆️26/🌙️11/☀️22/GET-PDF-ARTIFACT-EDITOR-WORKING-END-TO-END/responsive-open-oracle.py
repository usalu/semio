"""📱 Verify a two-page responsive Save with two independent readers."""
import hashlib,json,pathlib,sys,pymupdf,pypdf
p=pathlib.Path(sys.argv[1]);a=pypdf.PdfReader(p,strict=True);b=pymupdf.open(p);assert len(a.pages)==len(b)==2
for i,text in enumerate(('SHARED STABLE NEWWORD END','UNCHANGED SECOND PAGE')):
 assert text in a.pages[i].extract_text() and text in b[i].get_text()
 assert tuple(map(float,a.pages[i].mediabox))==(0,0,612,792) and tuple(b[i].mediabox)==(0,0,612,792)
print(json.dumps({'pages':2,'sha256':hashlib.sha256(p.read_bytes()).hexdigest(),'readers':['pymupdf','pypdf']}))
