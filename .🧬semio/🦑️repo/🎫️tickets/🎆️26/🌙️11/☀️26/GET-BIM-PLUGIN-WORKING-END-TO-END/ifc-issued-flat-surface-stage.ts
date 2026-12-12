import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";

const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="sd",outStage="sy"]=process.argv.slice(2);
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
const structure="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦴️structure/🦀️.rs";
if(before.has(structure))throw Error("structure unexpectedly staged");
const prior=readFileSync(resolve(root,structure),"utf8");
const original=new Map([[structure,prior]]);
const anchor="/// 🪜️ Authored plumb columns contribute one IFC4 analytical axis per step.";
if(prior.split(anchor).length!==2)throw Error("structure anchor changed");
const addition=`/// 🧱️ Projects one straight unattached wall's fixed analytical boundary without allocating.
pub fn flat_wall_boundary(
    model: &semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot,
    wall: &semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Wall,
    level: &StoreyLevel,
    target: Option<&StoreyLevel>,
    shape: semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::WallShape,
) -> Result<Option<[Point3; 4]>, &'static str> {
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Axis;
    use semio_s_artifact_bim_model_formula::standards::v1::subsets::any::schema::authored::plan::segment_of;
    if !matches!(&wall.axis, Axis::Line { .. }) || wall.base_slab.is_some()
        || !matches!(&wall.top, TopConstraint::Unconnected { .. } | TopConstraint::StoreyTop { .. } | TopConstraint::Storey { .. }) {
        return Err("unsupported analytical wall geometry");
    }
    let segment = segment_of(&wall.axis);
    let offset = (shape.offset_left + shape.offset_right) / 2.0;
    let axis = segment.offset(offset).unwrap_or(segment);
    let (base, top) = vertical_of(wall.base_offset, &wall.top, level, target);
    let length = axis.length();
    if !(length > 1e-9 || length * (top - base) > 1e-9) { return Ok(None); }
    let start = axis.point_at_length(0.0);
    let end = axis.point_at_length(length);
    let placement = placement_of(model, &wall.storey, Some(level));
    let (sin, cos) = placement.rotation.sin_cos();
    let world = |p: semio_framework_geometry::Point, z: f64| Point3 {
        x: placement.x + cos * p.x - sin * p.y,
        y: placement.y + sin * p.x + cos * p.y,
        z: z + placement.z,
    };
    Ok(Some([world(start, base), world(end, base), world(end, top), world(start, top)]))
}

#[cfg(test)]
mod flat_wall_boundary_tests {
    use super::*;
    use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
    use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::{WallLayout, WallShape};
    use semio_s_artifact_bim_model_spaces::standards::v1::subsets::any::schema::inferences::analytical_members::analysis_of;
    use semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::storey_levels::{resolve, target_of};

    #[test]
    fn fixed_flat_boundary_matches_warm_house_wall_analytical_members() {
        let model: ModelSnapshot = from_json_str(include_str!("../../../../🧪️tests/🧫️fixtures/🏗️ifc/🏠️house/📸️snapshot/🔣️.json"), JsonMemberPolicy::Reject).expect("house decodes");
        let levels: BTreeMap<_, _> = model.storeys.keys().map(|id| (id.clone(), resolve(&model, id, None))).collect();
        let mut checked = 0;
        for (id, wall) in &model.walls {
            let Some(level) = levels.get(&wall.storey) else { continue };
            let target = target_of(&wall.top, &levels);
            let shape = WallShape { thickness: 0.3, length: 0.0, offset_left: 0.12, offset_right: -0.18, plan: None, has_joins: false };
            let Ok(Some(actual)) = flat_wall_boundary(&model, wall, level, target, shape) else { continue };
            let (base_z, top_z) = vertical_of(wall.base_offset, &wall.top, level, target);
            let layout = WallLayout { base_z, top_z, height: top_z - base_z, offset_left: shape.offset_left, offset_right: shape.offset_right, ..WallLayout::default() };
            let layouts = BTreeMap::from([(id.as_str(), &layout)]);
            let warm = analysis_of(&model, &levels, &layouts, &BTreeMap::new());
            let member = warm.members.get(id).expect("warm wall analytical member");
            assert_eq!(actual.as_slice(), member.boundary.as_slice(), "{id}");
            checked += 1;
        }
        assert!(checked > 0, "the fixture must exercise a supported wall");
    }
}

`;
const changed=new Map([[structure,prior.replace(anchor,addition+anchor)]]);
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
