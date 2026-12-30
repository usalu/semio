#![allow(dead_code)]
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🪺️nest/⚙️engine/🔷️solid/📐️math/🦀️.rs"] mod math;
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🪺️nest/⚙️engine/🧊️spatial/🔢️subset-sum/📦️box-intersection.rs"] mod intersection;
use std::time::Instant;
fn run(name: &str, size: [f64;3], pos: [f64;3], q: [f64;4], r: f64, h: f64, expected: f64, tolerance: f64) {
 for budget in [0,1,256,4096] { let b=intersection::box_inside_cylinder_bounds(size,pos,q,r,h,budget).unwrap(); assert!(b.lower <= expected+tolerance && b.upper >= expected-tolerance && b.visited <= budget, "{name} budget {budget}: {b:?}"); }
 let start=Instant::now(); let mut b=None; for _ in 0..100 { b=intersection::box_inside_cylinder_bounds(size,pos,q,r,h,256); } let elapsed=start.elapsed().as_secs_f64()*10.0; let v=b.unwrap(); assert!(v.lower <= expected+tolerance && v.upper >= expected-tolerance, "{name}: {v:?}"); let mut calls=0; let c=intersection::box_inside_cylinder_bounds_controlled(size,pos,q,r,h,256,&mut || { calls+=1; calls>7 }).unwrap(); assert!(c.lower <= expected+tolerance && c.upper >= expected-tolerance); println!("{name}: [{}, {}], width {}, cells {}, mean {} ms, cancelled {}", v.lower,v.upper,v.upper-v.lower,v.visited,elapsed,c.cancelled);
}
fn main() {
    assert!(intersection::box_inside_cylinder_bounds([f64::NAN;3],[0.0;3],[0.0,0.0,0.0,1.0],1.0,1.0,256).is_none());
    assert!(intersection::box_inside_cylinder_bounds([1.0;3],[0.0;3],[0.0;4],1.0,1.0,256).is_none());
    assert!(intersection::box_inside_cylinder_bounds([1.0;3],[0.0;3],[0.0,0.0,0.0,1.0],f64::MAX,1.0,256).is_none());
    run("rotated-quarter-cylinder", [2.0, 2.0, 0.6], [1.0, 1.0, 0.2], [0.0, 0.0, 0.3826834323650898, 0.9238795325112867], 1.0, 1.0, 0.47123889803846897, 1e-12);
    run("tilted-half-cylinder", [4.0, 4.0, 4.0], [-0.41421356237309515, -1.0, -0.9142135623730951], [0.0, 0.3826834323650898, 0.0, 0.9238795325112867], 1.0, 1.0, 1.5707963267948966, 1e-12);
    run("separated", [0.2, 0.2, 0.2], [4.0, 4.0, 0.4], [0.0, 0.0, 0.2, 0.9], 1.0, 1.0, 0.0, 0.0);
}
