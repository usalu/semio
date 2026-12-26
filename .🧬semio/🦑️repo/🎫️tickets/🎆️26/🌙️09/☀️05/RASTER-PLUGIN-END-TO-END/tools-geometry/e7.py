import sys,re,json;sys.path.insert(0,"/private/tmp/claude-501/s/410251243752/scratchpad")
from edit import edit
q="🪶️sqlite/📸️snapshot/🟦️.ts"
edit(q,
 ("rasterRasterArtifactGuardMember,type RasterLayerNode,","rasterRasterArtifactGuardMember,RASTER_GUIDE_AXES,type RasterGuide,type RasterLayerNode,"),
 ("s.title===undefined?null:text(s.title)],1n);\n","s.title===undefined?null:text(s.title)],1n);\n await put('canvas',[await scalar64(s.canvas.x),await scalar64(s.canvas.y),u32(s.canvas.width),u32(s.canvas.height)],1n);\n const guides=s.guides??[];p.checkRowsAdditional(guides.length);for(let i=0;i<guides.length;i++)await put('guide',[1n,BigInt(i),text(guides[i]!.axis),await scalar64(guides[i]!.position)]);\n"),
 ("bool(v.visible),bool(v.locked),await","bool(v.visible),bool(v.locked),bool(v.clipping??false),await"),
 ("const names=['document',","const names=['document','canvas','guide',"),
 ("widths=[4,4,4,9,11,","widths=[4,5,5,4,4,9,12,"),
 ("layers:[],assets:{}};if(document.values[3]!==null)s.title=string(document,3);\n","canvas:await canvas(),layers:[],assets:{}};if(document.values[3]!==null)s.title=string(document,3);\n const guides:RasterGuide[]=[];for(const row of await list('guide',1n,1,2))guides.push({axis:rasterRasterArtifactGuardMember(string(row,3),\"$.guides.axis\",RASTER_GUIDE_AXES),position:real(row,4)});if(guides.length)s.guides=guides;\n"),
 (" const document=take('document',1n),"," const canvas=async()=>{const row=take('canvas',1n);return{x:real(row,1),y:real(row,2),width:unsigned(row,3),height:unsigned(row,4)};};\n const document=take('document',1n),"),
 ("integer(row,9)),1,[{index:1,width:32}])","integer(row,10)),1,[{index:1,width:32}])"),
 ("locked:boolean(row,8),opacity,","locked:boolean(row,8),...(boolean(row,9)?{clipping:true}:{}),opacity,"),
 ("string(row,10),\"$.blendMode\"","string(row,11),\"$.blendMode\""))
edit("📝️text/📸️snapshot/🟦️.ts",
 ("visible: node.visible, locked: node.locked, opacity","visible: node.visible, locked: node.locked, ...(node.clipping ? { clipping: true } : {}), opacity"))
edit("📝️text/📸️snapshot/🅰️.g4",
 ("     | 'layers' '=' '[' TEXT* ']'\n","     | 'canvas' '{' canvasField* '}'\n     | 'guides' '=' '[' guideRow* ']'\n     | 'layers' '=' '[' TEXT* ']'\n"),
 ("assetRow: assetField+ ;","canvasField: ('x' | 'y' | 'width' | 'height') '=' VALUE ;\nguideRow: '{' 'axis' '=' TEXT 'position' '=' VALUE '}' ;\nassetRow: assetField+ ;"))
edit("📝️text/📸️snapshot/🔤️.ebnf",
 ("      | 'layers', '=', '[', { text }, ']'\n","      | 'canvas', '{', { canvas field }, '}'\n      | 'guides', '=', '[', { guide row }, ']'\n      | 'layers', '=', '[', { text }, ']'\n"),
 ("asset row = asset field, { asset field } ;","canvas field = ( 'x' | 'y' | 'width' | 'height' ), '=', value ;\nguide row = '{', 'axis', '=', text, 'position', '=', value, '}' ;\nasset row = asset field, { asset field } ;"))
