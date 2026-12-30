//! 🧪 Neutral sorted-face vector and denied-grant tests.

use super::*;

#[test]
fn merges_door_between_wall_ids_without_unpaid_progress() {
    let full=RetainedCloneGrant { maximum_items:1,maximum_copy_bytes:1024,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1 };
    let walls=[10,30]; let mut work=DoorFaceMerge::default(); let mut output=Vec::new();
    loop {
        let wall=walls.get(work.wall_index).copied();
        if wall.is_none() && work.door_emitted { break; }
        let before=work;
        let (row,done,receipt)=work.advance(wall,20,RetainedCloneGrant{maximum_items:0,..full}).unwrap();
        assert_eq!((row,done,receipt),(None,false,Default::default())); assert_eq!(work,before);
        let (row,done,receipt)=work.advance(wall,20,full).unwrap();
        if done { break; }
        assert_eq!(receipt.copied_items,1); output.push(row.unwrap());
    }
    assert_eq!(output,[OpaqueFaceKey::Wall(10),OpaqueFaceKey::Door(20),OpaqueFaceKey::Wall(30)]);
}
