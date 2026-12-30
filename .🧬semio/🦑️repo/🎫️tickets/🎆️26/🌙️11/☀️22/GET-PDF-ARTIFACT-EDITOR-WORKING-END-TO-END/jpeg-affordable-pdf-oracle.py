from io import BytesIO
from pathlib import Path
from PIL import Image
import json
import fitz
import pypdf
import sys
import zipfile

W,H=257,193

def fixture(path):
    rgb=bytes(c for y in range(H) for x in range(W) for c in ((x*13+y*7+(x*y)%47)%256,(x*3+y*17+(x*y)%29)%256,(x*19+y*5+(x*y)%71)%256))
    data=BytesIO()
    Image.frombytes('RGB',(W,H),rgb).save(data,format='JPEG',quality=87,subsampling=2,progressive=True,restart_marker_blocks=2)
    jpeg=data.getvalue()
    doc=fitz.open(); page=doc.new_page(width=200,height=200)
    page.insert_image(fitz.Rect(20,30,180,170),stream=jpeg,keep_proportion=False)
    doc.new_page(width=200,height=200).insert_text((30,80),'Second page')
    doc.save(path,deflate=True);doc.close()
    reader=pypdf.PdfReader(path,strict=True)
    images=[item.get_object() for item in reader.pages[0]['/Resources']['/XObject'].values() if item.get_object().get('/Subtype')=='/Image']
    assert len(images)==1
    image=images[0]
    assert image['/Filter']=='/DCTDecode' and (image['/Width'],image['/Height'])==(W,H) and image._data==jpeg
    pix=fitz.Pixmap(image._data);assert (pix.width,pix.height)==(W,H)
    assert 0xffc2 in [int.from_bytes(jpeg[i:i+2],'big') for i in range(len(jpeg)-1)]
    assert any(bytes((255,i)) in jpeg for i in range(208,216))
    return {'width':W,'height':H,'pixels':W*H,'jpegBytes':len(jpeg),'pages':len(reader.pages),'progressive':True,'restart':True}

def output(path):
    data=path.read_bytes()
    with zipfile.ZipFile(BytesIO(data)) as archive:
        names=archive.namelist();assert len(names)==2 and all(x.endswith('.png') for x in names)
        images=[fitz.Pixmap(archive.read(name)) for name in names]
        assert all((image.width,image.height)==(200,200) for image in images)
        first=images[0]
        pixel=lambda x,y:first.samples[(y*first.width+x)*first.n:(y*first.width+x)*first.n+3]
        assert min(pixel(5,5))>240
        assert len({bytes(pixel(x,y)) for x,y in [(40,40),(60,50),(90,80),(120,100),(155,150)]})>3
        return {'entries':names,'dimensions':[[x.width,x.height] for x in images]}

if __name__=='__main__':
    path=Path(sys.argv[2]);path.parent.mkdir(parents=True,exist_ok=True)
    print(json.dumps(fixture(path) if sys.argv[1]=='fixture' else output(path)))