# sqlite fixtures and tests
t="🪶️sqlite/📸️snapshot/🧪️tests/"
edit(t+"🧫️fixtures/🔣️.json",(' "transform":{"x":1,',' "canvas":{"x":-3,"y":7,"width":640,"height":480},\n "guides":[{"axis":"vertical","position":12.5},{"axis":"horizontal","position":-8}],\n "transform":{"x":1,'))
edit(t+"🟦️.ts",
 ('import {parseRasterTransform} from','import {parseRasterTransform,parseRasterCanvas,parseRasterGuide} from'),
 ('locked:true,opacity:binary32(0.5)','locked:true,clipping:true,opacity:binary32(0.5)'),
 ('title:fixture.title,layers:[','title:fixture.title,canvas:parseRasterCanvas({...fixture.canvas,x:binary64(fixture.canvas.x),y:binary64(fixture.canvas.y)}),guides:fixture.guides.map(guide=>parseRasterGuide({axis:guide.axis,position:binary64(guide.position)})),layers:['),
 ('toEqual({n:23});','toEqual({n:25});'))
r=t+"🦀️.rs"
s=open(r,encoding="utf-8").read()
assert s.count("locked:true,clipping:false,")==4
s=s.replace("locked:true,clipping:false,","locked:true,clipping:true,")
open(r,"w",encoding="utf-8").write(s)
edit(r,
 ('s.title=Some(String::new());','s.title=Some(String::new());let c=&f["canvas"];s.canvas=RasterCanvas{x:c["x"].as_f64().unwrap(),y:c["y"].as_f64().unwrap(),width:u32::try_from(c["width"].as_u64().unwrap()).unwrap(),height:u32::try_from(c["height"].as_u64().unwrap()).unwrap()};s.guides=f["guides"].as_array().unwrap().iter().map(|g|RasterGuide{axis:if g["axis"]=="vertical"{RasterGuideAxis::Vertical}else{RasterGuideAxis::Horizontal},position:g["position"].as_f64().unwrap()}).collect();'),
 ("row.integer(9).unwrap()","row.integer(10).unwrap()"),
 ("parameter:new Map(),value:","parameter:new Map(),guide:new Map(),value:"),
 (" deepStrictEqual(rows.raster_document.length,1);const document=rows.raster_document[0];assign('document',document.id,'document');\n",
  " deepStrictEqual(rows.raster_document.length,1);const document=rows.raster_document[0];assign('document',document.id,'document');\n deepStrictEqual(rows.raster_canvas.length,1);for(const field of ['x','y'])assign('scalar64',rows.raster_canvas[0][field],'canvas/'+field);\n for(const row of ordered(rows.raster_guide,'document',document.id)){assign('guide',row.id,'guide/'+row.ordinal);assign('scalar64',row.position,'guide/'+row.ordinal+'/position');}\n"),
 ("const tableIdentity={raster_document:'document',","const tableIdentity={raster_document:'document',raster_canvas:'document',raster_guide:'guide',"),
 ("['x','y','a','b','c','d'].includes(column))return resolve('scalar64',value);","['x','y','a','b','c','d'].includes(column))return resolve('scalar64',value);if((table==='raster_canvas'&&(column==='x'||column==='y'))||column==='position')return resolve('scalar64',value);"),
 ("['visible','locked','enabled',","['visible','locked','clipping','enabled',"))
m=re.search(r"use [^\n]*RasterTransform[^\n]*\n",open(r,encoding="utf-8").read())
print("USE",m and m.group(0))
# independent expectation
p=t+"🧫️fixtures/🔬️independent/🔣️.json"
raw=open(p,encoding="utf-8").read()
d=json.loads(raw); T=d["tables"]
import struct
def scalar(path,v): return [path,v,str(struct.unpack(">Q",struct.pack(">d",float(v)))[0]),"finite"]
new=[scalar("canvas/x",-3),scalar("canvas/y",7),scalar("guide/0/position",12.5),scalar("guide/1/position",-8)]
T["raster_scalar64"]["rows"]+=new; T["raster_scalar64"]["count"]+=4
T["raster_canvas"]={"columns":["id","x","y","width","height"],"rows":[["document","canvas/x","canvas/y","640","480"]],"count":1}
T["raster_guide"]={"columns":["id","document","ordinal","axis","position"],"rows":[["guide/0","document",0,"vertical","guide/0/position"],["guide/1","document",1,"horizontal","guide/1/position"]],"count":2}
L=T["raster_layer"]; i=L["columns"].index("locked")+1; L["columns"].insert(i,"clipping")
for row in L["rows"]: row.insert(i,1)
open(p+".new","w").write(raw[:200])
print(repr(raw[:300]))
json.dump(d,open(p,"w",encoding="utf-8"),ensure_ascii=True,indent=None if raw.count("\n")<5 else 2,separators=(",",":") if raw.count("\n")<5 else None)
import os; os.remove(p+".new")
