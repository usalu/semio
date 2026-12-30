extern crate self as semio_s_plugin_nest_foundation;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct InstanceId { pub part: u32, pub copy: u32 }
#[path = "../../../../../../../✏️s/🔌️plugins/🪺️nest/⚙️engine/📏️linear/🦀️.rs"]
mod linear;
fn main() {
    use linear::*;
    let id = |part| InstanceId { part, copy: 0 };
    let p = Problem { curve: vec![Point { x: 0., y: 0. }, Point { x: 20., y: 0. }], elements: (0..2).map(|part| Element { instance: id(part), start: Point { x: 0., y: 0. }, end: Point { x: 2., y: 0. } }).collect(), gap: 1. };
    let pin = Pin { instance: id(1), distance: 3. };
    let mut n = Nester::with_pins(p.clone(), vec![pin]).unwrap();
    let Step::Placed(a) = n.advance() else { panic!() }; assert_eq!(a.distance, 6.);
    let Step::Placed(b) = n.advance() else { panic!() }; assert_eq!(b.distance, 3.);
    assert!(matches!(Nester::with_pins(p.clone(), vec![pin, Pin { instance: id(0), distance: 4. }]), Err(Refusal::Pin)));
    let mut bend = p; bend.curve = vec![Point { x: 0., y: 0. }, Point { x: 4., y: 0. }, Point { x: 4., y: 8. }];
    assert!(matches!(Nester::with_pins(bend, vec![Pin { instance: id(1), distance: 4. }]), Err(Refusal::Pin)));
    let long_bend = Problem {
        curve: vec![Point { x: 0., y: 0. }, Point { x: 1e16, y: 0. }, Point { x: 1e16, y: 20. }],
        elements: vec![Element { instance: id(0), start: Point { x: 0., y: 0. }, end: Point { x: 1., y: 0. } }],
        gap: 0.,
    };
    assert!(matches!(Nester::with_pins(long_bend.clone(), vec![Pin { instance: id(0), distance: 1e16 }]), Err(Refusal::Pin)));
    let distance = 1e16 + 4.;
    let mut pinned = Nester::with_pins(long_bend, vec![Pin { instance: id(0), distance }]).unwrap();
    let Step::Placed(placement) = pinned.advance() else { panic!() };
    assert_eq!(placement.distance, distance);
    assert_eq!(placement.center.y, 4.);
    println!("linear pin, conflict and bend checks passed");
}
