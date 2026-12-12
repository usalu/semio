import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="qy",outStage="qz"]=process.argv.slice(2);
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
const layout="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️wall-layout/";
const main=layout+"🦀️.rs", joins=layout+"🔗️joins/🦀️.rs";
const current=(path:string)=>Buffer.from(upstream.get(path)!).toString("utf8");
const once=(text:string,before:string,after:string)=>{
 if(text.split(before).length!==2)throw Error("unexpected anchor: "+before.slice(0,100));
 return text.replace(before,after);
};
let m=current(main);
const rowAnchor="/// 🎫️ Builds the wall-band rows";
m=once(m,rowAnchor,`#[derive(Clone, Copy)]
struct BandRow {
    band: Band,
    bounds: [f64; 4],
    thickness: f64,
}

impl semio_framework_value::retirement::RetireOwned for BandRow {
    type RetirementCursor = semio_framework_value::retirement::Leaf<Self>;
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::leaf(self) }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { std::mem::size_of::<Self>() }
}

`+rowAnchor);
if(m.split("(Band, [f64; 4])").length!==5)throw Error("band row shape changed");
m=m.replaceAll("(Band, [f64; 4])","BandRow");
m=once(m,"self.pending = Some(Some((Band { axis, left, right, start_join: wall.start_join, end_join: wall.end_join }, bounds)));","self.pending = Some(Some(BandRow { band: Band { axis, left, right, start_join: wall.start_join, end_join: wall.end_join }, bounds, thickness: distance.thickness }));");

if(m.split("entry.as_ref().map(|(band, _)| *band)").length!==2)throw Error("along-wall band read changed");
m=m.replace("entry.as_ref().map(|(band, _)| *band)","entry.as_ref().map(|row| row.band)");
m=once(m,"let (a_band, a_box) = a;\n    let (b_band, b_box) = b;","let BandRow { band: a_band, bounds: a_box, .. } = a;\n    let BandRow { band: b_band, bounds: b_box, .. } = b;");
m=once(m,"let (own, _) = bands.values.get(target).and_then(Option::as_ref).ok_or_else(|| ValueError::invariant(\"original contact target band is missing\"))?;","let own = &bands.values.get(target).and_then(Option::as_ref).ok_or_else(|| ValueError::invariant(\"original contact target band is missing\"))?.band;");
m=once(m,"let (other, _) = bands.values.get(self.row).and_then(Option::as_ref).ok_or_else(|| ValueError::invariant(\"original contact candidate band is missing\"))?;","let other = &bands.values.get(self.row).and_then(Option::as_ref).ok_or_else(|| ValueError::invariant(\"original contact candidate band is missing\"))?.band;");
if(m.split("row.as_ref().map(|(band, _)| *band)").length!==3)throw Error("wall band reads changed");
m=m.replaceAll("row.as_ref().map(|(band, _)| *band)","row.as_ref().map(|row| row.band)");
const shapeAt="/// 🧱️ The plan bands of the walls of one storey";
let shape=readFileSync(join(import.meta.dir,"ifc-original-wall-shape.rs.in"),"utf8");
shape=once(shape,"            let Some(plan) = trims.plan(read) else { return Ok(false); };","            let plan = trims.plan(read).ok_or_else(|| ValueError::invariant(\"original wall shape plan is unavailable\"))?;\n            if contacts.members.get(target).is_none() { return Err(ValueError::invariant(\"original wall endpoint rows have retired\").into()); }");
m=once(m,shapeAt,shape+shapeAt);
const testPath=rows.map(row=>row.path).find(path=>current(path).includes("published crossing row"));
if(!testPath)throw Error("issued House test changed");
let tests=current(testPath);
const closeFrom=tests.indexOf("                for _ in 0..(1 << 18) {\n                    if trims.terminal_is_empty()");
const closeTo=tests.indexOf("                use semio_s_artifact_bim_model_wall_layout",closeFrom);
if(closeFrom<0||closeTo<=closeFrom)throw Error("trim fixture close changed");
const trimClose=tests.slice(closeFrom,closeTo);
tests=tests.slice(0,closeFrom)+tests.slice(closeTo);
const alongAt="                assert_eq!(along.get(&read, basement), Some(Default::default()));\n";
tests=once(tests,alongAt,alongAt+`                use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::OriginalWallShape;
                let mut shape = OriginalWallShape::default();
                for _ in 0..10_000 {
                    if caller.turn(grant, |cx| Ok(shape.step(&bands, &contacts, &trims, &along, &read, target, cx))).expect("original shape turn").expect("funded original shape") {
                        break;
                    }
                }
                let joined = shape.get(&read, target).expect("published shape").expect("nondegenerate wall");
                assert_eq!(joined.plan, Some(plan));
                assert_eq!(joined.length, 8.0);
                assert!((joined.thickness - 0.3).abs() < 1e-12);
                assert!(joined.has_joins);
                assert!(shape.get(&read, basement).is_none());
                for _ in 0..(1 << 18) {
                    if shape.terminal_is_empty() { break; }
                    caller.retirement_turn(grant, |cx| Ok(shape.close_step(cx))).expect("shape close turn").expect("funded shape retirement");
                }
                assert!(shape.terminal_is_empty());
`);
tests=once(tests,"                assert!(along.get(&read, spur).is_none());\n","                assert!(along.get(&read, spur).is_none());\n"+trimClose);
const changed=new Map([[main,m],[testPath,tests]]);
function section(path:string,old:string,output:string):string {
 if(!old.endsWith("\n")||!output.endsWith("\n"))throw Error("line ending changed");
 const a=old.slice(0,-1).split("\n"), b=output.slice(0,-1).split("\n");
 const header=["diff --git a/"+path+" b/"+path,"--- a/"+path,"+++ b/"+path,"@@ -1,"+a.length+" +1,"+b.length+" @@"].join("\n")+"\n";
 return header+a.map(line=>"-"+line+"\n").join("")+b.map(line=>"+"+line+"\n").join("");
}
const retained=patch.split(/(?=^diff --git )/mu).filter(part=>![...changed.keys()].some(path=>part.startsWith("diff --git a/"+path+" b/"+path+"\n"))).join("");
const nextPatch=retained+[...changed].map(([path,data])=>section(path,Buffer.from(before.get(path)!).toString("utf8"),data)).join("");
const verified=applyToolingPatchImagesV1(before,nextPatch);
const files=rows.map(row=>{
 const post=sha(verified.get(row.path)!);
 if(post!==(changed.has(row.path)?sha(changed.get(row.path)!):row.post))throw Error("unrelated image changed: "+row.path);
 return {...row,post};
});
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed: "+input.path);
mkdirSync(out);
writeFileSync(join(out,"input.patch"),nextPatch);
writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(nextPatch),files},null,2)+"\n");
console.log(JSON.stringify({files:files.length,patchSha256:sha(nextPatch),inputs:desc.inputs?.length??0}));
