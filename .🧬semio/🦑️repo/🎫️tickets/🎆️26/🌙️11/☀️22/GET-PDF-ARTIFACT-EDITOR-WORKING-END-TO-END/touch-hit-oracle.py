import hashlib,json,sys
from pathlib import Path
import pypdf,pymupdf
p=Path(sys.argv[1]);doc=pymupdf.open();page=doc.new_page(width=400,height=300);page.insert_text((55,100),'TARGETMARK',fontsize=18);page.insert_text((230,100),'NEIGHBORMARK',fontsize=18);doc.save(p);doc.close()
r=pypdf.PdfReader(p,strict=True);assert len(r.pages)==1
positions={}
def visitor(text,cm,tm,font,size):
 for word in ('TARGETMARK','NEIGHBORMARK'):
  if word in text:positions[word]=(tm[4]*cm[0]+tm[5]*cm[2]+cm[4],tm[4]*cm[1]+tm[5]*cm[3]+cm[5])
text=r.pages[0].extract_text(visitor_text=visitor);assert text.count('TARGETMARK')==text.count('NEIGHBORMARK')==1 and positions=={'TARGETMARK':(55,200),'NEIGHBORMARK':(230,200)}
with pymupdf.open(p) as d:
 a=d[0].search_for('TARGETMARK');b=d[0].search_for('NEIGHBORMARK');assert len(a)==len(b)==1 and a[0].x1<b[0].x0
 print(json.dumps({'sha256':hashlib.sha256(p.read_bytes()).hexdigest(),'pages':1,'size':[400,300],'target':list(a[0]),'neighbor':list(b[0]),'readers':['pypdf','pymupdf']}))
