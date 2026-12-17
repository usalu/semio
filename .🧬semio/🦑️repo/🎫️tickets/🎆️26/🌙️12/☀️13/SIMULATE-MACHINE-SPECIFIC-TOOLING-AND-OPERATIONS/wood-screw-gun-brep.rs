//! 🔩️ Exact ideal screw boundary and its timber displacement cutter.
use semio_framework_3d_brep_engine::{Brep,BrepError,GeometryHandle};
use crate::wood_screw_gun::Screw;
/// 🪛️ Returns the full outer screw envelope and the separate socketed screw solid, based at z = 0.
pub fn ideal_screw_solids(kernel:&mut Brep,s:Screw)->Result<(GeometryHandle,GeometryHandle),BrepError>{
 let r=s.shaft_radius;let l=s.length;let profile=[[0.0,0.0,0.0],[r,0.0,s.tip_length],[r,0.0,l-s.head_depth],[s.head_radius,0.0,l],[0.0,0.0,l]];
 let face=kernel.planar_face_from_points_sync(&profile)?;let outer=kernel.revolve_sync(&face,[0.0;3],[0.0,0.0,1.0],std::f64::consts::TAU);kernel.dispose_sync(&face);let outer=outer?;
 let mut temporary=Vec::new();let screw=(||{let socket=kernel.cylinder_prim_sync(s.socket_radius,s.socket_depth+Brep::annular_drill_tolerance()*4.0)?;temporary.push(socket.clone());let socket=kernel.translate_sync(&socket,[0.0,0.0,l-s.socket_depth])?;temporary.push(socket.clone());kernel.compound_cut_sync(&outer,&[socket])})();for object in temporary{kernel.dispose_sync(&object);}match screw{Ok(screw)=>Ok((outer,screw)),Err(e)=>{kernel.dispose_sync(&outer);Err(e)}}
}
