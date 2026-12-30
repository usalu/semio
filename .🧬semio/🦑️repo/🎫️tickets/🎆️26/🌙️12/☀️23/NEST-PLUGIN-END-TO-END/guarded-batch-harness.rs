#![allow(dead_code)]
mod protocol { pub trait Mutation<T> { type Diff; } pub trait OpBinary {} }
mod semio_os_store_one_item { pub struct ArtifactStoreOneItemFootprint; impl ArtifactStoreOneItemFootprint { pub fn for_gesture_iter<'a,S,O:'a>(_:impl Iterator<Item=&'a O>)->Result<(),String>{Ok(())} } }
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)] struct Key{part_id:String,copy:u32}
#[derive(Clone,Debug,PartialEq)] struct Nest2dPlacement{part_id:String,copy:u32,x:i32}
impl Nest2dPlacement{fn key(&self)->Key{Key{part_id:self.part_id.clone(),copy:self.copy}}}
#[derive(Clone,Debug,PartialEq)] struct Nest2dSnapshot{placements:Vec<Nest2dPlacement>}
#[derive(Clone,Debug)] struct Nest2dRefusal;impl Nest2dRefusal{fn new<A,B,C,D>(_:A,_:B,_:C,_:D)->Self{Self}}
struct Nest2dDiff;struct Op;impl protocol::Mutation<Nest2dSnapshot> for Op{type Diff=Nest2dDiff;}impl protocol::OpBinary for Op{}impl From<ChangePlacements> for Op{fn from(_:ChangePlacements)->Self{Self}}
fn placement<'a>(s:&'a Nest2dSnapshot,id:&str,copy:u32)->Option<&'a Nest2dPlacement>{s.placements.iter().find(|r|r.part_id==id&&r.copy==copy)}
fn validate_placement(_:&Nest2dSnapshot,_:&Nest2dPlacement)->Result<(),Nest2dRefusal>{Ok(())}
#[derive(Clone)] struct ChangePlacement{expected:Option<Nest2dPlacement>,replacement:Option<Nest2dPlacement>} #[derive(Clone)] struct ChangePlacements{changes:Vec<ChangePlacement>}
/* PRODUCTION_IMPLEMENTATION */
fn main(){let row=|copy,x|Nest2dPlacement{part_id:"a".into(),copy,x};let base=Nest2dSnapshot{placements:vec![row(0,0),row(1,10)]};let changes=base.placements.iter().map(|old|{let mut next=old.clone();next.x+=5;ChangePlacement{expected:Some(old.clone()),replacement:Some(next)}}).collect();let op=ChangePlacements{changes};let after=op.successor::<Op>(&base).unwrap();assert_eq!(op.inverse_leaf().successor::<Op>(&after).unwrap(),base);let mut raced=base.clone();raced.placements[1].x+=9;assert!(op.successor::<Op>(&raced).is_err());assert_eq!(raced.placements[0],base.placements[0]);let reversed=Nest2dSnapshot { placements: base.placements.iter().rev().cloned().collect() };assert_eq!(ChangePlacements{changes: vec![]}.successor::<Op>(&reversed).unwrap(),reversed);let row=reversed.placements[0].clone();assert_eq!(ChangePlacements{changes: vec![ChangePlacement { expected:Some(row.clone()),replacement:Some(row)}]}.successor::<Op>(&reversed).unwrap(),reversed);println!("guarded batch: atomic conflict and inverse passed");}
