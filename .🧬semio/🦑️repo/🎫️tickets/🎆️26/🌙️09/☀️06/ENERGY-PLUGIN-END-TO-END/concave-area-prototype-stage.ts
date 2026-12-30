import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {resolve} from "node:path";
import {createHash} from "node:crypto";
import {createTwoFilesPatch} from "diff";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const root=process.cwd(),base="✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/📐️geometry/",owner=base+"🦀️.rs",test=base+"🧪️tests/🔬️unit/🦀️.rs";
const source=readFileSync(owner,"utf8"),tests=readFileSync(test,"utf8");
const precompute="✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/🏗️precompute-builder/🦀️.rs",precomputeSource=readFileSync(precompute,"utf8");
const grossBefore="let gross = surface_area_m2(&polygon);",grossAfter="let gross = surface_area_m2(&surface.vertices_m);";
if(precomputeSource.split(grossBefore).length!==2)throw Error("precompute preimage drift");
const precomputeUpdated=precomputeSource.replace(grossBefore,grossAfter);
const before=source.slice(source.indexOf("/// 📏️ Sum of unsigned triangle-fan areas"),source.indexOf("\n/// 🧭️ Outward unit normal"));
if(!before.includes("area += cross[0].hypot"))throw Error("geometry preimage drift");
const after=`/// 📏️ Cross-sum magnitude [m²] for a simple planar ring, evaluated in f64 relative to its first vertex.
/// Callers must validate planarity and simplicity before treating this as physical area.
pub fn surface_area_m2(vertices_m: &[[f64; 3]]) -> f64 {
    if vertices_m.len() < 3 { return 0.0; }
    let origin = vertices_m[0];
    let mut sum = [0.0_f64; 3];
    for i in 1..vertices_m.len() - 1 {
        let a = [vertices_m[i][0] - origin[0], vertices_m[i][1] - origin[1], vertices_m[i][2] - origin[2]];
        let b = [vertices_m[i + 1][0] - origin[0], vertices_m[i + 1][1] - origin[1], vertices_m[i + 1][2] - origin[2]];
        sum[0] += a[1] * b[2] - a[2] * b[1];
        sum[1] += a[2] * b[0] - a[0] * b[2];
        sum[2] += a[0] * b[1] - a[1] * b[0];
    }
    0.5 * sum[0].hypot(sum[1]).hypot(sum[2])
}
`;
let updated=source.replace(before,after);
let updatedTests=tests.replace("fn triangle_fan_area_preserves_precision_and_fan_magnitudes()", "fn planar_area_preserves_precision_and_concave_geometry()").replace("]], 11.0),", "]], 7.0),");
const nonplanar=updatedTests.split("\n").find(line=>line.includes('("nonplanar",'));
if(!nonplanar || !updatedTests.includes("]], 7.0),"))throw Error("test preimage drift");
updatedTests=updatedTests.replace(nonplanar+"\n","");
updatedTests+=`
#[test]
fn planar_area_is_independent_of_winding_rotation_and_far_translation() {
    let vertices = [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [4.0, 4.0, 0.0], [2.0, 1.0, 0.0], [0.0, 4.0, 0.0]];
    for offset in 0..vertices.len() {
        let rotated: Vec<_> = (0..vertices.len()).map(|i| vertices[(i + offset) % vertices.len()]).collect();
        let reversed: Vec<_> = rotated.iter().copied().rev().collect();
        let displaced: Vec<_> = rotated.iter().map(|p| [1e9 + p[0], -2e9, 3e9 + p[1]]).collect();
        for ring in [&rotated, &reversed, &displaced] { assert!((surface_area_m2(ring) - 10.0).abs() < 1e-12); }
    }
}
`;
const sha=(s:string)=>createHash("sha256").update(s).digest("hex"), rows:any[]=[],diffs:string[]=[];
for(const [path,old,next] of [[owner,source,updated],[test,tests,updatedTests],[precompute,precomputeSource,precomputeUpdated]]){rows.push({path,pre:sha(old),post:sha(next)});diffs.push(createTwoFilesPatch(`a/${path}`,`b/${path}`,old,next,"","").replace(/^={3,}\n/u,`diff --git a/${path} b/${path}\n`).replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n"));}
const stage=resolve(import.meta.dir,"🗑️generated/concave-area-prototype"),patch=diffs.join("");mkdirSync(stage,{recursive:true});writeFileSync(resolve(stage,"changes.patch"),patch);writeFileSync(resolve(stage,"patch-stage.json"),JSON.stringify({version:1,lane:"concave",patch:"changes.patch",patchSha256:sha(patch),files:rows,inputs:[]},null,2)+"\n");
const admitted=readPatchStageV1(root,stage,readLandPolicyV1());admitted.verify();console.log(JSON.stringify({stage,patchSha256:sha(patch),files:rows.length,ready:false}));
