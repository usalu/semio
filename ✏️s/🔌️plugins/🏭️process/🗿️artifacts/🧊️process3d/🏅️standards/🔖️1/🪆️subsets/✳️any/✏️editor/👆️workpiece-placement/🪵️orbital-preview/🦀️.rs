//! 🖼️ Modeled surface coverage and normalized portable-sander motion.

use semio_s_artifact_process_process3d_inferences::orbital::finish::PreparedSurface;

/// 📏️ One physical or planned-coverage segment.
#[derive(Clone, Debug)]
pub struct Segment {pub role:&'static str,pub from:[f64;3],pub to:[f64;3]}

/// 🪚️ Shows admitted raster, eccentric envelope and the untreated perimeter boundary.
pub fn orbital_preview(plan:&PreparedSurface)->Option<Vec<Segment>> {
    let [[xmin,ymin],[xmax,ymax]]=plan.covered_xy;let z=plan.top_z;
    if ![xmin,ymin,xmax,ymax,z,plan.orbit_radius].into_iter().all(f64::is_finite)||xmin>=xmax||ymin>=ymax||plan.orbit_radius<=0.0{return None;}
    let mut segments=Vec::new();let mut push=|role,from,to|segments.push(Segment{role,from,to});
    let [min,max]=plan.stock_bounds;let perimeter=[[min[0],min[1],z],[max[0],min[1],z],[max[0],max[1],z],[min[0],max[1],z]];for i in 0..4{push("untreated-perimeter",perimeter[i],perimeter[(i+1)%4]);}
    for center in plan.hold.centers {let point=|i:usize|{let a=std::f64::consts::TAU*i as f64/32.0;[center[0]+plan.hold.cup_radius*a.cos(),center[1]+plan.hold.cup_radius*a.sin(),min[2]]};for i in 0..32{push("assumed-vacuum-cup",point(i),point(i+1));}}
    let c=[[xmin,ymin,z],[xmax,ymin,z],[xmax,ymax,z],[xmin,ymax,z]];for i in 0..4{push("coverage",c[i],c[(i+1)%4]);}
    for [a,b] in &plan.raster.passes {push("raster",*a,*b);}
    let center=plan.raster.passes.first()?[0];let point=|i:usize|{let a=std::f64::consts::TAU*i as f64/48.0;[center[0]+plan.orbit_radius*a.cos(),center[1]+plan.orbit_radius*a.sin(),center[2]]};
    for i in 0..48{push("orbit",point(i),point(i+1));}
    Some(segments)
}
