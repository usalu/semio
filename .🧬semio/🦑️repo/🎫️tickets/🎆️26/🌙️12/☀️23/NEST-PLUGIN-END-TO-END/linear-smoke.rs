extern crate self as semio_s_plugin_nest_foundation;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct InstanceId { pub part: u32, pub copy: u32 }
#[path = "../../../../../../../✏️s/🔌️plugins/🪺️nest/⚙️engine/📏️linear/🦀️.rs"]
mod linear;
fn main() {
    use linear::*;
    let mut n = Nester::new(Problem { curve: vec![Point { x: 0., y: 0. }, Point { x: 4., y: 0. }, Point { x: 4., y: 6. }], elements: vec![Element { instance: InstanceId { part: 0, copy: 0 }, start: Point { x: 0., y: 0. }, end: Point { x: 3., y: 0. } }, Element { instance: InstanceId { part: 1, copy: 0 }, start: Point { x: 0., y: 0. }, end: Point { x: 2., y: 0. } }], gap: 0. }).unwrap();
    assert!(matches!(n.advance(), Step::Placed(_)));
    let Step::Placed(p) = n.advance() else { panic!() };
    assert_eq!(p.center, Point { x: 4., y: 1. });
    assert_eq!(n.advance(), Step::Done);

    let curve = vec![Point { x: 0.0, y: 0.0 }, Point { x: 1e17, y: 0.0 }, Point { x: 1e17, y: 1.0 }];
    assert!(matches!(Nester::new(Problem { curve, elements: Vec::new(), gap: 0.0 }), Err(Refusal::Curve)));

    let curve = (0..10_000).map(|i| Point { x: f64::from(i), y: 0.0 }).collect();
    let elements = (0..20_000).map(|copy| Element {
        instance: InstanceId { part: 0, copy },
        start: Point { x: 0.0, y: 0.0 },
        end: Point { x: 2.0, y: 0.0 },
    }).collect();
    let started = std::time::Instant::now();
    let mut nester = Nester::new(Problem { curve, elements, gap: 0.0 }).unwrap();
    for _ in 0..20_000 {
        assert!(matches!(nester.advance(), Step::Unplaced(_)));
    }
    assert_eq!(nester.advance(), Step::Done);
    println!("20,000 oversized sources against 9,999 target runs in {:.2?}", started.elapsed());
}

