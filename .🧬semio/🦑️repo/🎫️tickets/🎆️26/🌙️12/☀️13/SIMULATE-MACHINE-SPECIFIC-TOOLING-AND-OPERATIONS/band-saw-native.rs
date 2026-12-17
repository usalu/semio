extern crate self as semio_s_artifact_process_process3d_model;

pub mod snapshot {
    #[derive(Default)]
    pub struct Pose { pub position: [f64; 3], pub axis: [f64; 3], pub angle: f64 }
}

#[path = "../../../../../../../✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🪚️band-saw/🦀️.rs"]
mod band_saw;

use band_saw::*;
use snapshot::Pose;
use std::io::{self, BufRead};

fn main() {
    for case in io::stdin().lock().lines() {
        let case = case.unwrap();
        let values = case.split_ascii_whitespace().map(|word| word.parse::<f64>().unwrap()).collect::<Vec<_>>();
        if let [x, y, z, xmin, ymin, zmin, xmax, ymax, zmax, valid, sx, sy, sz] = values[..] {
            let result = snap_band_saw_edge([x, y, z], [[xmin, ymin, zmin], [xmax, ymax, zmax]]);
            assert_eq!(result, (valid != 0.).then_some([sx, sy, sz]), "{case}");
            continue;
        }
        let [kerf, blade_width, minimum_radius, throat_depth, max_cut_height, timber, x, y, z, ax, ay, bx, by, xmin, ymin, zmin, xmax, ymax, zmax, valid, direction, expected] = values[..] else { panic!("invalid test input"); };
        let settings = BandSawSettings { kerf, blade_width, minimum_radius, throat_depth, max_cut_height };
        let pose = Pose { position: [x, y, z], ..Pose::default() };
        let plan = resolve_band_saw(settings, &[[0., 0.], [ax, ay], [bx, by]], &pose, [[xmin, ymin, zmin], [xmax, ymax, zmax]], timber != 0.);
        assert_eq!(plan.is_some(), valid != 0., "{case}");
        if let Some(plan) = plan {
            assert_eq!(plan.arc.sweep_angle.signum(), direction, "{case}");
            let area: f64 = plan.pieces.iter().map(|p| {
                let [ox, oy] = p.outline[0];
                let polygon: f64 = p.outline.iter().zip(p.outline.iter().cycle().skip(1))
                    .map(|(&[a, b], &[c, d])| (a - ox) * (d - oy) - (b - oy) * (c - ox)).sum();
                0.5 * (polygon + p.radius.powi(2) * (p.sweep_angle - p.sweep_angle.sin()))
            }).sum();
            assert!((area * (plan.levels[1] - plan.levels[0]) - expected).abs() < 1e-14, "{case}");
        }
    }
}
