import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";

const root=process.cwd();
const generated=resolve(import.meta.dir,"🗑️generated");
const source=join(generated,"pr"), target=join(generated,"pw");
if(existsSync(target))throw Error("candidate already exists");
const sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
type Row={path:string;pre:string;post:string};
const descriptor=JSON.parse(readFileSync(join(source,"patch-stage.json"),"utf8"));
const patch=readFileSync(join(source,"input.patch"),"utf8");
if(sha(patch)!==descriptor.patchSha256)throw Error("pr patch digest changed");
const rows:Row[]=descriptor.files;
const before=new Map<string,Uint8Array>(rows.map(row=>{
 const data=readFileSync(resolve(root,row.path));
 if(sha(data)!==row.pre)throw Error("preimage changed: "+row.path);
 return [row.path,data];
}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const mounted=applyToolingPatchImagesV1(before,patch);
for(const row of rows)if(sha(mounted.get(row.path)!)!==row.post)throw Error("pr image changed: "+row.path);
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏰️walls/";
const wallPath=base+"🦀️.rs", testPath=base+"🧪️tests/🔬️unit/🦀️.rs";
const original=new Map([wallPath,testPath].map(path=>[path,readFileSync(resolve(root,path),"utf8")]));
const text=(path:string)=>mounted.has(path)?Buffer.from(mounted.get(path)!).toString("utf8"):original.get(path)!;
const replace=(text:string,old:string,next:string)=>{
 if(text.split(old).length!==2)throw Error("anchor changed: "+old.slice(0,100));
 return text.replace(old,next);
};

let wall=text(wallPath);
wall=replace(wall,"struct Host {\n    placement: u64,\n    segment: BulgeSeg,\n    standard: bool,\n    base_z: f64,\n    centre_y: f64,\n    thickness: f64,\n    elevation: f64,\n    lifted: bool,\n}\n\n","");
wall=replace(wall,"pub fn wall(x: &mut Export<'_>, id: &str, wall: &Wall, hosts: &mut BTreeMap<String, Host>) {",[
 "fn wall_form(wall: &Wall, layout: &WallLayout) -> (bool, bool) {",
 "    let tessellated = !layout.top_profile.is_empty() || !layout.base_profile.is_empty();",
 "    let standard = matches!(wall.axis, Axis::Line { .. }) && layout.joins.is_empty() && !tessellated;",
 "    (standard, tessellated)",
 "}",
 "",
 "fn wall(x: &mut Export<'_>, id: &str, wall: &Wall) -> Option<u64> {",
].join("\n"));
const originalForm="    let tessellated = !layout.top_profile.is_empty() || !layout.base_profile.is_empty();\n    let standard = matches!(wall.axis, Axis::Line { .. }) && layout.joins.is_empty() && !tessellated;";
wall=replace(wall,"    let (segment, z) = (segment_of(&wall.axis), layout.base_z - storey.elevation);\n"+originalForm,
 "    let (segment, z) = (segment_of(&wall.axis), layout.base_z - storey.elevation);\n    let (standard, tessellated) = wall_form(wall, layout);");
for(const message of ["its storey or layout is missing","it has no thickness, height or length","its attached body is empty","its footprint collapses"]){
 const indent=message.startsWith("its attached")||message.startsWith("its footprint")?"                ":"        ";
 wall=replace(wall,indent+'x.skip("wall", id, "'+message+'");\n'+indent+"return;",indent+'x.skip("wall", id, "'+message+'");\n'+indent+"return None;");
}
wall=replace(wall,
 "    hosts.insert(id.to_string(), Host { placement, segment, standard, base_z: if tessellated { 0.0 } else { z }, centre_y: (left - right) / 2.0, thickness: layout.thickness, elevation: storey.elevation, lifted: tessellated });",
 "    Some(placement)");
wall=replace(wall,
 "fn opening(x: &mut Export<'_>, id: &str, row: &Opening, hosts: &BTreeMap<String, Host>) {",
 "fn opening(x: &mut Export<'_>, id: &str, row: &Opening, placement: Option<u64>) {");
wall=replace(wall,
 "    let (Some(host), Some(wall_row)) = (hosts.get(&row.host), model.walls.get(&row.host)) else {",
 "    let (Some(host_placement), Some(wall_row)) = (placement, model.walls.get(&row.host)) else {");
wall=replace(wall,[
 "    let inferred = x.inferred;",
 "    let frame = inferred.opening_frames.get(id);",
 "    let location_axis = if host.standard {",
 "        x.ifc.axis3([row.offset, host.centre_y, size.sill], None, None)",
 "    } else {",
 "        let (centre, tangent) = frame_at(&host.segment, row.offset);",
 "        let normal = [-tangent[1], tangent[0]];",
 "        let lift = frame.filter(|_| host.lifted).map_or(host.base_z + size.sill, |frame| frame.local.origin.z - host.elevation);",
 "        x.ifc.axis3([centre[0] + normal[0] * host.centre_y, centre[1] + normal[1] * host.centre_y, lift], None, Some([tangent[0], tangent[1], 0.0]))",
 "    };",
 "    let placement = x.ifc.place(Some(host.placement), location_axis);",
 "    let profile = x.ifc.rectangle([0.0, 0.0], size.width, host.thickness);",
].join("\n"),[
 "    let inferred = x.inferred;",
 "    let (Some(layout), Some(storey)) = (inferred.wall_layout.get(&row.host), x.storeys.get(&wall_row.storey)) else {",
 '        x.skip("opening", id, "its host is not a written wall");',
 "        return;",
 "    };",
 "    let (standard, lifted) = wall_form(wall_row, layout);",
 "    let centre_y = (layout.offset_left - layout.offset_right) / 2.0;",
 "    let frame = inferred.opening_frames.get(id);",
 "    let location_axis = if standard {",
 "        x.ifc.axis3([row.offset, centre_y, size.sill], None, None)",
 "    } else {",
 "        let (centre, tangent) = frame_at(&segment_of(&wall_row.axis), row.offset);",
 "        let normal = [-tangent[1], tangent[0]];",
 "        let base_z = if lifted { 0.0 } else { layout.base_z - storey.elevation };",
 "        let lift = frame.filter(|_| lifted).map_or(base_z + size.sill, |frame| frame.local.origin.z - storey.elevation);",
 "        x.ifc.axis3([centre[0] + normal[0] * centre_y, centre[1] + normal[1] * centre_y, lift], None, Some([tangent[0], tangent[1], 0.0]))",
 "    };",
 "    let placement = x.ifc.place(Some(host_placement), location_axis);",
 "    let profile = x.ifc.rectangle([0.0, 0.0], size.width, layout.thickness);",
].join("\n"));
if(wall.split("host.lifted").length!==3)throw Error("lifted use count");
wall=wall.replaceAll("host.lifted","lifted");
wall=replace(wall,"    let mut hosts = BTreeMap::new();\n    for (id, row) in &model.walls {\n        wall(x, id, row, &mut hosts);\n    }",
 "    let placements: BTreeMap<&str, u64> = model.walls.iter().filter_map(|(id, row)| wall(x, id, row).map(|placement| (id.as_str(), placement))).collect();");
wall=replace(wall,"        opening(x, id, row, &hosts);","        opening(x, id, row, placements.get(row.host.as_str()).copied());");

let tests=text(testPath);
tests=replace(tests,"use semio_s_artifact_bim_model_tests_5::standards::v1::subsets::any::io::export::ifc::walls::{wall, filling};","use semio_s_artifact_bim_model_tests_5::standards::v1::subsets::any::io::export::ifc::walls::filling;");
const testAnchor="#[test]\nfn a_window_records_its_overall_size_and_a_door_flipped_to_the_other_facing_turns_around()";
tests=replace(tests,testAnchor,[
 "#[test]",
 "fn emitted_openings_use_their_emitted_wall_placement_in_both_schemas() {",
 "    use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::Schema;",
 "    use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::model_to_part21;",
 "    let model = house();",
 "    for schema in [Schema::Ifc2x3, Schema::Ifc4] {",
 '        let (document, _) = model_to_part21(schema, &model).expect("IFC export");',
 '        let relationships = rows(&document, "IFCRELVOIDSELEMENT");',
 "        assert_eq!(relationships.len(), model.openings.len());",
 "        for (_, relation) in relationships {",
 '            let (_, wall) = target(&document, relation, 4).and_then(|row| row.primary()).expect("host wall");',
 '            let opening = target(&document, relation, 5).and_then(|row| row.entity("IFCOPENINGELEMENT")).expect("void");',
 '            let id = string(opening, 7).expect("void tag");',
 '            let placement = target(&document, opening, 5).and_then(|row| row.entity("IFCLOCALPLACEMENT")).expect("void placement");',
 "            assert_eq!(string(wall, 7).as_deref(), Some(model.openings[&id].host.as_str()));",
 "            assert_eq!(placement[0], wall[5]);",
 "        }",
 "    }",
 "}",
 "",
 testAnchor,
].join("\n"));

const changed=new Map([[wallPath,wall],[testPath,tests]]);
function section(path:string,old:string,next:string):string {
 if(!old.endsWith("\n")||!next.endsWith("\n"))throw Error("line ending changed");
 const a=old.slice(0,-1).split("\n"), b=next.slice(0,-1).split("\n");
 const header=["diff --git a/"+path+" b/"+path,"--- a/"+path,"+++ b/"+path,"@@ -1,"+a.length+" +1,"+b.length+" @@"].join("\n")+"\n";
 return header+a.map(line=>"-"+line+"\n").join("")+b.map(line=>"+"+line+"\n").join("");
}
const kept=patch.split(/(?=^diff --git )/mu).filter(part=>![...changed.keys()].some(path=>part.startsWith("diff --git a/"+path+" b/"+path+"\n"))).join("");
const nextPatch=kept+[...changed].map(([path,text])=>section(path,original.get(path)!,text)).join("");
for(const [path,text] of original)before.set(path,Buffer.from(text));
const checked=applyToolingPatchImagesV1(before,nextPatch);
for(const row of rows)if(!changed.has(row.path)&&sha(checked.get(row.path)!)!==row.post)throw Error("unrelated image changed: "+row.path);
const files=rows.filter(row=>!changed.has(row.path)).concat([...changed].map(([path,text])=>{
 if(sha(checked.get(path)!)!==sha(text))throw Error("wall patch mismatch: "+path);
 return {path,pre:sha(original.get(path)!),post:sha(text)};
}));
for(const input of descriptor.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed: "+input.path);
mkdirSync(target);
writeFileSync(join(target,"input.patch"),nextPatch);
writeFileSync(join(target,"patch-stage.json"),JSON.stringify({...descriptor,patchSha256:sha(nextPatch),files},null,2)+"\n");
console.log(JSON.stringify({files:files.length,patchSha256:sha(nextPatch),changed:changed.size,inputPins:descriptor.inputs?.length??0}));
