"""🖼️ Verify named marked-content properties and a figure structure element."""
import hashlib,json,pathlib,sys,pymupdf,pypdf
from pypdf.generic import NameObject as N,DictionaryObject as D,NumberObject as I,BooleanObject as B,TextStringObject as T,DecodedStreamObject,ContentStream

def verify(path,mcid=0):
 r=pypdf.PdfReader(path,strict=True);assert len(r.pages)==1;p=r.pages[0];prop=p['/Resources']['/Properties']['/P0'].get_object();assert prop['/MCID']==mcid
 ops=ContentStream(p.get_contents(),r).operations;bdc=[args for args,op in ops if op==b'BDC'];assert len(bdc)==1 and list(map(str,bdc[0]))==['/Figure','/P0'];assert sum(op==b'Do' for _,op in ops)==1
 root=r.trailer['/Root'];fig=root['/StructTreeRoot']['/K'].get_object();assert fig['/S']=='/Figure' and fig['/Alt']=='Red sample' and fig['/K']==0 and fig['/Pg'].get_object()==p
 with pymupdf.open(path) as d:
  assert len(d)==1 and len(d[0].get_images(full=True))==1
  pix=d[0].get_pixmap(alpha=False);i=(60*pix.width+60)*pix.n;assert pix.samples[i]>200 and pix.samples[i+1]<30 and pix.samples[i+2]<30
 return {'pages':1,'mcid':mcid,'property':'P0','figureAlt':'Red sample','imageCount':1,'sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'readers':['pymupdf','pypdf']}
def build(path,mcid=0):
 path.parent.mkdir(parents=True,exist_ok=True);w=pypdf.PdfWriter();p=w.add_blank_page(width=200,height=200);p[N('/StructParents')]=I(0)
 image=DecodedStreamObject();image.set_data(bytes([255,0,0])*4);image.update({N('/Type'):N('/XObject'),N('/Subtype'):N('/Image'),N('/Width'):I(2),N('/Height'):I(2),N('/ColorSpace'):N('/DeviceRGB'),N('/BitsPerComponent'):I(8)})
 p[N('/Resources')]=D({N('/Properties'):D({N('/P0'):D({N('/MCID'):I(mcid)})}),N('/XObject'):D({N('/Im0'):w._add_object(image)})})
 content=DecodedStreamObject();content.set_data(b'/Figure /P0 BDC q 80 0 0 80 20 100 cm /Im0 Do Q EMC');p[N('/Contents')]=w._add_object(content)
 figure=D({N('/Type'):N('/StructElem'),N('/S'):N('/Figure'),N('/Alt'):T('Red sample'),N('/K'):I(0),N('/Pg'):p.indirect_reference});figref=w._add_object(figure);root=D({N('/Type'):N('/StructTreeRoot'),N('/K'):figref});rootref=w._add_object(root);figure[N('/P')]=rootref
 w._root_object[N('/StructTreeRoot')]=rootref;w._root_object[N('/MarkInfo')]=D({N('/Marked'):B(True)});w._root_object[N('/Lang')]=T('en');w.add_metadata({'/Title':'Named figure'})
 with path.open('wb') as f:w.write(f)
 return verify(path,mcid)
if __name__=='__main__':
 p=pathlib.Path(sys.argv[2]);print(json.dumps(build(p,int(sys.argv[3])) if sys.argv[1]=='fixture' else verify(p,int(sys.argv[3]))))
