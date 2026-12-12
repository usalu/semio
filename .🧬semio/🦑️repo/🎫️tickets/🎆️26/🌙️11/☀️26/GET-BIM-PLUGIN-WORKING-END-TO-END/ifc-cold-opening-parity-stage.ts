import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"tm"), out=join(gen,"tp"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("qb changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("qb postimage changed: "+r.path);
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/", editor=base+"✏️editor/🎮️commands/📤️export-model/🦀️.rs", test=base+"✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs";
const once=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor "+a.slice(0,100));return s.replace(a,b)};
let a=Buffer.from(images.get(editor)!).toString("utf8"),b=Buffer.from(images.get(test)!).toString("utf8");
const ifc=base+"🚪️io/📤️export/🏗️ifc/🦀️.rs"; let c=Buffer.from(images.get(ifc)!).toString("utf8");
c=once(c,'self.stage() != Some("walls") || !model.openings.is_empty() || self.next_opening != 0','self.stage() != Some("walls") || self.next_opening != 0');
a=once(a,'    if !allow_walls && !model.walls.is_empty() { return Some("IFC export needs a completed render for walls."); }','    if !allow_walls && !model.walls.is_empty() { return Some("IFC export needs a completed render for walls."); }\n    if !allow_walls && !model.openings.is_empty() { return Some("IFC export needs a completed render for openings."); }\n    if model.walls.is_empty() && !model.openings.is_empty() { return Some("IFC export needs a completed render for openings without walls."); }');
a=once(a,'wall_sweeps => "wall sweeps", curtain_walls => "curtain walls", openings => "openings",','wall_sweeps => "wall sweeps", curtain_walls => "curtain walls",');
const start=b.indexOf('#[semio_framework_async_macros::async_test]\nasync fn flat_walls_export_from_issued_cold_ifc2x3_without_rendering()');
const end=b.indexOf('#[semio_framework_async_macros::async_test]',start+10);if(start<0||end<0)throw Error("flat fixture missing");
let f=b.slice(start,end).replace('flat_walls_export_from_issued_cold_ifc2x3_without_rendering','flat_wall_openings_export_from_issued_cold_ifc2x3_without_rendering');
f=once(f,'    let source = demo();','    let source = semio_s_artifact_bim_model_bim::editor::bim::fixture::model();');
f=once(f,'        materials: source.materials, ..ModelSnapshot::default() };','        materials: source.materials, window_types: source.window_types, door_types: source.door_types, ..ModelSnapshot::default() };');
f=once(f,'    let snapshot = std::sync::Arc::new(snapshot);',`    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::OpeningKind;
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Opening;
    for (id, offset, kind) in [
        ("o-window", 1.2, OpeningKind::Window { window_type: "win-12".into() }),
        ("o-door", 3.4, OpeningKind::Door { door_type: "door-09".into() }),
        ("o-invalid", 20.0, OpeningKind::Window { window_type: "win-12".into() }),
    ] {
        snapshot.openings.cold_insert(id.into(), Opening { host: "w-south".into(), kind, offset, sill_override: None, width: None, height: None, flip_hand: false, flip_facing: false, name: id.into(), reveal_depth: Some(0.1), reveal_material: None });
    }
    let inferred = fresh(&snapshot);
    assert!(inferred.opening_frames["o-window"].valid && inferred.opening_frames["o-door"].valid);
    assert!(!inferred.opening_frames["o-invalid"].valid);
    let snapshot = std::sync::Arc::new(snapshot);`);
f=once(f,'            assert!(data.contains("Qto_WallBaseQuantities"));','            assert!(data.contains("Qto_WallBaseQuantities"));\n            assert_eq!(data.matches("IFCOPENINGELEMENT(").count(), 3, "invalid cut still emits its authored opening");\n            assert_eq!(data.matches("IFCDOOR(").count(), 1);\n            assert_eq!(data.matches("IFCWINDOW(").count(), 2);');
b=b.slice(0,end)+f+b.slice(end);
const modified=new Map([[editor,a],[test,b],[ifc,c]]);
const section=(p:string,old:string,next:string)=>{if(!old.endsWith("\n")||!next.endsWith("\n")||old.includes("\r")||next.includes("\r"))throw Error("line endings");const x=old.slice(0,-1).split("\n"),y=next.slice(0,-1).split("\n");return `diff --git a/${p} b/${p}\n--- a/${p}\n+++ b/${p}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("")};
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>{for(const [p,next] of modified)if(part.startsWith(`diff --git a/${p} b/${p}\n`)){count++;return section(p,Buffer.from(before.get(p)!).toString("utf8"),next)}return part}).join("");
if(count!==modified.size)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(!modified.has(r.path)&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,changes:files.filter((r:{path:string})=>modified.has(r.path)),verified:true}));
