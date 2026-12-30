import hashlib,io,json,sys
from pathlib import Path
from PIL import Image,ImageDraw
from pypdf import PdfReader
import fitz

def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def validate(path):
    reader=PdfReader(path,strict=True)
    assert len(reader.pages)==1
    page=reader.pages[0]
    assert [float(v) for v in page.mediabox]==[0,0,200,160]
    objects=page["/Resources"]["/XObject"].get_object()
    images=[ref.get_object() for ref in objects.values() if ref.get_object().get("/Subtype")=="/Image"]
    assert len(images)==1
    image=images[0]
    assert image.get("/Filter")=="/DCTDecode" and int(image["/Width"])==40 and int(image["/Height"])==40
    with fitz.open(path) as doc:
        assert len(doc)==1 and len(doc[0].get_images())==1
        pix=doc[0].get_pixmap(alpha=False)
        samples=[list(pix.pixel(x,y)[:3]) for x,y in [(60,80),(100,80),(20,20),(150,120)]]
        assert samples[0][0]>220 and samples[0][2]<30
        assert samples[1][2]>220 and samples[1][0]<30
        assert all(v>=250 for v in samples[2]+samples[3])
    return {"sha256":sha(path),"pages":1,"size":[200,160],"jpeg":[40,40],"filter":"DCTDecode","readers":["pypdf","pymupdf"],"samples":samples}
def fixture(path):
    image=Image.new("RGB",(40,40))
    draw=ImageDraw.Draw(image)
    draw.rectangle((0,0,19,39),fill=(255,0,0))
    draw.rectangle((20,0,39,39),fill=(0,0,255))
    raw=io.BytesIO()
    image.save(raw,format="JPEG",quality=95,subsampling=0)
    doc=fitz.open()
    page=doc.new_page(width=200,height=160)
    page.insert_image(fitz.Rect(40,40,120,120),stream=raw.getvalue())
    doc.save(path);doc.close()
    return validate(path)
def saved(source,path):
    original=validate(source)
    reader=PdfReader(path,strict=True)
    assert len(reader.pages)==1 and [float(v) for v in reader.pages[0].mediabox]==[0,0,200,160]
    with fitz.open(source) as a,fitz.open(path) as b:
        x=a[0].get_pixmap(alpha=False);y=b[0].get_pixmap(alpha=False)
        assert (x.width,x.height,x.samples)==(y.width,y.height,y.samples)
    return {"sha256":sha(path),"pixelsEqual":True,"size":[200,160],"readers":["pypdf","pymupdf"],"sourceSha256":original["sha256"]}
def png(source,path):
    validate(source)
    with fitz.open(source) as doc:
        reference=doc[0].get_pixmap(matrix=fitz.Matrix(150/72,150/72),alpha=False)
        actual=fitz.Pixmap(path.read_bytes())
        assert (reference.width,reference.height)==(actual.width,actual.height)==(417,334)
        points=[(60,80),(100,80),(20,20),(150,120)]
        differences=[]
        for x,y in points:
            x,y=round(x*150/72),round(y*150/72)
            a=reference.pixel(x,y)[:3];b=actual.pixel(x,y)[:3]
            differences.append(max(abs(i-j) for i,j in zip(a,b)))
        assert max(differences)<=12,differences
    return {"sha256":sha(path),"size":[417,334],"maxDiff":max(differences),"samples":len(points),"reader":"pymupdf"}
