import hashlib, json, pathlib, sys, xml.etree.ElementTree as ET, zipfile
import pymupdf

V=json.loads(pathlib.Path(__file__).with_name('svg-paced-vectors.json').read_text())
RGB={'red':(255,0,0),'blue':(0,0,255)}
def raster(data,width,height,regions,top=0):
 root=ET.fromstring(data);assert root.tag=='{http://www.w3.org/2000/svg}svg'
 def numeric(name): return float(root.attrib[name].removesuffix('pt').removesuffix('px'))
 assert numeric('width')==width and numeric('height')==height
 view=[float(x) for x in root.attrib['viewBox'].replace(',',' ').split()];assert view==[0,top,width,height]
 with pymupdf.open(stream=data,filetype='svg') as doc:
  pix=doc[0].get_pixmap(alpha=False);assert (pix.width,pix.height)==(width,height)
  for i,name in enumerate(regions):
   x=width//2;y=(40 if len(regions)==1 else V['stack']['tops'][i]+40);at=y*pix.stride+x*pix.n;got=tuple(pix.samples[at:at+3]);assert all(abs(a-b)<=5 for a,b in zip(got,RGB[name])),(name,got)
 return hashlib.sha256(data).hexdigest()
def stack(path):
 row=V['stack'];return {'name':path.name,'bytes':path.stat().st_size,'sha256':raster(path.read_bytes(),row['width'],row['height'],row['regions'])}
def picks(path):
 row=V['picks'];out=[]
 with zipfile.ZipFile(path) as z:
  entries=z.infolist();assert [e.filename for e in entries]==row['names'];assert len(set(e.filename for e in entries))==len(entries)
  for e,colour,top in zip(entries,row['regions'],row['viewTops'],strict=True):out.append(raster(z.read(e),V['width'],V['pageHeight'],[colour],top))
 assert out[0]==out[2] and out[0]!=out[1]
 return {'names':row['names'],'entriesSha256':out,'bytes':path.stat().st_size,'sha256':hashlib.sha256(path.read_bytes()).hexdigest()}
def page(path,index):
 data=path.read_bytes();return {'bytes':len(data),'sha256':raster(data,100,80,[['red','blue'][index]],[0,96][index]),'index':index}
def fixture(path):
 doc=pymupdf.open()
 for colour in ((1,0,0),(0,0,1)):
  page=doc.new_page(width=100,height=80);page.draw_rect(pymupdf.Rect(0,0,100,80),color=colour,fill=colour)
 doc.save(path);doc.close()
 return {'pages':2,'bytes':path.stat().st_size,'sha256':hashlib.sha256(path.read_bytes()).hexdigest()}
if __name__=='__main__':
 mode,path=sys.argv[1:];print(json.dumps(({'stack':stack,'picks':picks,'fixture':fixture}[mode](pathlib.Path(path)) if mode in ('stack','picks','fixture') else page(pathlib.Path(path),int(mode[-1])))))
