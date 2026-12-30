"""🖼️ Independent two-reader input and PNG control for strict export."""
import hashlib,json,pathlib,sys
import pymupdf,pypdf

def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def fixture(d):
 d.mkdir(parents=True,exist_ok=True)
 w=h=1450;row=bytes([220,30,30])*(w//2)+bytes([20,180,40])*(w-w//2)
 pix=pymupdf.Pixmap(pymupdf.csRGB,w,h,row*h,False);(d/"source.jpg").write_bytes(pix.tobytes("jpg",jpg_quality=95))
 doc=pymupdf.open()
 for n in range(2):
  p=doc.new_page(width=612,height=792);p.insert_text((72,72),"CONTROL PAGE" if n==0 else "IMAGE PAGE")
  if n==0:
   p.draw_rect((60,100,180,220),fill=(0,0,1),color=None)
   stream=doc.get_new_xref()
   doc.update_object(stream, "<<>>")
   doc.update_stream(stream,b"q 260 500 100 120 re W n 1 0 1 rg 225 515 m 225 630 395 630 395 515 c h f Q")
   contents=" ".join(f"{xref} 0 R" for xref in [*p.get_contents(),stream])
   doc.xref_set_key(p.xref,"Contents",f"[{contents}]")
 doc.save(d/"initial.pdf");doc.close();return initial(d/"initial.pdf",d/"source.jpg")
def initial(pdf,jpg):
 a=pypdf.PdfReader(pdf,strict=True);b=pymupdf.open(pdf);assert len(a.pages)==len(b)==2
 for n,term in enumerate(("CONTROL PAGE","IMAGE PAGE")):
  assert term in a.pages[n].extract_text() and term in b[n].get_text()
 operators=[operator for _,operator in a.pages[0].get_contents().operations]
 clip=operators.index(b"W")
 assert operators[clip-1:clip+2]==[b"re",b"W",b"n"] and b"c" in operators[clip+2:]
 sample_control(b[0].get_pixmap(alpha=False))
 pix=pymupdf.Pixmap(jpg.read_bytes());assert (pix.width,pix.height)==(1450,1450)
 return {"pages":2,"jpegPixels":pix.width*pix.height,"initialSha256":digest(pdf),"jpegSha256":digest(jpg),"readers":["pymupdf","pypdf"]}
def saved(pdf,jpg):
 a=pypdf.PdfReader(pdf,strict=True);b=pymupdf.open(pdf);assert len(a.pages)==len(b)==2
 assert "CONTROL PAGE" in a.pages[0].extract_text() and "CONTROL PAGE" in b[0].get_text()
 assert "IMAGE PAGE" in a.pages[1].extract_text() and "IMAGE PAGE" in b[1].get_text()
 sample_control(b[0].get_pixmap(alpha=False))
 images=[x.get_object() for x in a.pages[1]["/Resources"]["/XObject"].get_object().values() if x.get_object().get("/Subtype")=="/Image"]
 assert len(images)==1 and images[0].get("/Filter")=="/DCTDecode" and int(images[0]["/Width"])==1450 and int(images[0]["/Height"])==1450
 assert images[0]._data==jpg.read_bytes()
 found=b[1].get_images(full=True);assert len(found)==1 and found[0][2:4]==(1450,1450)
 pix=b[1].get_pixmap(alpha=False);samples=pix.samples
 assert any(samples[i]>150 and samples[i+1]<90 for i in range(0,len(samples)-2,pix.n))
 assert any(samples[i+1]>130 and samples[i]<90 for i in range(0,len(samples)-2,pix.n))
 return {"pages":2,"sha256":digest(pdf),"jpegSha256":digest(jpg),"imagePixels":1450*1450,"readers":["pymupdf","pypdf"]}
def sample_control(pix):
 assert (pix.width,pix.height)==(612,792)
 def sample(x,y):
  at=(y*pix.width+x)*pix.n
  return list(pix.samples[at:at+3])
 blue=sample(100,150)
 vector={"inside":sample(310,225),"outsideClip":sample(250,250),"outsideCurve":sample(310,176)}
 assert blue[2]>200 and blue[0]<50 and blue[1]<50
 red,green,blue_channel=vector["inside"]
 assert red>200 and green<50 and blue_channel>200
 assert all(channel>200 for key in ("outsideClip","outsideCurve") for channel in vector[key])
 return blue,vector

def png(path):
 pix=pymupdf.Pixmap(path.read_bytes())
 blue,vector=sample_control(pix)
 return {"sha256":digest(path),"width":pix.width,"height":pix.height,"blue":blue,"vector":vector}

def neutral(folder):
 entry=fixture(folder)
 with pymupdf.open(folder/"initial.pdf") as document:
  document[0].get_pixmap(alpha=False).save(folder/"control.png")
  document[1].insert_image((150,150,450,450),filename=folder/"source.jpg")
  document.save(folder/"saved-control.pdf")
 return {"fixture":entry,"control":png(folder/"control.png"),"saved":saved(folder/"saved-control.pdf",folder/"source.jpg")}

if __name__=="__main__":
 cmd=sys.argv[1]
 path=pathlib.Path(sys.argv[2])
 if cmd=="saved":
  result=saved(path,pathlib.Path(sys.argv[3]))
 else:
  result={"fixture":fixture,"png":png,"neutral":neutral}[cmd](path)
 print(json.dumps(result))