def off_validate(path):
    reader=PdfReader(path,strict=True)
    assert len(reader.pages)==1
    page=reader.pages[0]
    assert [float(v) for v in page.mediabox]==[0,0,200,160]
    assert [float(v) for v in page.cropbox]==[0,60,120,160]
    objects=page["/Resources"]["/XObject"].get_object()
    images=[ref.get_object() for ref in objects.values() if ref.get_object().get("/Subtype")=="/Image"]
    assert len(images)==1 and images[0].get("/Filter")=="/DCTDecode"
    assert (int(images[0]["/Width"]),int(images[0]["/Height"]))==(40,40)
    with fitz.open(path) as doc:
        page=doc[0];assert (page.rect.width,page.rect.height)==(120,100)
        refs=page.get_images();assert len(refs)==1
        rects=page.get_image_rects(refs[0][0]);assert len(rects)==1 and rects[0].x0>=page.rect.width
        pix=page.get_pixmap(alpha=False)
        assert pix.pixel(40,40)[:3]==(0,255,0) and pix.pixel(100,80)[:3]==(255,255,255)
    return {"sha256":sha(path),"pages":1,"size":[120,100],"media":[200,160],"crop":[0,60,120,160],"jpeg":[40,40],"filter":"DCTDecode","imageOffPage":True,"readers":["pypdf","pymupdf"]}
def off_fixture(path):
    image=Image.new("RGB",(40,40))
    draw=ImageDraw.Draw(image)
    draw.rectangle((0,0,19,39),fill=(255,0,0))
    draw.rectangle((20,0,39,39),fill=(0,0,255))
    raw=io.BytesIO();image.save(raw,format="JPEG",quality=95,subsampling=0)
    doc=fitz.open();page=doc.new_page(width=200,height=160)
    page.draw_rect(fitz.Rect(20,20,60,60),color=(0,1,0),fill=(0,1,0))
    page.insert_image(fitz.Rect(140,20,180,60),stream=raw.getvalue())
    page.set_cropbox(fitz.Rect(0,0,120,100))
    doc.save(path);doc.close()
    return off_validate(path)
def off_saved(source,path):
    original=off_validate(source)
    reader=PdfReader(path,strict=True)
    assert len(reader.pages)==1 and [float(v) for v in reader.pages[0].mediabox]==[0,0,200,160]
    assert [float(v) for v in reader.pages[0].cropbox]==[0,60,120,160]
    with fitz.open(source) as a,fitz.open(path) as b:
        x=a[0].get_pixmap(alpha=False);y=b[0].get_pixmap(alpha=False)
        assert (x.width,x.height,x.samples)==(y.width,y.height,y.samples)
    return {"sha256":sha(path),"pixelsEqual":True,"size":[120,100],"readers":["pypdf","pymupdf"],"sourceSha256":original["sha256"]}
def off_png(source,path):
    off_validate(source)
    with fitz.open(source) as doc:
        reference=doc[0].get_pixmap(matrix=fitz.Matrix(150/72,150/72),alpha=False)
        actual=fitz.Pixmap(path.read_bytes())
        assert (reference.width,reference.height)==(actual.width,actual.height)==(250,209)
        differences=[]
        for x,y in [(40,40),(100,80)]:
            x,y=round(x*150/72),round(y*150/72)
            differences.append(max(abs(i-j) for i,j in zip(reference.pixel(x,y)[:3],actual.pixel(x,y)[:3])))
        assert max(differences)<=12,differences
        raw=actual.samples
        assert all(not (raw[i]>170 and raw[i+1]<80 and raw[i+2]<80 or raw[i]<80 and raw[i+1]<80 and raw[i+2]>170) for i in range(0,len(raw),actual.n))
    return {"sha256":sha(path),"size":[250,209],"maxDiff":max(differences),"samples":2,"excluded":True,"reader":"pymupdf"}
mode=sys.argv[1]
if mode=="fixture-offpage": result=off_fixture(Path(sys.argv[2]))
elif mode=="saved-offpage": result=off_saved(Path(sys.argv[2]),Path(sys.argv[3]))
elif mode=="png-offpage": result=off_png(Path(sys.argv[2]),Path(sys.argv[3]))
elif mode=="fixture": result=fixture(Path(sys.argv[2]))
elif mode=="saved": result=saved(Path(sys.argv[2]),Path(sys.argv[3]))
elif mode=="png": result=png(Path(sys.argv[2]),Path(sys.argv[3]))
else: raise SystemExit("unknown mode")
print(json.dumps(result))
