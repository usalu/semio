"""🖼️ Synthetic large JPEG PDF and independent PNG readback."""
import io, json, pathlib, sys, zipfile
import pymupdf, pypdf

W = 1450
H = 1450

def fixture(path):
 rgb = bytearray()
 row = bytes([220, 30, 30]) * (W // 2) + bytes([20, 180, 40]) * (W - W // 2)
 for _ in range(H): rgb.extend(row)
 pix = pymupdf.Pixmap(pymupdf.csRGB, W, H, bytes(rgb), False)
 jpeg = pix.tobytes("jpg", jpg_quality=95)
 doc = pymupdf.open()
 page = doc.new_page(width=200, height=200)
 page.insert_text((20, 25), "LARGE JPEG PAGE")
 page.insert_image(pymupdf.Rect(20, 40, 180, 160), stream=jpeg, keep_proportion=False)
 doc.save(path, deflate=True)
 doc.close()
 reader = pypdf.PdfReader(path, strict=True)
 image = next(x.get_object() for x in reader.pages[0]["/Resources"]["/XObject"].get_object().values() if x.get_object().get("/Subtype") == "/Image")
 assert int(image["/Width"]) == W and int(image["/Height"]) == H and image["/Filter"] == "/DCTDecode"
 check_png_bytes(pymupdf.open(path)[0].get_pixmap(alpha=False).tobytes("png"))
 return {"width":W,"height":H,"pixels":W*H,"filter":str(image["/Filter"]),"page":[200,200],"jpegBytes":len(jpeg)}

def check_png_bytes(data):
 pix = pymupdf.Pixmap(data)
 assert (pix.width, pix.height) == (200, 200)
 def color(x,y):
  k=(y*pix.width+x)*pix.n
  return list(pix.samples[k:k+3])
 red,green,white = color(50,100),color(150,100),color(10,100)
 assert red[0]>180 and red[1]<70 and red[2]<70, red
 assert green[1]>130 and green[0]<70 and green[2]<80, green
 assert min(white)>240, white
 return {"dimensions":[pix.width,pix.height],"red":red,"green":green,"outside":white}

def output(path):
 data=path.read_bytes()
 if data[:2] == b"PK":
  with zipfile.ZipFile(io.BytesIO(data)) as archive:
   names=[x for x in archive.namelist() if x.lower().endswith(".png")]
   assert len(names)==1, names
   return {"entry":names[0], **check_png_bytes(archive.read(names[0]))}
 return {"entry":None, **check_png_bytes(data)}

if __name__ == "__main__":
 path=pathlib.Path(sys.argv[2]);path.parent.mkdir(parents=True,exist_ok=True)
 print(json.dumps(fixture(path) if sys.argv[1] == "fixture" else output(path)))
