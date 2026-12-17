//! 🧪️ Standalone fixture harness for the exact vibration evaluator.

extern crate self as semio_s_artifact_process_process3d_model;

pub mod snapshot {
    pub struct Pose {
        pub position: [f64; 3],
        pub axis: [f64; 3],
        pub angle: f64,
    }
}

#[path = "../../../../../../../✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📳️vibration/🦀️.rs"]
mod vibration;
use std::io::Read;
use vibration::{advance_vibration, resolve_vibration, VibrationNeedle};

fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let mut progress = None;
    for row in input.lines() {
        let mut fields = row.split_ascii_whitespace();
        let sequence = fields.next().unwrap() == "sequence";
        let fresh = fields.next().unwrap() == "fresh";
        let mut numbers = fields.map(|word| word.parse::<f64>().unwrap());
        let mut value = || numbers.next().unwrap();
        let stock = [[value(), value(), value()], [value(), value(), value()]];
        let needle = VibrationNeedle { radius: value(), length: value(), immersion_depth: value(), action_radius: value(), duration_seconds: value() };
        let pose = snapshot::Pose { position: [value(), value(), value()], axis: [0.0, 0.0, 1.0], angle: value() };
        let region = resolve_vibration(needle, &pose, stock, fresh);
        if sequence {
            let next = region.and_then(|region| advance_vibration(progress, region));
            let admitted = next.is_some();
            progress = next.or(progress);
            let (passes, dwell) = progress.map_or((0, 0.0), |state| (state.passes, state.dwell_seconds));
            println!("{} {passes} {dwell}", u8::from(admitted));
        } else if let Some(region) = region {
            let [x, y, z] = pose.position;
            assert!(region.contains([x, y, z - needle.immersion_depth * 0.5]));
            let [[x0, y0, z0], [x1, y1, z1]] = region.bounds();
            println!("1 {x0} {y0} {z0} {x1} {y1} {z1}");
        } else {
            println!("0");
        }
    }
}
