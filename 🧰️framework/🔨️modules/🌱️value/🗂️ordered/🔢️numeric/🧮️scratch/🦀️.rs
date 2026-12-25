//! 🔢️ Paged mutable AVL indexes for fixed-width scratch keys and retained physical ownership.
use semio_framework_value_persistent::list::{PagedList, PagedListError};
use crate::retirement::RetireOwned;
use std::cmp::Ordering;
#[path="🧵️insert/🦀️.rs"]
mod retained_insert;
pub use retained_insert::NumericInsertCursor;
#[path="🎟️work/🦀️.rs"]
mod work_insert;
pub use work_insert::{NumericWorkInsertCursor,NumericWorkRemoveCursor};
#[path="🧺️set/🦀️.rs"]
mod set;
pub use set::{NumericSet,NumericSetIter};

#[doc(hidden)]
pub struct Node<K,V>{key:K,value:Option<V>,generation:u64,count_generation:u64,pub count:usize,height:u8,left:Option<usize>,right:Option<usize>,parent:Option<usize>}
impl<K:RetireOwned,V:RetireOwned> RetireOwned for Node<K,V>{
 type RetirementCursor=crate::retirement_fields_type!(K,Option<V>,u64,u64,usize,u8,Option<usize>,Option<usize>,Option<usize>);
 fn retirement_element_copy_bytes()->usize{let plain=|bytes:usize,size:usize|bytes!=0||size==0;if !std::mem::needs_drop::<Self>()&&plain(K::retirement_element_copy_bytes(),std::mem::size_of::<K>())&&plain(V::retirement_element_copy_bytes(),std::mem::size_of::<V>()){std::mem::size_of::<Self>()}else{0}}
 fn retirement_seed(self)->Self::RetirementCursor{crate::retirement_fields_seed!(self.key,self.value,self.generation,self.count_generation,self.count,self.height,self.left,self.right,self.parent)}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(std::mem::size_of::<Self::RetirementCursor>())}
 fn controlled_retirement_supported()->bool{K::controlled_retirement_supported()&&V::controlled_retirement_supported()}
}

