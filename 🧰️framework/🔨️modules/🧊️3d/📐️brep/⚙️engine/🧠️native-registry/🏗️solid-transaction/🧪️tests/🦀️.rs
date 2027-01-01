use super::*;

#[test]
fn shared_caps_link_each_bore_to_its_own_circular_rim() {
    let stock = SolidPrimitive::Box { origin: Pnt3::new(0.0, 0.0, 0.0), width: 10.0, depth: 8.0, height: 6.0 };
    let bores = MultiBoreBoundary::from_profiles(stock, &[([2.0, 3.0], 0.75), ([7.0, 5.0], 1.25)]).expect("separate interior bores");
    let boundary = SolidBoundary::MultiBore(bores);
    assert_eq!(boundary.vertex_count(), 12);
    assert_eq!(boundary.edge_count(), 18);
    assert_eq!(boundary.face_count(), 8);
    assert_eq!(boundary.shell_count(), 1);
    assert_eq!(boundary.inner_rings(0), 8..10);
    assert_eq!(boundary.inner_rings(1), 10..12);
    assert_eq!(boundary.inner_rings(6), 0..0);
    assert_eq!(boundary.trim(8, 0).edge, 12);
    assert_eq!(boundary.trim(9, 0).edge, 15);
    assert_eq!(boundary.trim(10, 0).edge, 13);
    assert_eq!(boundary.trim(11, 0).edge, 16);
    let offsets = TopologyOffsets::new(&boundary);
    let mut uses = [[0usize; 2]; 18];
    for index in 0..offsets.shell - offsets.coedges {
        let (ring, start, _) = TopologyOffsets::face_uses(&boundary, index);
        let owner = boundary.ring_owner(ring);
        if ring >= boundary.face_count() { assert!(boundary.inner_rings(owner).contains(&ring)); }
        let trim = boundary.trim(ring, index - start);
        let forward = trim.forward != boundary.face_flipped(owner);
        uses[trim.edge][usize::from(forward)] += 1;
    }
    assert_eq!(uses, [[1, 1]; 18]);
}
