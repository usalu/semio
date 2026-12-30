"""🆚 Two-reader fixture and saved edit proof for Compare source fencing."""
import hashlib,json,pathlib,sys
import pymupdf,pypdf

def digest(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def inspect(path,expected,marker=False):
 a=pypdf.PdfReader(path,strict=True); b=pymupdf.open(path)
 assert len(a.pages)==len(b)==2
 for i in range(2):
  for text in (a.pages[i].extract_text(),b[i].get_text()):
   assert (expected if i==0 else "UNCHANGED SECOND PAGE") in text
   if i==0 and marker: assert "FENCE COMMITTED MARKER" in text
  assert tuple(map(float,a.pages[i].mediabox))==(0,0,612,792)
 b.close()
 return digest(path)
def fixture(folder):
 folder.mkdir(parents=True,exist_ok=True)
 for name,word in (("before","OLDWORD"),("after","NEWWORD")):
  d=pymupdf.open()
  for i in range(2):
   page=d.new_page(width=612,height=792)
   page.insert_text((72,100),"SHARED STABLE " + word + " END" if i==0 else "UNCHANGED SECOND PAGE")
  d.save(folder/(name+".pdf"),deflate=True);d.close()
 return {"pages":2,"beforeSha256":inspect(folder/"before.pdf","OLDWORD"),"afterSha256":inspect(folder/"after.pdf","NEWWORD"),"readers":["pymupdf","pypdf"]}
if __name__=="__main__":
 path=pathlib.Path(sys.argv[2])
 print(json.dumps(fixture(path) if sys.argv[1]=="fixture" else {"pages":2,"sha256":inspect(path,"NEWWORD",True),"readers":["pymupdf","pypdf"]}))
