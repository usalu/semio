#![allow(private_interfaces)]
use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone,Debug,PartialEq)] struct Nest2dPlacement{part_id:String,copy:u32,stock_id:String,stock_copy:u32,pose:i32,pinned:bool}
struct Nest2dSnapshot{placements:Vec<Nest2dPlacement>}
pub fn reconcile_drag_rows(document: &Nest2dSnapshot, origin: &[Nest2dPlacement], rows: &mut Vec<Nest2dPlacement>) {
    let expected: BTreeMap<_, _> = origin.iter().map(|row| ((row.part_id.as_str(), row.copy), row)).collect();
    let authored: BTreeMap<_, _> = {
        let held: BTreeSet<_> = rows.iter().map(|row| (row.part_id.as_str(), row.copy)).collect();
        document.placements.iter().filter_map(|row| {
            let key = (row.part_id.as_str(), row.copy);
            held.contains(&key).then_some((key, row))
        }).collect()
    };
    let count = rows.len();
    rows.retain_mut(|row| {
        let key = (row.part_id.as_str(), row.copy);
        let current = authored.get(&key).copied();
        let same = match (expected.get(&key).copied(), current) {
            (None, None) => true,
            (Some(before), Some(now)) => before.stock_id == now.stock_id && before.stock_copy == now.stock_copy && before.pose == now.pose,
            _ => false,
        };
        row.pinned = current.is_some_and(|row| row.pinned);
        same
    });
    if rows.len() != count { rows.clear(); }
}
fn main(){let row=|copy|Nest2dPlacement{part_id:"a".into(),copy,stock_id:"s".into(),stock_copy:0,pose:0,pinned:false};let origin=vec![row(0),row(1)];let mut doc=Nest2dSnapshot{placements:origin.clone()};doc.placements[0].pinned=true;let mut held=origin.clone();reconcile_drag_rows(&doc,&origin,&mut held);assert_eq!(held.len(),2);assert!(held[0].pinned);doc.placements[1].pose=7;let mut held=origin.clone();reconcile_drag_rows(&doc,&origin,&mut held);assert!(held.is_empty());let doc=Nest2dSnapshot{placements:vec![row(0)]};let mut held=vec![row(0),row(2)];reconcile_drag_rows(&doc,&origin[..1],&mut held);assert_eq!(held.len(),2);let mut peer=doc;peer.placements.push(row(2));let mut held=vec![row(0),row(2)];reconcile_drag_rows(&peer,&origin[..1],&mut held);assert!(held.is_empty());println!("group drag: peer conflict abort, pin preservation and solver-only guards passed");}
