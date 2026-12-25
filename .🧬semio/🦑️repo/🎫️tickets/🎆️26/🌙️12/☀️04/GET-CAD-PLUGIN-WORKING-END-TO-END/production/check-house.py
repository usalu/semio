"""🏠️ Reads the hand-written house example with an independent reader of the record text, validates it against the CAD snapshot schema with `jsonschema` and renders its bundled scene (the PARTS table of the Rust genesis) in an isometric z-buffer. Usage: <repository python> check-house.py [image]"""
import json,math,re,sys
from pathlib import Path
import jsonschema,numpy,referencing,referencing.jsonschema
from PIL import Image,ImageDraw

ROOT=Path(__file__).resolve()
while not (ROOT/"Cargo.toml").exists(): ROOT=ROOT.parent
SUBSET=ROOT/"✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any"
TEXT=(SUBSET/"📚️examples/🏠️house/🖼️assets/🗣️.dsl.semio").read_text(encoding="utf-8")
TOKEN=re.compile(r'\s*("(?:[^"\\]|\\.)*"|[\[\]{}=]|[^\s\[\]{}="]+)')

def camel(name): return re.sub(r"[-_](\w)",lambda match:match[1].upper(),name)

class Reader:
    def __init__(self,text): self.tokens,self.at=TOKEN.findall(text),0
    def peek(self,offset=0): return self.tokens[self.at+offset] if self.at+offset<len(self.tokens) else None
    def take(self,expected=None):
        token=self.peek();self.at+=1
        if expected is not None: assert token==expected,f"token {self.at}: {token!r}, expected {expected!r}"
        return token
    def members(self,stop):
        record={}
        while self.peek() not in (stop,None):
            key=self.take();self.take("=")
            record[key]=self.value(key)
        return record
    def value(self,key):
        token=self.peek()
        if token=="[":
            self.take();rows=[]
            while self.peek()!="]": rows.append(self.value(key))
            self.take("]");return rows
        if token=="{":
            self.take()
            if key=="references-by-model-definition-id":
                table={}
                while self.peek()!="}": name=self.take();self.take("=");table[name]=self.value("references")
                self.take("}");return table
            record=self.members("}");self.take("}");return record
        if self.peek(1)=="=" or key.endswith("-model") or key=="target":
            record={}
            names={"child_id","target"} if key.endswith("-model") else {"artifact-id","artifact-kind","standard","subset"}
            while self.peek() in names and self.peek(1)=="=":
                name=self.take();self.take("=");record[name]=self.value(name)
            return record
        self.take()
        if token.startswith('"'): return json.loads(token)
        if token in ("true","false"): return token=="true"
        if re.fullmatch(r"-?[\d.]+(,-?[\d.]+)+",token): return [float(part) for part in token.split(",")]
        if key in ("width-world","opacity","scale"): return float(token)
        return token

def child(record):
    target=record["target"]
    return {"childId":record["child_id"],"target":{"artifactId":target["artifact-id"],"dialect":{"artifactKind":target["artifact-kind"],"standard":target["standard"],"subset":target["subset"]}}}

reader=Reader(TEXT.split("\n",1)[1]);raw=reader.members(None)
assert reader.peek() is None,"trailing text"
document={}
for key,value in raw.items():
    if key.endswith("-model"): value=child(value)
    elif key=="references-by-model-definition-id": value={name:[{camel(member):held for member,held in row.items()} for row in rows] for name,rows in value.items()}
    elif isinstance(value,list): value=[{camel(member):held for member,held in row.items()} for row in value]
    document[camel(key)]=value
schema=json.loads((SUBSET/"🧬️schema/📸️snapshot/🔣️.json").read_text(encoding="utf-8"))
published={}
for folder,folders,files in (row for root in ("🧰️framework/🔨️modules","✏️s/🔌️plugins/📐️cad","✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio") for row in __import__("os").walk(ROOT/root)):
    folders[:]=[name for name in folders if name not in("node_modules","target","🗑️generated")]
    if "🔣️.json" in files and "🧬️schema" in folder and "🧫️fixtures" not in folder:
        held=json.loads((Path(folder)/"🔣️.json").read_text(encoding="utf-8"))
        if "$id" in held: published[held["$id"]]=held
registry=referencing.Registry(retrieve=lambda uri:referencing.Resource.from_contents(published[uri],default_specification=referencing.jsonschema.DRAFT202012))
errors=sorted(jsonschema.validators.validator_for(schema)(schema,registry=registry).iter_errors(document),key=str)
for error in errors: print("SCHEMA",list(error.absolute_path),error.message[:200])
print(f"members {sorted(document)}; layers {len(document['layers'])}; schema errors {len(errors)}")

