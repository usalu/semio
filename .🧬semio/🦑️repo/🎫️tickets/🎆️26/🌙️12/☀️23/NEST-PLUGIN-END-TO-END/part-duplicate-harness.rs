use std::collections::{BTreeMap,BTreeSet};
const DUPLICATE_OFFSET_MM:f64=10.0;
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)] struct Nest2dInstanceKey {part_id:String,copy:u32}
#[derive(Clone,Debug)] struct Pose{x:f64,y:f64}
#[derive(Clone,Debug)] struct Nest2dPlacement {part_id:String,copy:u32,pose:Pose,pinned:bool}
impl Nest2dPlacement {fn key(&self)->Nest2dInstanceKey{Nest2dInstanceKey{part_id:self.part_id.clone(),copy:self.copy}}}
#[derive(Clone)] struct Part{id:String,quantity:u32}
struct Nest2dSnapshot {parts:Vec<Part>,placements:Vec<Nest2dPlacement>}
fn part<'a>(s:&'a Nest2dSnapshot,id:&str)->Option<&'a Part>{s.parts.iter().find(|x|x.id==id)}
struct SetPartQuantity{id:String,expected:u32,quantity:u32,restore:Vec<Nest2dPlacement>,expected_pruned:Option<Vec<Nest2dPlacement>>}
enum Nest2dMutation{SetPartQuantity(SetPartQuantity)}
pub fn parse_instance(target: &str) -> Option<Nest2dInstanceKey> {
    let (part, copy) = target.rsplit_once('#')?;
    Some(Nest2dInstanceKey { part_id: part.to_string(), copy: copy.parse().ok()? })
}
fn translated(placement: &Nest2dPlacement, dx: f64, dy: f64) -> Nest2dPlacement {
    let mut next = placement.clone();
    next.pose.x += dx;
    next.pose.y += dy;
    next
}
pub fn duplicate(document: &Nest2dSnapshot, ids: &[String]) -> Vec<Nest2dMutation> {
    let mut by_part: BTreeMap<String, BTreeSet<u32>> = BTreeMap::new();
    for key in ids.iter().filter_map(|id| parse_instance(id)) {
        if part(document, &key.part_id).is_some_and(|row| key.copy < row.quantity) {
            by_part.entry(key.part_id).or_default().insert(key.copy);
        }
    }
    let displayed: BTreeMap<_, _> = document.placements.iter().map(|row| (row.key(), row)).collect();
    by_part.into_iter().filter_map(|(id, copies)| {
        let found = part(document, &id)?;
        let count = u32::try_from(copies.len()).ok()?;
        let quantity = found.quantity.checked_add(count)?;
        let restore = copies.into_iter().enumerate().filter_map(|(index, source)| {
            let key = Nest2dInstanceKey { part_id: id.clone(), copy: source };
            displayed.get(&key).map(|row| {
                let mut copy = translated(row, DUPLICATE_OFFSET_MM, DUPLICATE_OFFSET_MM);
                copy.copy = found.quantity + index as u32;
                copy.pinned = false;
                copy
            })
        }).collect();
        Some(Nest2dMutation::SetPartQuantity(SetPartQuantity { id, expected: found.quantity, quantity, restore, expected_pruned: None }))
    }).collect()
}
fn main(){let doc=Nest2dSnapshot{parts:vec![Part{id:"a".into(),quantity:3}],placements:vec![Nest2dPlacement{part_id:"a".into(),copy:0,pose:Pose{x:77.0,y:0.0},pinned:false}]};let ops=duplicate(&doc,&["a#0".into(),"a#2".into()]);let [Nest2dMutation::SetPartQuantity(edit)]=ops.as_slice() else {panic!("expected one op")};assert_eq!((&edit.id,edit.expected,edit.quantity),(&"a".to_string(),3,5));assert_eq!(edit.restore.len(),1);assert_eq!((edit.restore[0].copy,edit.restore[0].pose.x),(3,87.0));assert!(edit.expected_pruned.is_none());println!("duplicate: live preview pose and waiting copy passed");}
