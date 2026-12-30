from pathlib import Path
import io,sys,json,zipfile,hashlib
root=Path(__file__).parent
for p in (root/'🗑️generated'/'oracle-venv').glob('lib/python*/site-packages'):sys.path.insert(0,str(p))
import fitz
from PIL import Image
from pypdf import PdfReader
from pypdf.generic import ContentStream
out=root/'🗑️generated'/'nested-image-neutral';out.mkdir(parents=True,exist_ok=True)
def stream(data,attrs=b''):
 return b'<< /Length '+str(len(data)).encode()+b' '+attrs+b' >>\nstream\n'+data+b'\nendstream'
blue=bytes([0,0,255])*6;green=bytes([0,255,0]);red=bytes([255,0,0])
inline_blue=b'BI /W 2 /H 3 /CS /RGB /BPC 8 ID\n'+blue+b'\nEI\n'
page=inline_blue+b'q 1 0 0 1 30 0 cm /Outer Do Q\n'
inner=(b'/2#C3#973 Do\n'+b'q 12 0 0 12 20 5 cm BI /W 1 /H 1 /CS /RGB /BPC 8 ID\n'+red+b'\nEI Q\n'+b'q 12 0 0 12 40 5 cm /2#C3#973 Do Q\n')
outer=b'/Inner Do\n'
objects=[b'<< /Type /Catalog /Pages 2 0 R >>',b'<< /Type /Pages /Count 1 /Kids [3 0 R] >>',b'<< /Type /Page /Parent 2 0 R /MediaBox [0 0 120 40] /Resources << /XObject << /Outer 5 0 R >> >> /Contents 4 0 R >>',stream(page),stream(outer,b'/Type /XObject /Subtype /Form /BBox [0 0 90 40] /Resources << /XObject << /Inner 6 0 R >> >>'),stream(inner,b'/Type /XObject /Subtype /Form /BBox [0 0 90 40] /Resources << /XObject << /2#C3#973 7 0 R >> >>'),stream(green,b'/Type /XObject /Subtype /Image /Width 1 /Height 1 /ColorSpace /DeviceRGB /BitsPerComponent 8')]
pdf=bytearray(b'%PDF-1.7\n%\xe2\xe3\xcf\xd3\n');offsets=[0]
for i,obj in enumerate(objects,1):offsets.append(len(pdf));pdf+=str(i).encode()+b' 0 obj\n'+obj+b'\nendobj\n'
xref=len(pdf);pdf+=b'xref\n0 '+str(len(offsets)).encode()+b'\n0000000000 65535 f \n'+b''.join(f'{o:010d} 00000 n \n'.encode() for o in offsets[1:]);pdf+=b'trailer\n<< /Size '+str(len(offsets)).encode()+b' /Root 1 0 R >>\nstartxref\n'+str(xref).encode()+b'\n%%EOF\n'
pdfpath=out/'nested-images.pdf';pdfpath.write_bytes(pdf)
reader=PdfReader(io.BytesIO(pdf));pg=reader.pages[0];pageops=ContentStream(pg.get_contents(),reader).operations
assert b'/2#C3#973' in pdf
print('page ops:',[(str(op),str(args)[:140]) for args,op in pageops])
outer_obj=pg['/Resources']['/XObject']['/Outer'].get_object();outerops=ContentStream(outer_obj,reader).operations
inner_obj=outer_obj['/Resources']['/XObject']['/Inner'].get_object();innerops=ContentStream(inner_obj,reader).operations
print('outer ops:',[(str(op),str(args)[:140]) for args,op in outerops]);print('inner ops:',[(str(op),str(args)[:140]) for args,op in innerops]);print('inner resource names:',list(inner_obj['/Resources']['/XObject'].keys()))
assert [op for _,op in pageops]==[b'INLINE IMAGE',b'q',b'cm',b'Do',b'Q']
assert pageops[0][0]['settings']['/W']==2 and pageops[0][0]['settings']['/H']==3 and pageops[0][0]['data']==blue
assert [op for _,op in outerops]==[b'Do'] and str(outerops[0][0][0])=='/Inner'
assert [op for _,op in innerops]==[b'Do',b'q',b'cm',b'INLINE IMAGE',b'Q',b'q',b'cm',b'Do',b'Q']
assert str(innerops[0][0][0])=='/2×3' and str(innerops[7][0][0])=='/2×3'
assert innerops[3][0]['settings']['/W']==1 and innerops[3][0]['settings']['/H']==1 and innerops[3][0]['data']==red
assert list(pg['/Resources']['/XObject'].keys())==['/Outer'] and list(outer_obj['/Resources']['/XObject'].keys())==['/Inner'] and list(inner_obj['/Resources']['/XObject'].keys())==['/2×3']
image=inner_obj['/Resources']['/XObject']['/2×3'].get_object();assert image['/Subtype']=='/Image' and image['/Width']==1 and image['/Height']==1 and image.get_data()==green

doc=fitz.open(stream=bytes(pdf),filetype='pdf');pix=doc[0].get_pixmap(matrix=fitz.Matrix(4,4),alpha=False);samples={}
for name,x,y in [('blue',0.5,0.5),('green1',30.5,0.5),('red',56,11),('green2',76,11),('background',100,11)]:
 x=int(x*4);y=int((40-y)*4);i=(y*pix.width+x)*pix.n;samples[name]=list(pix.samples[i:i+3])
print('MuPDF samples:',samples)
expected={'blue':[0,0,255],'green1':[0,255,0],'red':[255,0,0],'green2':[0,255,0],'background':[255,255,255]};assert samples==expected
cases=[('image-1-page-1.png',(2,3),(0,0,255,255)),('image-2-page-1.png',(1,1),(0,255,0,255)),('image-3-page-1.png',(1,1),(255,0,0,255))]
archive=out/'expected-images.zip'
with zipfile.ZipFile(archive,'w',compression=zipfile.ZIP_DEFLATED) as z:
 for name,size,rgba in cases:
  png=io.BytesIO();Image.new('RGBA',size,rgba).save(png,format='PNG');z.writestr(name,png.getvalue())
def verify(path):
 with zipfile.ZipFile(path) as z:
  assert z.namelist()==[case[0] for case in cases],z.namelist()
  for name,size,rgba in cases:
   data=z.read(name);im=Image.open(io.BytesIO(data));assert im.format=='PNG';assert im.size==size;(im.load());assert list(im.convert('RGBA').get_flattened_data())==[rgba]*(size[0]*size[1])
verify(archive)
if len(sys.argv)>1:verify(Path(sys.argv[1]));print('verified actual archive:',sys.argv[1])
manifest={'pdf_sha256':hashlib.sha256(pdf).hexdigest(),'name_raw':'2#C3#973','expected_zip':archive.name,'images':[{'name':name,'size':list(size),'rgba':list(rgba)} for name,size,rgba in cases],'mupdf_samples':samples}
(out/'expected.json').write_text(json.dumps(manifest,indent=2)+'\n');print('fixture:',pdfpath,'expected:',archive);print('archive pixel validation passed')
