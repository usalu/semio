use super::*;
use std::f64::consts::PI;

fn close(measured:f64,expected:f64){assert!((measured-expected).abs()<=expected.abs()*1e-4,"measured {measured} expected {expected}")}

/// 🧪️ Capsule prism volume equals the analytic stadium area times its height.
#[test]
fn capsule_prism_matches_stadium_volume(){
 let mut kernel=Brep::new();
 let (length,radius,height)=(0.04,0.003,0.01);
 let capsule=kernel.capsule_prism_sync(length,radius,height).unwrap();
 close(kernel.precise_volume_sync(&capsule).unwrap(),(2.0*radius*length+PI*radius*radius)*height);
}

/// 🧪️ Screw and nail exteriors match their cone, cylinder and frustum or head sums.
#[test]
fn fastener_exteriors_match_analytic_volumes(){
 let mut kernel=Brep::new();
 let (radius,tip,shaft,head_radius,head)=(0.002,0.004,0.03,0.0045,0.003);
 let nail=kernel.nail_outer_sync(radius,tip,shaft,head_radius,head).unwrap();
 close(kernel.precise_volume_sync(&nail).unwrap(),PI*radius*radius*(tip/3.0+shaft)+PI*head_radius*head_radius*head);
 let screw=kernel.screw_outer_sync(radius,tip,shaft,head_radius,head).unwrap();
 close(kernel.precise_volume_sync(&screw).unwrap(),PI*radius*radius*(tip/3.0+shaft)+PI*head*(radius*radius+radius*head_radius+head_radius*head_radius)/3.0);
}

/// 🧪️ Through and blind top-entry bores remove exactly the analytic cylinder and cone.
#[test]
fn top_entry_bores_remove_analytic_volume(){
 let mut kernel=Brep::new();
 let (width,depth,height,radius)=(0.1,0.08,0.05,0.006);
 let stock=kernel.box_prim_sync(width,depth,height).unwrap();
 let entry=[0.05,0.04,height];
 let through=kernel.top_entry_bore_sync(&stock,entry,radius,-0.002,-0.004).unwrap();
 kernel.validate_gate_sync(&through).unwrap();
 close(kernel.precise_volume_sync(&through).unwrap(),width*depth*height-PI*radius*radius*height);
 let certificate=kernel.topological_open_bore(through.as_str()).expect("through bore certificate");
 close(certificate.radius,radius);
 let (shoulder,tip)=(0.02,0.015);
 let blind=kernel.top_entry_bore_sync(&stock,entry,radius,shoulder,tip).unwrap();
 kernel.validate_gate_sync(&blind).unwrap();
 close(kernel.precise_volume_sync(&blind).unwrap(),width*depth*height-PI*radius*radius*(height-shoulder)-PI*radius*radius*(shoulder-tip)/3.0);
 assert!(kernel.topological_open_bore(blind.as_str()).is_none());
}

/// 🧪️ A slab cut through a bar leaves two lumps whose volumes sum to the remainder.
#[test]
fn lumps_split_disconnected_remainder(){
 let mut kernel=Brep::new();
 let bar=kernel.box_prim_sync(0.09,0.02,0.02).unwrap();
 let slab=kernel.box_prim_sync(0.01,0.04,0.04).unwrap();
 let slab=kernel.translate_sync(&slab,[0.04,-0.01,-0.01]).unwrap();
 let cut=kernel.cut_sync(&bar,&slab).unwrap();
 let lumps=kernel.lumps_sync(&cut).unwrap();
 assert_eq!(lumps.len(),2);
 for lump in &lumps{close(kernel.precise_volume_sync(lump).unwrap(),0.04*0.02*0.02)}
}

