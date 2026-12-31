import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {resolve} from "node:path";
import {createHash} from "node:crypto";
import {applyPatch,createTwoFilesPatch,parsePatch} from "diff";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const base="✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/",builder=base+"🧠️precompute/🏗️precompute-builder/🦀️.rs",tests=base+"🧠️precompute/🧪️tests/🔬️unit/🦀️.rs";
const original=new Map<string,string>(),updated=new Map<string,string>();
for(const part of parsePatch(readFileSync(resolve(import.meta.dir,"projection-shaded-full.patch"),"utf8"))){const p=part.newFileName?.slice(2);if(!p)throw Error("path");const old=readFileSync(p,"utf8"),next=applyPatch(old,part,{fuzzFactor:0});if(next===false)throw Error("stale "+p);original.set(p,old);updated.set(p,next);}
const once=(text:string,before:string,after:string)=>{if(text.split(before).length!==2)throw Error("preimage drift "+before.slice(0,120));return text.replace(before,after)};
let b=updated.get(builder)!;
const prior=["                if let Some(window) = self.output.windows.get(&fenestration.id) {","                    if window.polygon.len() < 4 && (fenestration.overhang_depth_m > 0.0 || fenestration.fin_depth_m > 0.0) {","                        return Err(model::ModelRefusal { rule: model::ModelRule::UnsupportedFenestrationProjection, entity: fenestration.id.0 });","                    }","                }"].join("\n");
const after=["                if fenestration.overhang_depth_m > 0.0 || fenestration.fin_depth_m > 0.0 {","                    let Some(window) = self.output.windows.get(&fenestration.id) else { return Err(model::ModelRefusal { rule: model::ModelRule::FenestrationHost, entity: fenestration.id.0 }); };","                    let Some(host) = self.output.surfaces.get(&fenestration.surface_id) else { return Err(model::ModelRefusal { rule: model::ModelRule::FenestrationHost, entity: fenestration.id.0 }); };","                    if !projection_rectangle_supported(window, host, fenestration) {","                        return Err(model::ModelRefusal { rule: model::ModelRule::UnsupportedFenestrationProjection, entity: fenestration.id.0 });","                    }","                }"].join("\n");
b=once(b,prior,after);
const helper=[
"/// 📐️ A scalar shade is representable only by a finite, host-planar, ordered upright rectangle.",
"fn projection_rectangle_supported(window: &WindowPrecompute, host: &SurfacePrecompute, fen: &model::Fenestration) -> bool {",
"    let points = &window.polygon;",
"    let Some(origin) = host.polygon.first() else { return false };",
"    if points.len() != 4 || !points.iter().flatten().chain(origin.iter()).chain(window.normal.iter()).all(|v| v.is_finite()) { return false; }",
"    let diff = |a: [f64;3], b: [f64;3]| [a[0]-b[0],a[1]-b[1],a[2]-b[2]];",
"    let norm = |v: [f64;3]| v[0].hypot(v[1]).hypot(v[2]);",
"    let (u,v,w,n) = (diff(points[1],points[0]),diff(points[3],points[0]),diff(points[2],points[0]),window.normal);",
"    let (lu,lv,ln) = (norm(u),norm(v),norm(n));",
"    if ![lu,lv,ln].into_iter().all(|x| x.is_finite() && x > 0.0) { return false; }",
"    if lu < 1e-12 || lv < 1e-12 || !dot(u,u).is_finite() || !dot(v,v).is_finite() { return false; }",
"    let (un,vn,nn) = (u.map(|x| x/lu),v.map(|x| x/lv),n.map(|x| x/ln));",
"    if un[2].abs()>1e-9 || (1.0-vn[2]).abs()>1e-9 || nn[2].abs()>1e-9 || dot(un,vn).abs()>1e-9 || dot(un,nn).abs()>1e-9 || dot(vn,nn).abs()>1e-9 { return false; }",
"    let residual = [w[0]-u[0]-v[0],w[1]-u[1]-v[1],w[2]-u[2]-v[2]];",
"    let error = norm(residual);",
"    let distance = dot(diff(points[0],*origin),nn).abs();",
"    if host.polygon.len()!=4 || !host.polygon.iter().flatten().all(|x| x.is_finite()) { return false; }",
"    let (hu,hv,hw) = (diff(host.polygon[1],*origin),diff(host.polygon[3],*origin),diff(host.polygon[2],*origin));",
"    let (hlu,hlv) = (norm(hu),norm(hv));",
"    if ![hlu,hlv].into_iter().all(|x| x.is_finite() && x>0.0) { return false; }",
"    let (hun,hvn) = (hu.map(|x| x/hlu),hv.map(|x| x/hlv));",
"    let herror = norm([hw[0]-hu[0]-hv[0],hw[1]-hu[1]-hv[1],hw[2]-hu[2]-hv[2]]);",
"    if hun[2].abs()>1e-9 || (1.0-hvn[2]).abs()>1e-9 || dot(hun,hvn).abs()>1e-9 || dot(hun,nn).abs()>1e-9 || dot(hvn,nn).abs()>1e-9 || !herror.is_finite() || herror>1e-9*hlu.max(hlv).max(1.0) { return false; }",
"    for point in &host.polygon { let plane = dot(diff(*point,*origin),nn).abs(); if !plane.is_finite() || plane>1e-3 { return false; } }",
"    for point in points {",
"        let d = diff(*point,*origin); let (x,z,plane) = (dot(d,hun),dot(d,hvn),dot(d,nn).abs());",
"        if !x.is_finite() || !z.is_finite() || !plane.is_finite() || plane > 1e-3 || x < -1e-6 || z < -1e-6 || x > hlu+1e-6 || z > hlv+1e-6 { return false; }",
"    }",
"    let bound = points.iter().flatten().fold(0.0_f64, |a,x| a.max(x.abs())) + lu + lv + fen.overhang_depth_m + fen.overhang_offset_m + fen.fin_depth_m + fen.fin_offset_m;",
"    error.is_finite() && error <= 1e-9*lu.max(lv).max(1.0) && distance.is_finite() && distance <= 1e-3 && bound.is_finite()",
"}",""].join("\n");
b=once(b,"// #region 🔖️PrecomputeBuilder",helper+"\n// #region 🔖️PrecomputeBuilder");updated.set(builder,b);
let t=updated.get(tests)!;
t+=[
"",
"#[test]",
"fn scalar_projection_accepts_measured_rectangle_and_refuses_other_shapes() {",
"    let mut model = crate::model::test_model_single_zone();",
"    model.fenestrations.push(Fenestration {",
"        id: EntityId(31), name: \"projection\".into(), surface_id: EntityId(30),",
"        u_value_w_m2k: 2.0, shgc: 0.5, vlt: 0.5, area_m2: 2.0, height_m: 1.0, sill_height_m: 1.0,",
"        frame_conductance_w_k: 0.0, divider_conductance_w_k: 0.0,",
"        overhang_depth_m: 1.0, overhang_offset_m: 0.2, fin_depth_m: 0.5, fin_offset_m: 0.2, glazing_construction_id: None,",
"        vertices_m: vec![[1.0,0.0,1.0],[3.0,0.0,1.0],[3.0,0.0,2.0],[1.0,0.0,2.0]],",
"    });",
"    let pre = PrecomputedModel::build(&model, 60, 60).unwrap();",
"    let expected = [",
"        [[1.0,0.0,2.2],[1.0,-1.0,2.2],[3.0,-1.0,2.2],[3.0,0.0,2.2]],",
"        [[0.8,0.0,1.0],[0.8,0.0,2.0],[0.8,-0.5,2.0],[0.8,-0.5,1.0]],",
"        [[3.2,0.0,1.0],[3.2,0.0,2.0],[3.2,-0.5,2.0],[3.2,-0.5,1.0]],",
"    ];",
"    assert_eq!(pre.casters.len(), expected.len());",
"    for (actual, expected) in pre.casters.iter().zip(expected) {",
"        assert_eq!(actual.len(), 4);",
"        for (a,e) in actual.iter().zip(expected) { for i in 0..3 { assert!((a[i]-e[i]).abs()<1e-10); } }",
"    }",
"    for points in [",
"        vec![[1.0,0.0,1.0],[3.0,0.0,1.0],[1.0,0.0,2.0]],",
"        vec![[1.0,0.0,1.0],[3.0,0.0,1.0],[2.5,0.0,2.0],[1.0,0.0,2.0]],",
"        vec![[1.0,0.0,1.0],[3.0,0.0,1.0],[1.0,0.0,2.0],[3.0,0.0,2.0]],",
"        vec![[1.0,0.1,1.0],[3.0,0.1,1.0],[3.0,0.1,2.0],[1.0,0.1,2.0]],",
"        vec![[9.0,0.0,1.0],[11.0,0.0,1.0],[11.0,0.0,2.0],[9.0,0.0,2.0]],",
"    ] {",
"        model.fenestrations[0].vertices_m = points;",
"        assert!(matches!(PrecomputedModel::build(&model,60,60), Err(error) if error.rule == model::ModelRule::UnsupportedFenestrationProjection));",
"    }",
"}",""].join("\n");updated.set(tests,t);
const sha=(s:string)=>createHash("sha256").update(s).digest("hex"),rows:any[]=[],diffs:string[]=[];
for(const [p,next] of updated){const old=original.get(p)!;if(next===old)continue;rows.push({path:p,pre:sha(old),post:sha(next)});diffs.push(createTwoFilesPatch("a/"+p,"b/"+p,old,next,"","").replace(/^={3,}\n/u,"diff --git a/"+p+" b/"+p+"\n").replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n"))}
const stage=resolve(import.meta.dir,"🗑️generated/shaded-rectangle"),patch=diffs.join("");mkdirSync(stage,{recursive:true});writeFileSync(resolve(stage,"changes.patch"),patch);writeFileSync(resolve(stage,"patch-stage.json"),JSON.stringify({version:1,lane:"projection",patch:"changes.patch",patchSha256:sha(patch),files:rows,inputs:[]},null,2)+"\n");
readPatchStageV1(process.cwd(),stage,readLandPolicyV1()).verify();console.log(JSON.stringify({stage,patchSha256:sha(patch),files:rows.length,ready:false}));
