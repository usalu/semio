use semio_framework_3d_brep_boolean::*;
use semio_framework_3d_brep_construction::primitives::make_box;
use semio_framework_3d_brep_construction::transform::transform_solid;
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::{Body, EntityRef};
use semio_framework_3d_brep_validation::BodyValidationJob;
use semio_framework_3d_brep_vector::matrix::Affine3;
use semio_framework_3d_brep_vector::Vec3;
use std::collections::BTreeMap;

fn main() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let mut current = make_box(&mut body, 4.0, 2.0, 2.0, &mut rec).unwrap();
    let mut total: BTreeMap<String, usize> = BTreeMap::new();
    for x in [0.5, 2.5] {
        let tool = make_box(&mut body, 1.0, 1.0, 3.0, &mut rec).unwrap();
        let tool = transform_solid(&mut body, tool, &Affine3::translation(Vec3::new(x, 0.5, -0.5)), &mut rec).unwrap();
        let mut job = match boolean_job(&mut body, current, tool, BooleanOp::Cut, 1e-6, &mut rec).unwrap() {
            BooleanAdmission::Answered(s) => { println!("cut at {x}: fast path"); current = s; continue }
            BooleanAdmission::Job(j) => j,
        };
        let mut per: BTreeMap<String, usize> = BTreeMap::new();
        loop {
            let before = job.progress();
            let step = job.step_budgeted(&mut body, &mut rec, 1).unwrap();
            let after = match &step { BooleanStep::Working(p) => *p, _ => job.progress() };
            *per.entry(before.phase.tag().to_string()).or_default() += after.units_done - before.units_done;
            if let BooleanStep::Done(s) = step { current = s; break }
        }
        println!("cut at {x}: boolean job units {:?} sum {}", per, per.values().sum::<usize>());
        for (k, v) in per { *total.entry(k).or_default() += v }
        let reach = body.reachable_from(&[EntityRef::Solid(current)]);
        let mut v = BodyValidationJob::new(&body);
        let mut ph: BTreeMap<String, usize> = BTreeMap::new();
        while !v.is_complete() {
            let p = v.progress();
            v.step_scoped(&body, 1, Some(&reach));
            *ph.entry(format!("{:?}", p.phase)).or_default() += v.progress().units_done - p.units_done;
        }
        println!("   standalone scoped validation of the result: {:?} sum {}", ph, ph.values().sum::<usize>());
    }
    println!("TOTAL {:?} sum {}", total, total.values().sum::<usize>());
}
