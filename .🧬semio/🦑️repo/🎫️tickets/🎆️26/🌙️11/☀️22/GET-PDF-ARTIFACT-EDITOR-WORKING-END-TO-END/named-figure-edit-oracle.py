"""🖼️ Compare figure Alt while checking page links and visible pixels."""
import hashlib,json,pathlib,sys,pymupdf,pypdf
from pypdf.generic import ContentStream

def inspect(path,alt):
 r=pypdf.PdfReader(path,strict=True);assert len(r.pages)==1;p=r.pages[0];assert p['/Resources']['/Properties']['/P0'].get_object()['/MCID']==0
 ops=ContentStream(p.get_contents(),r).operations;assert any(op==b'BDC' and list(map(str,args))==['/Figure','/P0'] for args,op in ops);assert sum(op==b'Do' for _,op in ops)==1
 root=r.trailer['/Root'];fig=root['/StructTreeRoot']['/K'].get_object();assert fig['/S']=='/Figure' and fig['/Alt']==alt and fig['/K']==0 and fig['/Pg'].get_object()==p
 with pymupdf.open(path) as d:
  assert len(d)==1 and len(d[0].get_images(full=True))==1;pix=d[0].get_pixmap(alpha=False);pixels=hashlib.sha256(pix.samples).hexdigest();kind,ref=d.xref_get_key(d.pdf_catalog(),'StructTreeRoot');assert kind=='xref';tree=int(ref.split()[0]);kind,ref=d.xref_get_key(tree,'K');assert kind=='xref';figure=int(ref.split()[0]);assert d.xref_get_key(figure,'S')==('name','/Figure') and d.xref_get_key(figure,'Alt')==('string',alt) and d.xref_get_key(figure,'K')==('int','0')
 return {'sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'pixelsSha256':pixels,'alt':alt,'mcid':0,'property':'P0','pages':1,'readers':['pymupdf','pypdf']}
if __name__=='__main__':
 a=inspect(pathlib.Path(sys.argv[1]),'Red sample');b=inspect(pathlib.Path(sys.argv[2]),'Updated red sample');assert a['pixelsSha256']==b['pixelsSha256'];print(json.dumps({'before':a,'after':b}))
