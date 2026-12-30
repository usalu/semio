"""✂️ Verify unchanged crop and media boxes through two PDF readers."""
import hashlib,json,pathlib,sys
import pymupdf,pypdf

def inspect(path):
 a=pypdf.PdfReader(path,strict=True);b=pymupdf.open(path);assert len(a.pages)==len(b)==1
 assert tuple(map(float,a.pages[0].mediabox))==(0,0,612,792)
 assert tuple(map(float,a.pages[0].cropbox))==(0,0,612,792)
 assert tuple(b[0].mediabox)==(0,0,612,792) and tuple(b[0].cropbox)==(0,0,612,792)
 assert "CROP ESCAPE CONTROL" in a.pages[0].extract_text() and "CROP ESCAPE CONTROL" in b[0].get_text()
 return {"pages":1,"media":[0,0,612,792],"crop":[0,0,612,792],"sha256":hashlib.sha256(path.read_bytes()).hexdigest(),"readers":["pymupdf","pypdf"]}
def fixture(path):
 path.parent.mkdir(parents=True,exist_ok=True);d=pymupdf.open();p=d.new_page(width=612,height=792);p.insert_text((160,70),"CROP ESCAPE CONTROL");p.draw_rect((40,40,120,120),color=None,fill=(1,0,0));d.save(path);d.close();return inspect(path)
if __name__=="__main__":
 command=sys.argv[1];path=pathlib.Path(sys.argv[2]);print(json.dumps(fixture(path) if command=="fixture" else inspect(path)))
