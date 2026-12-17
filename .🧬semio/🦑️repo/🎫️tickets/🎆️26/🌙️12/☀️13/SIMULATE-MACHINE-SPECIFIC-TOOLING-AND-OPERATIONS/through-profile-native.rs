extern crate self as semio_s_artifact_process_process3d_model;
pub mod snapshot {
    #[derive(Default)]
    pub struct Pose { pub position: [f64; 3], pub axis: [f64; 3], pub angle: f64 }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum ProfileProcess { Plasma, FiberLaser, OxyFuel, AbrasiveWaterjet }
}
#[path = "../../../../../../../✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🔥️through-profile/🦀️.rs"] mod profile;
use profile::*;
use snapshot::Pose;
use std::io::{self, BufRead};
fn main() {
    for case in io::stdin().lock().lines() {
        let case = case.unwrap();
        let v = case.split_ascii_whitespace().map(|x| x.parse::<f64>().unwrap()).collect::<Vec<_>>();
        let [family, kerf, nozzle_diameter, standoff, max_standoff, max_thickness, max_length, x, y, z, ex, ey, ez, angle, certified, material, edge_start, valid, expected0, expected1, xmin, ymin, zmin, xmax, ymax, zmax, travel] = v[..] else { panic!("bad fixture"); };
        let process = match family as u8 { 0 => ProfileProcess::Plasma, 1 => ProfileProcess::FiberLaser, 2 => ProfileProcess::OxyFuel, 3 => ProfileProcess::AbrasiveWaterjet, _ => panic!("bad family") };
        let settings = ProfileSettings { process, edge_start: edge_start != 0., kerf, nozzle_diameter, standoff, max_standoff, max_thickness, max_length };
        let pose = Pose { position: [x,y,z], angle, ..Pose::default() };
        let plan = resolve_profile_line(settings, &pose, [ex,ey,ez], [[xmin,ymin,zmin],[xmax,ymax,zmax]], certified != 0., material != 0.);
        assert_eq!(plan.is_some(), valid != 0., "{case}");
        if let Some(plan) = plan {
            assert_eq!(plan.process, process);
            if travel > 0.0 {
                let [start, end] = plan.line;
                let length = (end[0] - start[0]).hypot(end[1] - start[1]);
                assert!((length - travel).abs() < 1e-12, "{case}: length {length}");
            }
            for (piece, expected) in plan.pieces.iter().zip([expected0, expected1]) {
                let area: f64 = piece.iter().zip(piece.iter().cycle().skip(1))
                    .map(|(a,b)| (a[0]-xmin)*(b[1]-ymin)-(a[1]-ymin)*(b[0]-xmin)).sum();
                let volume = area * (plan.levels[1]-plan.levels[0]) * 0.5;
                assert!((volume-expected).abs()<1e-14, "{case}");
            }
        }
    }
}
