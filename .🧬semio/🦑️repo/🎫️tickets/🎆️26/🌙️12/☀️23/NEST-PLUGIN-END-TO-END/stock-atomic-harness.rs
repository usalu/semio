mod protocol { pub trait Mutation<T> { type Diff; } pub trait OpBinary {} }
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)] struct Key { part_id:String, copy:u32 }
#[derive(Clone,Debug,PartialEq)] struct Nest2dPlacement { part_id:String, copy:u32, stock_id:String, stock_copy:u32, x:i32 }
impl Nest2dPlacement { fn key(&self)->Key {Key{part_id:self.part_id.clone(),copy:self.copy}} }
#[derive(Clone,Debug,PartialEq)] struct Stock {id:String, quantity:u32, label:String}
#[derive(Clone,Debug,PartialEq)] struct Nest2dSnapshot {stock:Vec<Stock>,placements:Vec<Nest2dPlacement>}
#[derive(Clone,Debug)] struct Nest2dRefusal; impl Nest2dRefusal {fn new<A,B,C,D>(_:A,_:B,_:C,_:D)->Self {Self}}
struct Nest2dDiff; struct Op; impl protocol::Mutation<Nest2dSnapshot> for Op {type Diff=Nest2dDiff;} impl protocol::OpBinary for Op {} impl From<SetStockQuantity> for Op { fn from(_:SetStockQuantity)->Self { Self } }
mod support {use super::*; pub fn missing_stock(_: &str)->Nest2dRefusal {Nest2dRefusal}}
fn stock<'a>(s:&'a Nest2dSnapshot,id:&str)->Option<&'a Stock>{s.stock.iter().find(|r|r.id==id)}
fn placement<'a>(s:&'a Nest2dSnapshot,id:&str,copy:u32)->Option<&'a Nest2dPlacement>{s.placements.iter().find(|r|r.part_id==id&&r.copy==copy)}
fn validate_stock(s:&Stock)->Result<(),Nest2dRefusal>{if s.quantity==0 {Err(Nest2dRefusal)}else{Ok(())}}
fn validate_placement(s:&Nest2dSnapshot,r:&Nest2dPlacement)->Result<(),Nest2dRefusal>{if stock(s,&r.stock_id).is_some_and(|x|r.stock_copy<x.quantity){Ok(())}else{Err(Nest2dRefusal)}}
#[derive(Clone)] struct SetStockQuantity {id:String,expected:u32,quantity:u32,restore:Vec<Nest2dPlacement>,expected_pruned:Option<Vec<Nest2dPlacement>>}
impl SetStockQuantity {
    fn inverse_leaf(&self, base: &Nest2dSnapshot) -> Self {
        let pruned = base.placements.iter().filter(|row| row.stock_id == self.id && row.stock_copy >= self.quantity).cloned().collect();
        let mut restored = self.restore.clone();
        restored.sort_by_key(|row| row.key());
        Self { id: self.id.clone(), expected: self.quantity, quantity: self.expected, restore: if self.quantity < self.expected { pruned } else { Vec::new() }, expected_pruned: (self.quantity > self.expected).then_some(restored) }
    }
fn check_budget<T>(&self,_:&Nest2dSnapshot)->Result<(),String>{Ok(())}
    pub fn successor<Op>(&self, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal>
    where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetStockQuantity> {
        let conflict = || Nest2dRefusal::new("mutation.conflict", "stock quantity or placements changed", "Materialanzahl oder Platzierungen wurden geändert", self.id.clone());
        let old = stock(base, &self.id).ok_or_else(|| support::missing_stock(&self.id))?;
        if old.quantity != self.expected || (!self.restore.is_empty() && self.quantity <= self.expected) || (self.expected_pruned.is_some() && self.quantity >= self.expected) { return Err(conflict()); }
        if let Some(expected) = &self.expected_pruned {
            let mut expected = expected.clone();
            expected.sort_by_key(|row| row.key());
            let actual: Vec<_> = base.placements.iter().filter(|row| row.stock_id == self.id && row.stock_copy >= self.quantity).cloned().collect();
            if expected != actual { return Err(conflict()); }
        }
        let mut next = base.clone();
        let row = next.stock.iter_mut().find(|row| row.id == self.id).unwrap();
        row.quantity = self.quantity;
        validate_stock(row)?;
        let mut keys = std::collections::BTreeSet::new();
        for row in &self.restore {
            let key = row.key();
            if row.stock_id != self.id || row.stock_copy < self.expected || row.stock_copy >= self.quantity || !keys.insert(key.clone()) || placement(base, &key.part_id, key.copy).is_some() { return Err(conflict()); }
            validate_placement(&next, row)?;
        }
        if self.expected != self.quantity {
            self.check_budget::<Op>(base).map_err(|reason| Nest2dRefusal::new("mutation.limit", format!("quantity edit cannot be recorded: {reason}"), format!("Anzahländerung kann nicht gespeichert werden: {reason}"), self.id.clone()))?;
            next.placements.retain(|row| row.stock_id != self.id || row.stock_copy < self.quantity);
            next.placements.extend(self.restore.iter().cloned());
            next.placements.sort_by_key(|row| row.key());
        }
        Ok(next)
    }
}
fn main(){
 let row=Nest2dPlacement{part_id:"p".into(),copy:0,stock_id:"s".into(),stock_copy:1,x:4};
 let base=Nest2dSnapshot{stock:vec![Stock{id:"s".into(),quantity:2,label:"peer".into()}],placements:vec![row.clone()]};
 let shrink=SetStockQuantity{id:"s".into(),expected:2,quantity:1,restore:vec![],expected_pruned:None};
 let after=shrink.successor::<Op>(&base).unwrap(); assert_eq!(after.stock[0].label,"peer");assert!(after.placements.is_empty());
 let undo=shrink.inverse_leaf(&base); assert_eq!(undo.successor::<Op>(&after).unwrap(),base);
 let mut collision=after.clone();let mut other=row.clone();other.stock_copy=0;collision.placements.push(other);assert!(undo.successor::<Op>(&collision).is_err());assert_eq!(collision.stock[0].quantity,1);
 let redo=undo.inverse_leaf(&after);assert_eq!(redo.successor::<Op>(&base).unwrap(),after);let mut changed=base.clone();changed.placements[0].x=5;assert!(redo.successor::<Op>(&changed).is_err());
 let grow=SetStockQuantity{id:"s".into(),expected:2,quantity:3,restore:vec![],expected_pruned:None};let grown=grow.successor::<Op>(&base).unwrap();let mut occupied=grown.clone();let mut peer=row.clone();peer.copy=1;peer.stock_copy=2;occupied.placements.push(peer);assert!(grow.inverse_leaf(&base).successor::<Op>(&occupied).is_err());
 println!("atomic quantity successor: restore, collision, guarded redo, concurrent addition passed");
}
