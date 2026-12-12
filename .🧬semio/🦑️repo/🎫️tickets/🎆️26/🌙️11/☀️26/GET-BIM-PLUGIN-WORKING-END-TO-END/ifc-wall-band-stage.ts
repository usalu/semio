import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";

const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="pw",outStage="px"]=process.argv.slice(2);
if(!/^[a-z0-9]{2}$/.test(baseStage)||!/^[a-z0-9]{2}$/.test(outStage))throw Error("stage name changed");
const from=join(gen,baseStage), out=join(gen,outStage);
if(existsSync(out))throw Error("candidate already exists");
const sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
type Row={path:string;pre:string;post:string};
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8"));
const patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("upstream patch changed");
const rows:Row[]=desc.files;
const before=new Map<string,Uint8Array>(rows.map(row=>{
 const data=readFileSync(resolve(root,row.path));
 if(sha(data)!==row.pre)throw Error("preimage changed: "+row.path);
 return [row.path,data];
}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const upstream=applyToolingPatchImagesV1(before,patch);
for(const row of rows)if(sha(upstream.get(row.path)!)!==row.post)throw Error("upstream image changed: "+row.path);
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️wall-layout/";
const layout=base+"🦀️.rs", test=base+"🧪️tests/🔬️unit/🦀️.rs";
const original=new Map([layout,test].map(path=>[path,readFileSync(resolve(root,path),"utf8")]));
const current=(path:string)=>upstream.has(path)?Buffer.from(upstream.get(path)!).toString("utf8"):original.get(path)!;
const splice=(text:string,old:string,newText:string)=>{
 if(text.split(old).length!==2)throw Error("anchor changed: "+old.slice(0,100));
 return text.replace(old,newText);
};

let rust=current(layout);
const start=rust.indexOf("fn core_centre("), end=rust.indexOf("fn face_curve(");
if(start<0||end<=start||!rust.slice(start,end).includes("pub fn storey_bands("))throw Error("wall geometry anchors changed");
const bounds=rust.slice(start,end);
const stock=bounds.slice(bounds.indexOf("/// 🧱️ The plan bands"));
const offsets=[
 "fn layers_of<'a>(snapshot: &'a ModelSnapshot, wall: &Wall) -> &'a [Layer] {",
 "    snapshot.wall_types.get(&wall.wall_type).map_or(&[], |kind| kind.layers.as_slice())",
 "}",
 "",
 "struct FaceDistances {",
 "    thickness: f64,",
 "    core: Option<(f64, f64)>,",
 "    structure: Option<(f64, f64)>,",
 "}",
 "",
 "impl FaceDistances {",
 "    fn new() -> Self {",
 "        Self { thickness: -0.0, core: None, structure: None }",
 "    }",
 "",
 "    fn push(&mut self, thickness: f64, function: LayerFunction) {",
 "        let start = self.thickness;",
 "        self.thickness += thickness;",
 "        let span = match function {",
 "            LayerFunction::Core => &mut self.core,",
 "            LayerFunction::Structure => &mut self.structure,",
 "            _ => return,",
 "        };",
 "        *span = Some((span.map_or(start, |(first, _)| first), self.thickness));",
 "    }",
 "",
 "    fn distances(&self, location: LocationLine) -> (f64, f64) {",
 "        let left = match location {",
 "            LocationLine::Center => self.thickness / 2.0,",
 "            LocationLine::Interior => 0.0,",
 "            LocationLine::Exterior => self.thickness,",
 "            LocationLine::CoreCenter => self.core.or(self.structure).map_or(self.thickness / 2.0, |(start, end)| (start + end) / 2.0),",
 "        };",
 "        (left, self.thickness - left)",
 "    }",
 "}",
 "",
 "fn face_distances(layers: &[Layer], location: LocationLine) -> (f64, f64) {",
 "    let mut distances = FaceDistances::new();",
 "    for layer in layers {",
 "        distances.push(layer.thickness, layer.function);",
 "    }",
 "    distances.distances(location)",
 "}",
 "",
 "/// ↔️ The face distances of a wall from its location line and the layers of its type.",
 "pub fn offsets_of(snapshot: &ModelSnapshot, wall: &Wall) -> Offsets {",
 "    let layers = layers_of(snapshot, wall);",
 "    let (left, right) = face_distances(layers, wall.location);",
 "    let mut cumulative = 0.0;",
 "    let interfaces = std::iter::once(left).chain(layers.iter().map(|layer| {",
 "        cumulative += layer.thickness;",
 "        left - cumulative",
 "    }));",
 "    Offsets { left, right, layers: interfaces.collect() }",
 "}",
 "",
 "/// 🧱️ The plan band of one wall, or no band when its axis has no length.",
 "pub fn band_of(snapshot: &ModelSnapshot, wall: &Wall) -> Option<Band> {",
 "    let axis = seg(&wall.axis);",
 "    if axis.length() > JOIN_TOLERANCE {",
 "        let (left, right) = face_distances(layers_of(snapshot, wall), wall.location);",
 "        Some(Band { axis, left, right, start_join: wall.start_join, end_join: wall.end_join })",
 "    } else {",
 "        None",
 "    }",
 "}",
 "",
 ""].join("\n");
rust=rust.slice(0,start)+offsets+stock+rust.slice(end);
const oldImport=rust.split("\n").find(line=>line.includes("schema::snapshot::values::{")&&line.includes("LocationLine"));
if(!oldImport||oldImport.includes("LayerFunction"))throw Error("wall values import changed");
rust=splice(rust,oldImport,oldImport.replace("::{","::{Layer, LayerFunction, "));

let tests=current(test);
const anchor="        let offsets = offsets_of(&snapshot, wall);\n        let expected = band_loop";
const useBand="        let offsets = offsets_of(&snapshot, wall);\n        let scalar = band_of(&snapshot, wall).expect(\"wall band\");\n        assert_eq!((scalar.left.to_bits(), scalar.right.to_bits()), (offsets.left.to_bits(), offsets.right.to_bits()), \"{id}\");\n        let expected = band_loop";
tests=splice(tests,anchor,useBand);
const wallImport=tests.split("\n").find(line=>line.includes("wall_layout::{")&&line.includes("offsets_of"));
if(!wallImport)throw Error("test wall import changed");
if(!wallImport.includes("band_of"))tests=splice(tests,wallImport,wallImport.replace("::{","::{band_of, "));

const changed=new Map([[layout,rust],[test,tests]]);
function section(path:string,old:string,output:string):string {
 if(!old.endsWith("\n")||!output.endsWith("\n"))throw Error("line ending changed");
 const a=old.slice(0,-1).split("\n"), b=output.slice(0,-1).split("\n");
 const header=["diff --git a/"+path+" b/"+path,"--- a/"+path,"+++ b/"+path,"@@ -1,"+a.length+" +1,"+b.length+" @@"].join("\n")+"\n";
 return header+a.map(line=>"-"+line+"\n").join("")+b.map(line=>"+"+line+"\n").join("");
}
const retained=patch.split(/(?=^diff --git )/mu).filter(part=>![...changed.keys()].some(path=>part.startsWith("diff --git a/"+path+" b/"+path+"\n"))).join("");
const nextPatch=retained+[...changed].map(([path,data])=>section(path,original.get(path)!,data)).join("");
for(const [path,data] of original)before.set(path,Buffer.from(data));
const verified=applyToolingPatchImagesV1(before,nextPatch);
for(const row of rows)if(!changed.has(row.path)&&sha(verified.get(row.path)!)!==row.post)throw Error("unrelated image changed: "+row.path);
const files=rows.filter(row=>!changed.has(row.path)).concat([...changed].map(([path,data])=>{
 if(sha(verified.get(path)!)!==sha(data))throw Error("wall patch mismatch: "+path);
 return {path,pre:sha(original.get(path)!),post:sha(data)};
}));
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed: "+input.path);
mkdirSync(out);
writeFileSync(join(out,"input.patch"),nextPatch);
writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(nextPatch),files},null,2)+"\n");
console.log(JSON.stringify({files:files.length,patchSha256:sha(nextPatch),inputs:desc.inputs?.length??0}));
