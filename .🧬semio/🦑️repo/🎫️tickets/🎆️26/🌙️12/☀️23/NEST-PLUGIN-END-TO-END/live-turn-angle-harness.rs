pub fn turn_degrees(pivot: [f64; 2], from: [f64; 2], to: [f64; 2]) -> f64 {
    let heading = |point: [f64; 2]| (point[1] - pivot[1]).atan2(point[0] - pivot[0]).to_degrees();
    let angle = (heading(to) - heading(from)).rem_euclid(360.0);
    if angle > 180.0 { angle - 360.0 } else { angle }
}
fn main(){assert_eq!(turn_degrees([0.,0.],[1.,0.],[0.,1.]),90.);assert_eq!(turn_degrees([0.,0.],[1.,0.],[1.,0.]),0.);println!("turn angle fixture passed");}