/// 🧪️ A convex polygon prism has the shoelace area times its height and rejects clockwise outlines.
#[test]
fn convex_polygon_prism_matches_shoelace_volume(){
 let mut kernel=Brep::new();
 let outline=[[0.0,0.0],[0.04,0.0],[0.05,0.03],[0.01,0.04]];
 assert!(convex_prism_outline_admitted(&outline,[0.0,0.01]));
 let solid=kernel.convex_polygon_prism_sync(&outline,[0.0,0.01]).unwrap();
 let area=outline.iter().enumerate().map(|(i,a)|{let b=outline[(i+1)%outline.len()];a[0]*b[1]-b[0]*a[1]}).sum::<f64>()/2.0;
 close(kernel.precise_volume_sync(&solid).unwrap(),area*0.01);
 let reversed=[outline[3],outline[2],outline[1],outline[0]];
 assert!(kernel.convex_polygon_prism_sync(&reversed,[0.0,0.01]).is_err());
}

/// 🧪️ A bent sheet equals the annular sector area plus both flange rectangles times its span.
#[test]
fn bent_sheet_prism_matches_sector_and_flanges(){
 let mut kernel=Brep::new();
 let (inside,thickness,angle,flange)=(0.01,0.002,PI/2.0,0.03);
 let outside=inside+thickness;
 let center=[0.0,0.0];
 let start=[[-flange,-outside],[0.0,-outside],[outside,0.0],[outside,flange],[inside,flange],[inside,0.0],[0.0,-inside],[-flange,-inside]];
 let result=kernel.bent_sheet_prism_sync([0.0,0.02],start,center,inside,thickness,angle);
 let solid=result.unwrap();
 close(kernel.precise_volume_sync(&solid).unwrap(),0.02*(0.5*angle*(outside*outside-inside*inside)+2.0*flange*thickness));
}

/// 🧪️ A band-saw piece adds one circular segment to its polygon area.
#[test]
fn band_saw_piece_adds_circular_segment(){
 let mut kernel=Brep::new();
 let (radius,sweep)=(0.05_f64,0.4_f64);
 let (start,end)=([radius,0.0],[radius*sweep.cos(),radius*sweep.sin()]);
 let outline=[[0.0,0.0],start,end];
 let solid=kernel.band_saw_piece_prism_sync(&outline,1,[0.0,0.0],radius,sweep,[0.0,0.01]).unwrap();
 close(kernel.precise_volume_sync(&solid).unwrap(),0.01*0.5*radius*radius*sweep);
}

/// 🧪️ A countersink removes exactly the frustum above the through-bore cylinder.
#[test]
fn countersunk_bore_removes_analytic_cone_mouth(){
 let mut kernel=Brep::new();
 let (width,depth,height,radius,top,mouth)=(0.1,0.08,0.05,0.004,0.009,0.005);
 let stock=kernel.box_prim_sync(width,depth,height).unwrap();
 let entry=[0.05,0.04,height];
 let through=kernel.top_entry_bore_sync(&stock,entry,radius,-0.002,-0.004).unwrap();
 let sunk=kernel.countersunk_bore_sync(&through,entry,radius,top,mouth).unwrap();
 kernel.validate_gate_sync(&sunk).unwrap();
 let frustum=PI*mouth*(radius*radius+radius*top+top*top)/3.0-PI*radius*radius*mouth;
 close(kernel.precise_volume_sync(&sunk).unwrap(),width*depth*height-PI*radius*radius*height-frustum);
}

/// 🧪️ An annular drill splits the stock into the annulus-cut workpiece and the exact core cylinder.
#[test]
fn annular_drill_separates_core_cylinder(){
 let mut kernel=Brep::new();
 let (width,depth,height,outer,inner)=(0.1,0.08,0.02,0.012,0.008);
 let stock=kernel.box_prim_sync(width,depth,height).unwrap();
 let [outside,core]=kernel.annular_drill_sync(&stock,[0.05,0.04,height],outer,inner,height).unwrap();
 close(kernel.precise_volume_sync(&core).unwrap(),PI*inner*inner*height);
 close(kernel.precise_volume_sync(&outside).unwrap(),width*depth*height-PI*outer*outer*height);
}
