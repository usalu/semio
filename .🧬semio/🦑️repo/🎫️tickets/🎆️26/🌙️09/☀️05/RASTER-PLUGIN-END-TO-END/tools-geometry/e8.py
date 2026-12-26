import sys,re,json;sys.path.insert(0,"/private/tmp/claude-501/s/410251243752/scratchpad")
from edit import edit
t="🪶️sqlite/📸️snapshot/🧪️tests/"
r=t+"🦀️.rs"
edit(r,
 ("use semio_s_artifact_raster_raster_model::{RasterLayerMask,","use semio_s_artifact_raster_raster_model::{RasterCanvas, RasterGuide, RasterGuideAxis, RasterLayerMask,"),
 ('s.id=f["id"].as_str().unwrap().into();s.title=Some(String::new());','s.id=f["id"].as_str().unwrap().into();s.title=Some(String::new());let c=&f["canvas"];s.canvas=RasterCanvas{x:c["x"].as_f64().unwrap(),y:c["y"].as_f64().unwrap(),width:u32::try_from(c["width"].as_u64().unwrap()).unwrap(),height:u32::try_from(c["height"].as_u64().unwrap()).unwrap()};s.guides=f["guides"].as_array().unwrap().iter().map(|g|RasterGuide{axis:if g["axis"]=="vertical"{RasterGuideAxis::Vertical}else{RasterGuideAxis::Horizontal},position:g["position"].as_f64().unwrap()}).collect();'),
 ("row.integer(9).unwrap()","row.integer(10).unwrap()"),
 ("parameter:new Map(),value:","parameter:new Map(),guide:new Map(),value:"),
 (" deepStrictEqual(rows.raster_document.length,1);const document=rows.raster_document[0];assign('document',document.id,'document');\n",
  " deepStrictEqual(rows.raster_document.length,1);const document=rows.raster_document[0];assign('document',document.id,'document');\n deepStrictEqual(rows.raster_canvas.length,1);for(const field of ['x','y'])assign('scalar64',rows.raster_canvas[0][field],'canvas/'+field);\n for(const row of ordered(rows.raster_guide,'document',document.id)){assign('guide',row.id,'guide/'+row.ordinal);assign('scalar64',row.position,'guide/'+row.ordinal+'/position');}\n"),
 ("const tableIdentity={raster_document:'document',","const tableIdentity={raster_document:'document',raster_canvas:'document',raster_guide:'guide',"),
 ("['x','y','a','b','c','d'].includes(column))return resolve('scalar64',value);","['x','y','a','b','c','d'].includes(column))return resolve('scalar64',value);if((table==='raster_canvas'&&(column==='x'||column==='y'))||column==='position')return resolve('scalar64',value);"),
 ("['visible','locked','enabled',","['visible','locked','clipping','enabled',"))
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
open(p,"w",encoding="utf-8").write(json.dumps(d,indent=2,ensure_ascii=False)+("\n" if raw.endswith("\n") else ""))
