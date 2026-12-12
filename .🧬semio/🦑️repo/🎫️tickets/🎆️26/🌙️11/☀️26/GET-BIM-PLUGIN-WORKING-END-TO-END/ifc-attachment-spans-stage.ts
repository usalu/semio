import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="rc",outStage="rd"]=process.argv.slice(2);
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
const attachment=layout+"🧲️attach/🦀️.rs", attachmentTest=layout+"🧲️attach/🧪️tests/🔬️unit/🦀️.rs";
for(const path of [attachment,attachmentTest]){
 if(before.has(path))throw Error("duplicate attachment stage path");
 const bytes=readFileSync(resolve(root,path));
 before.set(path,bytes);
 rows.push({path,pre:sha(bytes),post:sha(bytes)});
}
let owner=Buffer.from(before.get(attachment)!).toString("utf8"), tests=Buffer.from(before.get(attachmentTest)!).toString("utf8");
const insideAt=owner.indexOf("fn inside("),coversAt=owner.indexOf("fn covers(",insideAt);
if(insideAt<0||coversAt<=insideAt)throw Error("coverage anchors changed");
owner=owner.slice(0,insideAt)+owner.slice(coversAt);
owner=once(owner,"    inside(&piece.outline, p) && !piece.holes.iter().any(|hole| within_hole(hole, p))",`    ring_cover(&piece.outline, p).0 && !piece.holes.iter().any(|hole| ring_cover(hole, p) == (true, false))`);
const lineAt=owner.indexOf("fn polyline("), sampledAt=owner.indexOf("/// 📈️ The heights of a surface",lineAt);
if(lineAt<0||sampledAt<=lineAt)throw Error("axis chord anchors changed");
owner=owner.slice(0,lineAt)+readFileSync(join(import.meta.dir,"ifc-attachment-spans.rs.in"),"utf8")+owner.slice(sampledAt);
owner=once(owner,"    let line = polyline(axis, length);","    let line = AxisChords::new(axis, length);");
owner=once(owner,`    for pair in line.windows(2) {
        let ((s0, p), (s1, q)) = (pair[0], pair[1]);`,`    for chord in 0..line.len() - 1 {
        let (s0, p) = line.point(chord).expect("axis chord start");
        let (s1, q) = line.point(chord + 1).expect("axis chord end");`);
tests=tests.trimEnd()+`

#[test]
fn streamed_surface_spans_preserve_hole_limits_and_top_lift() {
    use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::attach::{sample, AttachSurface, AttachmentSpanStep, AttachmentSpans, Piece};
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Point2;
    let rectangle = |a,b| vec![Point::new(a,-1.0),Point::new(b,-1.0),Point::new(b,1.0),Point::new(a,1.0)];
    let surface = AttachSurface { found: true, thickness: 0.5, reference: 2.0, pieces: vec![Piece {
        outline: rectangle(1.0,9.0), holes: vec![rectangle(4.0,6.0)], under: ZPlane { a: 0.25, b: 0.0, c: 2.0 },
    }] };
    let axis = Axis::Line { start: Point2 { x: 0.0, y: 0.0 }, end: Point2 { x: 10.0, y: 0.0 } };
    let mut spans = AttachmentSpans::new(&axis, 10.0, &surface, true);
    let mut found = Vec::new();
    let mut finished = false;
    for _ in 0..512 {
        match spans.step() {
            AttachmentSpanStep::Pending => {}
            AttachmentSpanStep::Covered { start, end } => found.push((start,end)),
            AttachmentSpanStep::Complete => { finished = true; break; }
        }
    }
    assert!(finished);
    assert_eq!(found, [
        (ElevationPoint { s: 1.0, z: 2.75 },ElevationPoint { s: 4.0, z: 3.5 }),
        (ElevationPoint { s: 6.0, z: 4.0 },ElevationPoint { s: 9.0, z: 4.75 }),
    ]);
    let raw = std::iter::once(ElevationPoint { s: 0.0, z: found[0].0.z })
        .chain(found.iter().flat_map(|&(a,b)| [a,b]))
        .chain(std::iter::once(ElevationPoint { s: 10.0, z: found[1].1.z })).collect();
    let warm = sample(&axis,10.0,&surface,true);
    assert_eq!(simplified(raw),warm.points);
    assert_eq!(warm.covered,0.6);
}
`;
const changed=new Map([[attachment,owner],[attachmentTest,tests]]);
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