SOURCE=(SUBSET/"🚪️io/🗺️geometry-import/🏠️house/🦀️.rs").read_text(encoding="utf-8")
kinds={name:(typology,layer) for name,typology,layer in re.findall(r'const (\w+): \(&str, &str\) = \("([^"]+)", "([^"]+)"\);',SOURCE)}
number=r"\[([^\]]+)\]"
parts=[(*kinds[name],[float(v) for v in origin.split(",")],[float(v) for v in extent.split(",")]) for name,origin,extent in re.findall(rf"\((\w+), {number}, {number}\),",SOURCE)]
colors={layer["id"]:tuple(int(layer["color"][at:at+2],16) for at in (1,3,5)) for layer in document["layers"]}
assert all(layer in colors for _,layer,_,_ in parts),"a part sits on an undeclared layer"
print(f"parts {len(parts)}")

def triangles(typology,origin,extent):
    x,y,z=origin;w,d,h=extent
    if typology.endswith("column"):
        ring=[(x+w/2*math.cos(a),y+w/2*math.sin(a)) for a in (2*math.pi*i/24 for i in range(24))]
        for (ax,ay),(bx,by) in zip(ring,ring[1:]+ring[:1]):
            yield [(ax,ay,z),(bx,by,z),(bx,by,z+h)];yield [(ax,ay,z),(bx,by,z+h),(ax,ay,z+h)];yield [(x,y,z+h),(ax,ay,z+h),(bx,by,z+h)]
        return
    p=lambda i,j,k:(x+w*i,y+d*j,z+h*k)
    for quad in ([(0,0,0),(0,1,0),(1,1,0),(1,0,0)],[(0,0,1),(1,0,1),(1,1,1),(0,1,1)],[(0,0,0),(1,0,0),(1,0,1),(0,0,1)],[(1,0,0),(1,1,0),(1,1,1),(1,0,1)],[(1,1,0),(0,1,0),(0,1,1),(1,1,1)],[(0,1,0),(0,0,0),(0,0,1),(0,1,1)]):
        a,b,c,e=(p(*corner) for corner in quad);yield [a,b,c];yield [a,c,e]

def render(shown,azimuth,elevation,title,size=(800,600)):
    a,e=math.radians(azimuth),math.radians(elevation)
    right=numpy.array([math.cos(a),math.sin(a),0.0]);up=numpy.array([-math.sin(a)*math.sin(e),math.cos(a)*math.sin(e),math.cos(e)]);view=numpy.cross(right,up)
    centre=numpy.array([3.0,1.5,1.2]);scale=80.0
    image=numpy.full((size[1],size[0],3),245,dtype=numpy.uint8);depth=numpy.full((size[1],size[0]),-1e9)
    for typology,layer,origin,extent in shown:
        for corners in triangles(typology,origin,extent):
            world=numpy.array(corners)-centre;normal=numpy.cross(world[1]-world[0],world[2]-world[0]);normal/=numpy.linalg.norm(normal) or 1
            light=0.55+0.45*abs(float(normal@numpy.array([0.35,-0.6,0.72])))
            screen=numpy.stack([size[0]/2+scale*(world@right),size[1]/2-scale*(world@up)],axis=1);near=world@view
            lo=numpy.maximum(numpy.floor(screen.min(0)).astype(int),0);hi=numpy.minimum(numpy.ceil(screen.max(0)).astype(int),[size[0]-1,size[1]-1])
            if (hi<lo).any(): continue
            gx,gy=numpy.meshgrid(numpy.arange(lo[0],hi[0]+1),numpy.arange(lo[1],hi[1]+1))
            (x0,y0),(x1,y1),(x2,y2)=screen;area=(y1-y2)*(x0-x2)+(x2-x1)*(y0-y2)
            if abs(area)<1e-9: continue
            u=((y1-y2)*(gx-x2)+(x2-x1)*(gy-y2))/area;v=((y2-y0)*(gx-x2)+(x0-x2)*(gy-y2))/area;w=1-u-v
            inside=(u>=-1e-6)&(v>=-1e-6)&(w>=-1e-6);z=u*near[0]+v*near[1]+w*near[2]
            hit=inside&(z>depth[gy,gx]);depth[gy[hit],gx[hit]]=z[hit];image[gy[hit],gx[hit]]=numpy.clip(numpy.array(colors[layer])*light,0,255)
    edges=numpy.zeros(depth.shape,dtype=bool)
    for axis in (0,1): edges|=numpy.abs(depth-2*numpy.roll(depth,1,axis)+numpy.roll(depth,-1,axis)*0+numpy.roll(depth,2,axis))>0.06
    image[edges]=(60,60,60)
    picture=Image.fromarray(image);ImageDraw.Draw(picture).text((10,10),title,fill=(0,0,0));return picture

if len(sys.argv)>1:
    sheet=Image.new("RGB",(1600,1200),(255,255,255))
    sheet.paste(render(parts,30,30,"isometric"),(0,0));sheet.paste(render([p for p in parts if p[1]!="layer-roof"],30,45,"roof hidden"),(800,0))
    sheet.paste(render(parts,0,0,"front"),(0,600));sheet.paste(render(parts,90,0,"right side"),(800,600))
    sheet.save(sys.argv[1]);print("rendered",sys.argv[1])
sys.exit(1 if errors else 0)