/// 🌳️ Retains tombstones and backing pages while live-key operations remain logarithmic.
pub struct NumericIndex<K,V>{nodes:PagedList<Node<K,V>,{usize::MAX}>,#[doc(hidden)] pub root:Option<usize>,generation:u64}
impl<K,V> Default for NumericIndex<K,V>{fn default()->Self{Self{nodes:PagedList::empty(),root:None,generation:1}}}
impl<K:Copy+Ord,V> NumericIndex<K,V>{
 pub fn new()->Self{Self::default()}
 fn node(&self,index:usize)->&Node<K,V>{self.nodes.get(index).unwrap()}
 fn node_mut(&mut self,index:usize)->&mut Node<K,V>{self.nodes.get_mut(index).unwrap()}
 pub fn height(&self,index:Option<usize>)->u8{index.map_or(0,|i|self.node(i).height)}
 pub fn count(&self,index:Option<usize>)->usize{index.map_or(0,|i|{let n=self.node(i);if n.count_generation==self.generation{n.count}else{0}})}
 pub fn find(&self,key:&K)->Option<usize>{let mut current=self.root;while let Some(index)=current{let node=self.node(index);match key.cmp(&node.key){Ordering::Less=>current=node.left,Ordering::Greater=>current=node.right,Ordering::Equal=>return Some(index)}}None}
 fn update(&mut self,index:usize){let n=self.node(index);let (left,right,alive)=(n.left,n.right,n.generation==self.generation&&n.value.is_some());let count=self.count(left)+self.count(right)+usize::from(alive);let height=1+self.height(left).max(self.height(right));let generation=self.generation;let n=self.node_mut(index);n.count=count;n.count_generation=generation;n.height=height;}
 fn replace_child(&mut self,parent:Option<usize>,before:usize,after:usize){if let Some(parent)=parent{let n=self.node_mut(parent);if n.left==Some(before){n.left=Some(after)}else{n.right=Some(after)}}else{self.root=Some(after)}self.node_mut(after).parent=parent;}
 fn rotate_left(&mut self,index:usize)->usize{let (parent,right)={let n=self.node(index);(n.parent,n.right.unwrap())};let middle=self.node(right).left;self.replace_child(parent,index,right);self.node_mut(index).right=middle;if let Some(middle)=middle{self.node_mut(middle).parent=Some(index)}self.node_mut(right).left=Some(index);self.node_mut(index).parent=Some(right);self.update(index);self.update(right);right}
 fn rotate_right(&mut self,index:usize)->usize{let (parent,left)={let n=self.node(index);(n.parent,n.left.unwrap())};let middle=self.node(left).right;self.replace_child(parent,index,left);self.node_mut(index).left=middle;if let Some(middle)=middle{self.node_mut(middle).parent=Some(index)}self.node_mut(left).right=Some(index);self.node_mut(index).parent=Some(left);self.update(index);self.update(left);left}
 fn repair(&mut self,mut current:Option<usize>){while let Some(index)=current{self.update(index);let (left,right)={let n=self.node(index);(n.left,n.right)};let balance=self.height(left) as i16-self.height(right) as i16;let top=if balance>1{let child=left.unwrap();if self.height(self.node(child).left)<self.height(self.node(child).right){self.rotate_left(child);}self.rotate_right(index)}else if balance< -1{let child=right.unwrap();if self.height(self.node(child).right)<self.height(self.node(child).left){self.rotate_right(child);}self.rotate_left(index)}else{index};current=self.node(top).parent;}}
 pub fn len(&self)->usize{self.count(self.root)}
 pub fn is_empty(&self)->bool{self.len()==0}
 pub fn stored_keys(&self)->usize{self.nodes.len()}
 pub fn entry_at_rank(&self,mut rank:usize)->Option<(&K,&V)>{let mut current=self.root;while let Some(index)=current{let node=self.node(index);let left=self.count(node.left);if rank<left{current=node.left;continue}rank-=left;if node.generation==self.generation{if let Some(value)=node.value.as_ref(){if rank==0{return Some((&node.key,value))}rank-=1;}}current=node.right;}None}
 pub fn get(&self,key:&K)->Option<&V>{let n=self.node(self.find(key)?);if n.generation==self.generation{n.value.as_ref()}else{None}}
 pub fn get_mut(&mut self,key:&K)->Option<&mut V>{let index=self.find(key)?;let generation=self.generation;let n=self.node_mut(index);if n.generation==generation{n.value.as_mut()}else{None}}
 pub fn contains_key(&self,key:&K)->bool{self.get(key).is_some()}
 pub fn next_allocation_bytes(&self)->Result<usize,PagedListError>{self.nodes.next_allocation_bytes()}
 /// 🎟️ Quotes structural copy, backing capacity and traversal depth from the original paged owner.
 pub fn next_reserve_demand(&self)->Result<crate::RetirementDemand,PagedListError>{Ok(crate::RetirementDemand{copy_bytes:self.nodes.next_reserve_copy_byte_demand()?,capacity_bytes:self.nodes.next_allocation_bytes()?,release_bytes:0,depth:self.nodes.next_reserve_depth_demand()?})}
 /// 🪪️ Passes the original caller grant to one physical page reservation and returns its exact receipt.
 pub fn reserve_one_funded(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<semio_framework_value_persistent::list::PagedListReservationOutcome<crate::RetainedCloneProgress>,semio_framework_value_persistent::list::PagedListReservationFailure>{self.nodes.reserve_one_funded(effect)}
 pub fn reserve_one(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<semio_framework_value_persistent::list::PagedListReservationOutcome,semio_framework_value_persistent::list::PagedListReservationFailure>{self.nodes.reserve_one(effect)}
 pub fn insert_reserved(&mut self,key:K,value:V)->Result<Option<V>,(K,V)>{self.place(key,value,true)}
 fn place(&mut self,key:K,value:V,reserved:bool)->Result<Option<V>,(K,V)>{
  let mut parent=None;let mut current=self.root;while let Some(index)=current{match key.cmp(&self.node(index).key){Ordering::Equal=>{let generation=self.generation;let n=self.node_mut(index);let previous=n.value.replace(value);let previous=if n.generation==generation{previous}else{None};n.generation=generation;self.repair(Some(index));return Ok(previous)},order=>{parent=Some(index);current=if order==Ordering::Less{self.node(index).left}else{self.node(index).right}}}}
  if reserved&&!self.nodes.has_reserved_slot(){return Err((key,value))}let index=self.nodes.len();let node=Node{key,value:Some(value),generation:self.generation,count_generation:self.generation,count:1,height:1,left:None,right:None,parent};if reserved{self.nodes.push_reserved(node).unwrap_or_else(|_|unreachable!());}else{self.nodes.push(node);}if let Some(parent)=parent{if key<self.node(parent).key{self.node_mut(parent).left=Some(index)}else{self.node_mut(parent).right=Some(index)}}else{self.root=Some(index)}self.repair(parent);Ok(None)
 }
 pub fn insert(&mut self,key:K,value:V)->Option<V>{self.place(key,value,false).unwrap_or_else(|_|unreachable!())}
 pub fn get_or_insert_default(&mut self,key:K)->&mut V where V:Default{if !self.contains_key(&key){assert!(self.insert(key,V::default()).is_none(),"non-copy numeric value reset refused");}self.get_mut(&key).unwrap()}
 pub fn remove(&mut self,key:&K)->Option<V>{let index=self.find(key)?;if self.node(index).generation!=self.generation{return None}let value=self.node_mut(index).value.take();self.repair(Some(index));value}
 pub fn pop_first(&mut self)->Option<(K,V)>{let mut current=self.root?;if self.count(Some(current))==0{return None}loop{let n=self.node(current);if self.count(n.left)>0{current=n.left.unwrap();continue}if n.generation==self.generation&&n.value.is_some(){let key=n.key;return self.remove(&key).map(|value|(key,value))}current=n.right.unwrap();}}
}
impl<K:Copy+Ord,V:Copy> NumericIndex<K,V>{
 pub fn reset(&mut self){self.generation=self.generation.checked_add(1).expect("numeric scratch generation exhausted");}
 pub fn terminal_is_empty(&self)->bool{self.nodes.terminal_is_empty()}
 pub fn next_close_release_byte_demand(&self)->Result<usize,PagedListError>{if self.nodes.is_empty(){self.nodes.next_release_allocation_bytes()}else{Ok(0)}}
 pub fn next_close_copy_byte_demand(&self)->usize{if self.nodes.is_empty(){0}else{size_of::<Node<K,V>>()}}
 /// 📐️ Quotes disposal of one scalar record or its next empty backing page.
 pub fn next_close_demand(&self)->Result<crate::RetirementDemand,PagedListError>{
  if self.nodes.is_empty(){self.nodes.next_release_demand()}else{Ok(crate::RetirementDemand{copy_bytes:size_of::<Node<K,V>>(),depth:1,..Default::default()})}
 }
 /// ❄️ Disposes of one scalar record or its next empty page through the caller’s effect.
 pub fn close_copy_step(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkOutcome<semio_framework_value_persistent::list::PagedListReleaseOutcome,semio_framework_value_persistent::list::PagedListReleaseFailure>{
  use semio_framework_value_persistent::list::{PagedListProgress,PagedListReleaseFailure,PagedListReleaseOutcome};let grant=effect.grant();
  if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<self.next_close_copy_byte_demand()||effect.maximum_work_units()==0{return crate::RetainedWorkOutcome{result:Ok(PagedListReleaseOutcome::Denied),work:0}}
  if self.nodes.is_empty(){return self.nodes.release_empty_page(effect)}
  let before=effect.performed_work();let performed=effect.performed(1);let work=effect.performed_work().saturating_sub(before);
  match performed{Ok(true)=>{},Ok(false)=>return crate::RetainedWorkOutcome{result:Err(PagedListReleaseFailure::Work(crate::ValueError::literal(crate::ValueRefusalKind::WorkLimit,"numeric scratch disposal exceeded its original work"))),work},Err(error)=>return crate::RetainedWorkOutcome{result:Err(PagedListReleaseFailure::Work(error)),work}}
  self.root=None;self.nodes.pop();crate::RetainedWorkOutcome{result:Ok(PagedListReleaseOutcome::Ready(PagedListProgress{progressed:true,..Default::default()})),work}
 }
}
impl<K: Copy + Ord, V: Copy> NumericIndex<K, V> {
    /// 📏️ Quotes the scalar tail or actual next released backing page.
    pub fn retire_copy_demand(&self) -> Result<crate::RetirementDemand, crate::ValueError> {
        if self.nodes.is_empty() { return Ok(self.nodes.next_release_demand()?); }
        let mut demand = self.nodes.pop_source_demand()?;
        if self.root.is_some() { demand.copy_bytes += size_of::<Option<usize>>(); }
        Ok(demand)
    }
}

impl<K: Copy + Ord, V: Copy> NumericIndex<K, V> {
    /// ♻️ Returns one scalar tail or one empty page under original Work.
    pub fn retire_copy_step(&mut self, effect: &mut crate::RetainedAllocationEffect<'_>) -> Result<crate::RetainedCloneProgress, crate::ValueError> {
        use semio_framework_value_persistent::list::{PagedListReleaseFailure, PagedListReleaseOutcome};
        let demand = self.retire_copy_demand()?;
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_release_bytes < demand.release_bytes || grant.maximum_depth < demand.depth {
            return Ok(Default::default());
        }
        if self.nodes.is_empty() {
            return match self.nodes.release_empty_page(effect).result {
                Ok(PagedListReleaseOutcome::Denied) => Ok(Default::default()),
                Ok(PagedListReleaseOutcome::Ready(progress)) => Ok(crate::RetainedCloneProgress {
                    copied_items: usize::from(progress.progressed),
                    copied_bytes: if progress.progressed { demand.copy_bytes } else { 0 },
                    released_bytes: progress.released_allocation_bytes,
                    ..Default::default()
                }),
                Err(PagedListReleaseFailure::Work(error)) => Err(error),
                Err(PagedListReleaseFailure::Release(error)) => Err(error.into()),
            };
        }
        let root_bytes = if self.root.is_some() { size_of::<Option<usize>>() } else { 0 };
        let work = self.nodes.pop_source_work_demand()? + u64::from(root_bytes != 0);
        if effect.remaining_work_units()? < work { return Ok(Default::default()); }
        if root_bytes != 0 && !effect.performed(1)? { return Ok(Default::default()); }
        let child = crate::RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - root_bytes, ..grant };
        let mut tail = None;
        let mut progress = self.nodes.pop_source_step(&mut tail, &mut effect.nested(child)).result?.progress();
        if tail.is_some() {
            self.root = None;
            progress.copied_bytes += root_bytes;
        }
        Ok(progress)
    }
}

/// 🔎️ Stores the current node of a read-only lookup in one exclusively driven index.
#[derive(Clone, Copy)]
pub struct NumericCopyLookup<K> { key: K, current: Option<usize>, settled: bool }

impl<K: Copy + Ord> NumericCopyLookup<K> {
    /// 📏️ Quotes the next node visit and its scalar result before reading either.
    pub fn demand<V: Copy>(&self, index: &NumericIndex<K, V>) -> Result<crate::RetirementDemand, crate::ValueError> {
        if self.settled { return Err(crate::ValueError::invariant("numeric lookup was already settled")); }
        let depth = match self.current {
            Some(current) => index.nodes.next_get_depth_demand(current)?,
            None => 1,
        };
        Ok(crate::RetirementDemand {
            copy_bytes: 2 * size_of::<Option<usize>>() + size_of::<Option<V>>(),
            depth,
            ..Default::default()
        })
    }

    /// 🛶️ Visits at most one node, returning a copied value or the end of the search distinctly from a pending turn.
    pub fn advance<V: Copy>(
        &mut self,
        index: &NumericIndex<K, V>,
        effect: &mut crate::RetainedAllocationEffect<'_>,
    ) -> Result<(Option<Option<V>>, crate::RetainedCloneProgress), crate::ValueError> {
        let demand = self.demand(index)?;
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_depth < demand.depth {
            return Ok((None, Default::default()));
        }
        let work = match self.current {
            Some(current) => 4 + index.nodes.get_source_work_demand(current)?,
            None => 1,
        };
        if !effect.performed(work)? { return Ok((None, Default::default())); }
        let result = if let Some(current) = self.current {
            let node = index.node(current);
            match self.key.cmp(&node.key) {
                Ordering::Less => { self.current = node.left; None }
                Ordering::Greater => { self.current = node.right; None }
                Ordering::Equal => {
                    self.current = None;
                    Some(if node.generation == index.generation { node.value } else { None })
                }
            }
        } else {
            Some(None)
        };
        self.settled = result.is_some();
        Ok((result, crate::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
}

impl<K: Copy + Ord, V: Copy> NumericIndex<K, V> {
    /// 🧭️ Starts a resumable read while the caller owns the index without intervening mutations.
    pub fn begin_copy_lookup(&self, key: K) -> NumericCopyLookup<K> { NumericCopyLookup { key, current: self.root, settled: false } }
}

impl<K:RetireOwned,V:RetireOwned> RetireOwned for NumericIndex<K,V>{
 type RetirementCursor=crate::retirement_fields_type!(PagedList<Node<K,V>,{usize::MAX}>,Option<usize>,u64);
 fn retirement_seed(self)->Self::RetirementCursor{crate::retirement_fields_seed!(self.nodes,self.root,self.generation)}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(std::mem::size_of::<Self::RetirementCursor>())}
 fn retirement_cold_bytes(&self)->Option<usize>{self.nodes.retirement_cold_bytes()}
 fn controlled_retirement_supported()->bool{K::controlled_retirement_supported()&&V::controlled_retirement_supported()}
}


#[cfg(test)]#[path="🎟️reservation/🧪️tests/🦀️.rs"]mod reservation_tests;
