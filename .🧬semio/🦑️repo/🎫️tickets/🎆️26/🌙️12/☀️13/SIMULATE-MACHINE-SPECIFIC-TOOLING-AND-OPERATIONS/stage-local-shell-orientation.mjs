import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
const base="🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/",paths=[base+"📏mass-properties/🧮️moment-quadrature-and-triangulation/🦀️.rs",base+"📏mass-properties/🔁️loop-areas-and-volume-moments/🦀️.rs",base+"📏mass-properties/🦀️.rs",base+"📏mass-properties/📐️solid-mass-properties/🦀️.rs",base+"✅validation/🦀️.rs"],edits=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
async function edit(i,fn){let before=await readFile(paths[i],"utf8"),after=fn(before);edits.push([paths[i],before,after])}
await edit(0,s=>{
 s=once(s,"fn quad_triangle_once(surface: &Surface, flipped: bool, tri: [Pnt2; 3])","fn quad_triangle_once(surface: &Surface, flipped: bool, tri: [Pnt2; 3], origin: Pnt3)");
 s=once(s,"        let p = d.point;","        let p = d.point - origin;");
 s=once(s,"fn integrate_triangle_adaptive(surface: &Surface, flipped: bool, tri: [Pnt2; 3], budget: &[f64; MOMENT_COMPONENTS], depth: u32)","fn integrate_triangle_adaptive(surface: &Surface, flipped: bool, tri: [Pnt2; 3], budget: &[f64; MOMENT_COMPONENTS], depth: u32, origin: Pnt3)");
 s=once(s,"quad_triangle_once(surface, flipped, tri);","quad_triangle_once(surface, flipped, tri, origin);");
 s=once(s,"quad_triangle_once(surface, flipped, *s);","quad_triangle_once(surface, flipped, *s, origin);");
 s=once(s,"integrate_triangle_adaptive(surface, flipped, s, &quarter, depth - 1)","integrate_triangle_adaptive(surface, flipped, s, &quarter, depth - 1, origin)");
 let a="pub(super) fn loop_moments_of(surface: &Surface, flipped: bool, poly: &[Pnt2], tol: f64, wanted: &[usize]) -> ([f64; MOMENT_COMPONENTS], f64) {";
 s=once(s,a,a+"\n    loop_moments_of_relative(surface, flipped, poly, tol, wanted, Pnt3::new(0.0,0.0,0.0))\n}\n\npub(super) fn loop_moments_of_relative(surface: &Surface, flipped: bool, poly: &[Pnt2], tol: f64, wanted: &[usize], origin: Pnt3) -> ([f64; MOMENT_COMPONENTS], f64) {");
 s=once(s,"quad_triangle_once(surface, flipped, *tri);","quad_triangle_once(surface, flipped, *tri, origin);");
 return once(s,"integrate_triangle_adaptive(surface, flipped, tri, &budget, ADAPTIVE_MAX_DEPTH)","integrate_triangle_adaptive(surface, flipped, tri, &budget, ADAPTIVE_MAX_DEPTH, origin)");
});
await edit(1,s=>{
 const marker="pub fn face_volume_contribution(body: &Body, face: FaceId, chord_tol: f64) -> Result<f64, KernelError> {";
 const add=`/// 📍️ Picks one deterministic point on a shell face for local signed-volume integration.
pub fn face_volume_reference(body:&Body, face:FaceId)->Option<Pnt3>{
 let f=body.faces.get(face)?;
 let vertex=f.outer.and_then(|id|body.loops.get(id)).and_then(|ring|body.coedge_endpoints(ring.first)).and_then(|(v,_)|body.vertices.get(v)).map(|v|v.position);
 let point=vertex.or_else(||face_surface(body,face).ok().map(|surface|surface.eval(0.0,0.0)))?;
 [point.x,point.y,point.z].into_iter().all(f64::is_finite).then_some(point)
}

/// ⚖️ Integrates one face relative to a common shell reference without changing its trims.
pub fn face_volume_contribution_relative(body:&Body,face:FaceId,chord_tol:f64,origin:Pnt3)->Result<f64,KernelError>{
 let f=body.faces.get(face).ok_or_else(||KernelError::MissingEntity("face".into()))?;
 let surface=face_surface(body,face)?;let flipped=f.flipped;
 let integrate=|loop_id|->Result<f64,KernelError>{
  if matches!(surface,Surface::Plane{..})&&loop_has_only_straight_edges(body,loop_id){
   let mut points=loop_positions(body,loop_id)?;
   if let Some(normal)=surface.normal(0.0,0.0){if polygon_area_vector(&points).dot(normal)<0.0{points.reverse();}}
   for p in &mut points{*p=Pnt3::new(p.x-origin.x,p.y-origin.y,p.z-origin.z);}
   let value=signed_tetra_sum(&points).0/6.0;Ok(if flipped{-value}else{value})
  }else{
   let boundary=loop_uv_polygon_with(body,loop_id,surface,chord_tol,true)?;
   Ok(loop_moments_of_relative(surface,flipped,&boundary,chord_tol.max(1e-5),&[IDX_VOL],origin).0[IDX_VOL])
  }
 };
 let mut volume=0.0;if let Some(outer)=f.outer{volume+=integrate(outer)?;}for &inner in &f.inners{volume-=integrate(inner)?;}Ok(volume)
}

`;
 return once(s,marker,add+marker);
});
await edit(2,s=>{
 s=once(s,"MOMENT_COMPONENTS, loop_moments, loop_moments_of};","MOMENT_COMPONENTS, loop_moments, loop_moments_of, loop_moments_of_relative};");
 return once(s,"pub use loop_areas_and_volume_moments::face_volume_contribution;","pub use loop_areas_and_volume_moments::{face_volume_contribution,face_volume_contribution_relative,face_volume_reference};");
});
await edit(3,s=>{
 let a="    let mut total = 0.0;\n    for &face in faces {\n        total += face_volume_contribution(body, face, chord_tol)?;\n    }";
 let b="    let origin = face_volume_reference(body, faces[0]).unwrap_or_else(|| Pnt3::new(0.0,0.0,0.0));\n    let mut total = 0.0;\n    for &face in faces {\n        total += face_volume_contribution_relative(body, face, chord_tol, origin)?;\n    }";
 return once(s,a,b);
});
await edit(4,s=>{
 s=once(s,"    faces: Vec<FaceId>,\n    /// ⚖️ `None`","    faces: Vec<FaceId>,\n    origin: [f64;3],\n    /// ⚖️ `None`");
 s=once(s,"artifact_retire_struct!(ShellVolumeUnit {solid,shell,outer,faces,total})","artifact_retire_struct!(ShellVolumeUnit {solid,shell,outer,faces,origin,total})");
 s=once(s,"faces: Vec::new(), total: Some(0.0)","faces: Vec::new(), origin:[0.0;3], total: Some(0.0)");
 let a="                    let face = unit.faces[self.shell_face_cursor];\n                    match mass_properties::face_volume_contribution(body, face, ORIENTATION_PROBE_TOL) {";
 let b=`                    let face = unit.faces[self.shell_face_cursor];
                    if self.shell_face_cursor == 0 {
                        if let Some(point)=mass_properties::face_volume_reference(body,face){unit.origin=[point.x,point.y,point.z];}
                    }
                    let origin=semio_framework_3d_brep_vector::Pnt3::new(unit.origin[0],unit.origin[1],unit.origin[2]);
                    match mass_properties::face_volume_contribution_relative(body, face, ORIENTATION_PROBE_TOL, origin) {`;
 return once(s,a,b);
});
for(const [p,,value] of edits){let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString());}
if(Bun.argv.includes("--apply")){for(const [p,b] of edits)assert.equal(await readFile(p,"utf8"),b,p+" changed");for(const [p,,a] of edits)await Bun.write(p,a);console.log("Applied local-reference orientation integration.");}else console.log("Staged local-reference orientation integration.");
export {edits as plannedEdits};
