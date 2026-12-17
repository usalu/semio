//! 🪚️ Ticket-only native boundary experiment for a two-diameter pocket bore.
use semio_framework_3d_brep_engine::{Brep, BrepError, GeometryHandle};

fn tool(kernel: &mut Brep, from: [f64;3], to: [f64;3], radius: f64, angle: f64) -> Result<GeometryHandle, BrepError> {
    let distance = (to[0]-from[0]).hypot(to[1]-from[1]).hypot(to[2]-from[2]);
    let cylinder = kernel.cylinder_prim_sync(radius, distance)?;
    let rotated = kernel.rotate_sync(&cylinder, [1.0,0.0,0.0], -std::f64::consts::FRAC_PI_2-angle);
    kernel.dispose_sync(&cylinder);
    let rotated = rotated?;
    let placed = kernel.translate_sync(&rotated, from);
    kernel.dispose_sync(&rotated);
    placed
}

/// 🔬️ Tests a capped main/pilot union by sequential exact cuts with a live shoulder.
#[test]
fn stepped_pocket_hole_native_boundary() {
    let angle=15_f64.to_radians();let (sin,cos)=angle.sin_cos();
    let axis=[0.0,cos,-sin];let lead=(0.005*cos+0.002)/sin;
    let mut nominal_removal: Option<f64> = None;
    for offset in [[0.0,0.0,0.0],[4.0,-3.0,2.0]] {
        let mut kernel=Brep::new();let box0=kernel.box_prim_sync(0.2,0.15,0.019).unwrap();
        let old=kernel.bounds_sync(&box0).unwrap();let stock=kernel.translate_sync(&box0,[offset[0]-old.min[0],offset[1]-old.min[1],offset[2]-old.min[2]]).unwrap();kernel.dispose_sync(&box0);
        let entry=[offset[0]+0.1,offset[1]+0.119,offset[2]+0.019];
        let point=|s:f64|std::array::from_fn(|i|entry[i]+s*axis[i]);
        let main=tool(&mut kernel,point(-lead),point(0.027),0.005,angle).unwrap();
        let pilot=tool(&mut kernel,point(0.025),point(0.038),0.002,angle).unwrap();
        let first=kernel.cut_sync(&stock,&main).expect("main bore Boolean");
        let result=kernel.cut_sync(&first,&pilot).expect("pilot bore Boolean");
        kernel.validate_gate_sync(&result).expect("closed pocket-hole boundary");
        let original=0.2*0.15*0.019;
        let reference=0.0000021845826238942495;
        let centered = kernel.translate_sync(&result, offset.map(|coordinate| -coordinate)).unwrap();
        let centered_remaining = kernel.volume_sync(&centered).unwrap();
        let removed = original - centered_remaining;
        if let Some(baseline) = nominal_removal { assert!((removed - baseline).abs() < 1e-14); }
        nominal_removal = Some(removed);
        assert!(((original - centered_remaining) - reference).abs() < 2.2e-9,
            "centered removal {} vs {}", original - centered_remaining, reference);
        kernel.dispose_sync(&centered);
        for (t,dx,expected) in [(0.015,0.0,"Outside"),(0.030,0.0,"Outside"),(0.030,0.003,"Inside"),(0.020,0.006,"Inside")] {
            let mut p=point(t);p[0]+=dx;assert_eq!(format!("{:?}",kernel.classify_point_sync(&result,p).unwrap()),expected);
        }
        let bounds=kernel.bounds_sync(&result).unwrap();for i in 0..3 {assert!((bounds.min[i]-offset[i]).abs()<1e-8);assert!((bounds.max[i]-offset[i]-[0.2,0.15,0.019][i]).abs()<1e-8);}
        for (t,radius) in [(0.023,0.005),(0.031,0.002)] {
            for (dx,expected) in [(radius-0.00002,"Outside"),(radius+0.00002,"Inside")] {
                let mut sample=point(t);sample[0]+=dx;
                assert_eq!(format!("{:?}",kernel.classify_point_sync(&result,sample).unwrap()),expected,"t={t} dx={dx} offset={offset:?}");
            }
        }
        for handle in [&result,&first,&pilot,&main,&stock] {kernel.dispose_sync(handle);}
    }
}
