//! 🌳️ Fold-owned AVL indexes retain native inline slots until independently granted retirement.
use semio_framework_value::retirement::RetireOwned;
use std::{borrow::Borrow, cmp::Ordering};
use semio_framework_value::{ValueError, ValueRefusalKind, retained_clone::{RetainedCloneGrant, RetainedCloneProgress}};
use semio_framework_value_persistent::{list::PagedList, list::PagedListRefusalKind};
#[path="👁️read/🦀️.rs"]
mod read;
pub use read::HistoryFoldIndexRead;
pub use read::HistoryFoldIndexMatch;

#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetainedClone)]
#[doc(hidden)]
pub struct FoldIndexNode<K, V> { entry: Option<(K,V)>, retired_entry:Option<(K,V)>, left: Option<usize>, right: Option<usize>, height: usize, count: usize }

/// 🗂️ Ordered fold facts own every arena slot and displaced key until exact retirement.
#[derive(Clone, Debug, semio_framework_value::RetainedClone)]
pub struct HistoryFoldIndex<K, V> { nodes: PagedList<FoldIndexNode<K,V>,{usize::MAX}>, root: Option<usize>, free_head:Option<usize>, displaced_keys: PagedList<K,{usize::MAX}>, mutation_epoch:u64 }
impl<K:Ord,V:PartialEq> PartialEq for HistoryFoldIndex<K,V>{fn eq(&self,other:&Self)->bool{self.len()==other.len()&&self.iter().eq(other.iter())}}
impl<K:Ord,V:Eq> Eq for HistoryFoldIndex<K,V>{}
impl<K,V> Default for HistoryFoldIndex<K,V> { fn default()->Self { Self { nodes: PagedList::empty(), root: None, free_head:None, displaced_keys: PagedList::empty(), mutation_epoch:0 } } }
impl<K,V> HistoryFoldIndex<K,V> {
    pub fn terminal_is_empty(&self)->bool {self.root.is_none()&&self.nodes.terminal_is_empty()&&self.displaced_keys.terminal_is_empty()}
}
impl<K:Ord,V> HistoryFoldIndex<K,V> {
    pub fn new()->Self { Self::default() }
    pub fn len(&self)->usize { self.count(self.root) }
    pub fn is_empty(&self)->bool { self.root.is_none() }
    /// 🪹️ Clears the logical root while retaining every original slot for explicit retirement.
    pub fn clear(&mut self){self.root=None;self.mark_mutation();}
    /// 🪹️ Physical emptiness includes every retained arena and displaced original key backing.
    /// 🪪️ Original occupied replacement, insertion and removal invalidate borrowed row continuations.
    pub fn mutation_epoch(&self)->u64{self.mutation_epoch}
    fn mark_mutation(&mut self){self.mutation_epoch=self.mutation_epoch.checked_add(1).expect("original index mutation epoch overflow");}
    fn height(&self,root:Option<usize>)->usize { root.map_or(0,|root|self.nodes[root].height) }
    fn count(&self,root:Option<usize>)->usize { root.map_or(0,|root|self.nodes[root].count) }
    fn refresh(&mut self,root:usize) { self.nodes[root].height=1+self.height(self.nodes[root].left).max(self.height(self.nodes[root].right)); self.nodes[root].count=1+self.count(self.nodes[root].left)+self.count(self.nodes[root].right); }
    fn rotate_left(&mut self,root:usize)->usize { let right=self.nodes[root].right.expect("right rotation member"); self.nodes[root].right=self.nodes[right].left; self.nodes[right].left=Some(root); self.refresh(root);self.refresh(right);right }
    fn rotate_right(&mut self,root:usize)->usize { let left=self.nodes[root].left.expect("left rotation member"); self.nodes[root].left=self.nodes[left].right;self.nodes[left].right=Some(root);self.refresh(root);self.refresh(left);left }
    fn balance(&mut self,root:usize)->usize { self.refresh(root);let left=self.height(self.nodes[root].left);let right=self.height(self.nodes[root].right);if left>right+1 { let child=self.nodes[root].left.unwrap();if self.height(self.nodes[child].right)>self.height(self.nodes[child].left){self.nodes[root].left=Some(self.rotate_left(child));}return self.rotate_right(root);}if right>left+1 {let child=self.nodes[root].right.unwrap();if self.height(self.nodes[child].left)>self.height(self.nodes[child].right){self.nodes[root].right=Some(self.rotate_right(child));}return self.rotate_left(root);}root }
    fn locate<Q:Ord+?Sized>(&self,key:&Q)->Option<usize> where K:Borrow<Q> { let mut root=self.root;while let Some(index)=root {let (candidate,_)=self.nodes[index].entry.as_ref().unwrap();match key.cmp(candidate.borrow()){Ordering::Less=>root=self.nodes[index].left,Ordering::Greater=>root=self.nodes[index].right,Ordering::Equal=>return Some(index)}}None }
    pub fn get<Q:Ord+?Sized>(&self,key:&Q)->Option<&V> where K:Borrow<Q> { self.locate(key).map(|index|&self.nodes[index].entry.as_ref().unwrap().1) }
    pub fn get_mut<Q:Ord+?Sized>(&mut self,key:&Q)->Option<&mut V> where K:Borrow<Q> { self.locate(key).map(|index|&mut self.nodes[index].entry.as_mut().unwrap().1) }
    /// 🗝️ Borrows the original stored key and value without creating an owned key.
    pub fn get_key_value<Q:Ord+?Sized>(&self,key:&Q)->Option<(&K,&V)> where K:Borrow<Q>{self.locate(key).map(|index|{let(key,value)=self.nodes[index].entry.as_ref().unwrap();(key,value)})}
    /// 🌱️ Retains a Copy key while a vacant row lazily admits its value.
    pub fn entry(&mut self,key:K)->HistoryFoldIndexEntry<'_ ,K,V> where K:Copy{let slot=self.locate(&key);HistoryFoldIndexEntry{owner:self,key,slot}}
    pub fn contains_key<Q:Ord+?Sized>(&self,key:&Q)->bool where K:Borrow<Q> { self.locate(key).is_some() }
    /// 🧭️ Quotes the same original AVL comparisons and borrowed page path as membership lookup.
    pub fn next_contains_depth_demand<Q:Ord+?Sized>(&self,key:&Q)->Result<usize,ValueError> where K:Borrow<Q>{
        let(mut root,mut comparisons,mut depth)=(self.root,0usize,0usize);
        while let Some(index)=root{comparisons=comparisons.checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::DepthLimit,"index membership comparison depth overflow"))?;let page=self.nodes.next_get_depth_demand(index).map_err(|error|index_page_refusal(error.kind,error.reason))?;depth=depth.max(comparisons.checked_add(page).and_then(|depth|depth.checked_add(1)).ok_or_else(||ValueError::literal(ValueRefusalKind::DepthLimit,"index membership page depth overflow"))?);let(candidate,_)=self.nodes[index].entry.as_ref().unwrap();match key.cmp(candidate.borrow()){Ordering::Less=>root=self.nodes[index].left,Ordering::Greater=>root=self.nodes[index].right,Ordering::Equal=>break}}
        Ok(depth)
    }
    /// 🪙️ Arena growth transfers ownership without copying original payload bytes.
    pub fn next_insert_copy_byte_demand(&self,_key:&K)->Result<usize,ValueError>{Ok(0)}
    /// 🏗️ Quotes one actual original metadata or payload backing allocation.
    pub fn next_insert_capacity_byte_demand<Q:Ord+?Sized>(&self,key:&Q,_copy:usize)->Result<usize,ValueError> where K:Borrow<Q>{if self.contains_key(key){self.displaced_keys.next_allocation_bytes()}else if self.free_head.is_some(){Ok(0)}else{self.nodes.next_allocation_bytes()}.map_err(|error|index_page_refusal(error.kind,error.reason))}
    /// 🍂️ Normal insertion retains every previously admitted original page.
    pub fn next_insert_release_byte_demand(&self,_key:&K)->Result<usize,ValueError>{Ok(0)}
    /// 📐️ Covers the actual AVL path and prospective original page ownership path.
    pub fn next_insert_depth_demand<Q:Ord+?Sized>(&self,key:&Q)->Result<usize,ValueError> where K:Borrow<Q>{let page=if self.contains_key(key){self.displaced_keys.next_reserve_depth_demand()}else if self.free_head.is_some(){Ok(0)}else{self.nodes.next_reserve_depth_demand()}.map_err(|error|index_page_refusal(error.kind,error.reason))?;self.height(self.root).checked_add(2).and_then(|tree|page.checked_add(1).map(|page|tree.max(page))).ok_or_else(||ValueError::literal(ValueRefusalKind::DepthLimit,"index insertion depth overflow"))}
    /// 🎫️ Admits one backing page while every original key and value remains in place.
    pub fn reserve_insert_step<Q:Ord+?Sized>(&mut self,key:&Q,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,(ValueError,RetainedCloneProgress)> where K:Borrow<Q>{self.reserve_insert_original(key,grant).result}
    /// ⏱️ Retains the defining page producer's exact work on success and refusal.
    pub fn reserve_insert_original<Q:Ord+?Sized>(&mut self,key:&Q,grant:RetainedCloneGrant)->semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress,(ValueError,RetainedCloneProgress)> where K:Borrow<Q>{
        let mut work=0;let result=(||{
        let empty=RetainedCloneProgress::default();
        let bytes=self.next_insert_capacity_byte_demand(key,grant.maximum_copy_bytes).map_err(|error|(error,empty))?;
        if bytes==0{return Ok(empty)}
        if grant.maximum_items==0{return Err((ValueError::literal(ValueRefusalKind::WorkLimit,"index reservation requires one admitted item"),empty))}
        if grant.maximum_depth<self.next_insert_depth_demand(key).map_err(|error|(error,empty))?{return Err((ValueError::literal(ValueRefusalKind::DepthLimit,"index reservation exceeds admitted depth"),empty))}
        if grant.maximum_capacity_bytes<bytes{return Err((ValueError::literal(ValueRefusalKind::OwnershipLimit,"index backing exceeds admitted capacity"),empty))}
        let result=if self.contains_key(key){self.displaced_keys.reserve_one_cold(grant.maximum_capacity_bytes)}else{self.nodes.reserve_one_cold(grant.maximum_capacity_bytes)};
        match result{Ok(progress)=>{work=progress.work;Ok(RetainedCloneProgress{copied_items:usize::from(progress.progressed),retained_capacity_bytes:progress.allocated_bytes,..empty})},Err(error)=>{work=error.work;Err((index_page_refusal(error.kind,error.reason),RetainedCloneProgress{copied_items:usize::from(error.allocated_bytes!=0),retained_capacity_bytes:error.allocated_bytes,..empty}))}}
        })();semio_framework_value::RetainedWorkOutcome{result,work:u128::from(work)}
    }
    /// 🪴️ Transfers one incoming original row only into independently admitted backing.
    pub fn insert_reserved(&mut self,key:K,value:V,grant:RetainedCloneGrant)->Result<(Option<V>,RetainedCloneProgress),(ValueError,K,V)>{
        if grant.maximum_items==0{return Err((ValueError::literal(ValueRefusalKind::WorkLimit,"index insertion requires one admitted item"),key,value))}
        let depth=match self.next_insert_depth_demand(&key){Ok(depth)=>depth,Err(error)=>return Err((error,key,value))};
        if grant.maximum_depth<depth{return Err((ValueError::literal(ValueRefusalKind::DepthLimit,"index insertion exceeds admitted depth"),key,value))}
        let reserved=if self.contains_key(&key){self.displaced_keys.has_reserved_slot()}else{self.free_head.is_some()||self.nodes.has_reserved_slot()};
        if !reserved{return Err((ValueError::literal(ValueRefusalKind::OwnershipLimit,"index insertion requires an admitted backing slot"),key,value))}
        let(root,previous)=self.insert_at(self.root,key,value);self.root=Some(root);Ok((previous,RetainedCloneProgress{copied_items:1,..Default::default()}))
    }

    fn has_vacant_batch_backing(&self, count: usize) -> bool {
        let unused = self.nodes.capacity() - self.nodes.len();
        let mut free = self.free_head;
        for _ in unused..count {
            let Some(slot) = free else { return false; };
            free = self.nodes[slot].left;
        }
        true
    }

    /// 📐️ Quotes the next backing step or the bounded vacant batch commit.
    pub fn vacant_batch_demand(&self, count: usize) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        let depth = self.height(self.root).saturating_add(count).saturating_add(1);
        if self.has_vacant_batch_backing(count) {
            return Ok(semio_framework_value::RetirementDemand { depth, ..Default::default() });
        }
        let value_error = |error: semio_framework_value_persistent::list::PagedListError| index_page_refusal(error.kind, error.reason);
        Ok(semio_framework_value::RetirementDemand {
            capacity_bytes: self.nodes.next_capacity_allocation_bytes(usize::MAX).map_err(value_error)?.unwrap_or_default(),
            copy_bytes: self.nodes.next_capacity_copy_byte_demand(usize::MAX).map_err(value_error)?,
            depth: depth.max(self.nodes.next_capacity_depth_demand(usize::MAX).map_err(value_error)?),
            ..Default::default()
        })
    }

    /// 🧰️ Advances only the next funded page toward a complete vacant batch.
    pub fn reserve_vacant_batch(&mut self, count: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        use semio_framework_value_persistent::list::{PagedListReservationFailure, PagedListReservationOutcome};
        if self.has_vacant_batch_backing(count) { return Ok(None); }
        let result = self.nodes.reserve_capacity_one_funded(usize::MAX, effect).result;
        match result {
            Ok(PagedListReservationOutcome::Denied) => Ok(Some(Default::default())),
            Ok(PagedListReservationOutcome::Ready(progress)) => Ok(Some(progress)),
            Err(PagedListReservationFailure::Work(error)) => Err(error),
            Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => Err(index_page_refusal(error.kind, error.reason)
                .with_retained_progress(RetainedCloneProgress { copied_items: usize::from(error.allocated_bytes != 0), copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() })),
        }
    }

    /// 🪴️ Commits preadmitted vacant rows together, preserving every input on refusal.
    pub fn insert_vacant_batch_reserved(&mut self, rows: &mut [Option<(K, V)>], grant: RetainedCloneGrant) -> Result<RetainedCloneProgress, ValueError> {
        let count = rows.len();
        for (i, row) in rows.iter().enumerate() {
            let (key, _) = row.as_ref().ok_or_else(|| ValueError::invariant("original batch row is missing"))?;
            if self.contains_key(key) || rows[..i].iter().flatten().any(|(other, _)| other == key) {
                return Err(ValueError::invariant("original batch requires distinct vacant index keys"));
            }
        }
        if !self.has_vacant_batch_backing(count) || grant.maximum_depth < self.height(self.root).saturating_add(count).saturating_add(1) || grant.maximum_items == 0 {
            return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "original batch insertion exceeds the admitted rows"));
        }
        for row in rows {
            let (key, value) = row.take().expect("admitted batch row");
            let (root, _) = self.insert_at(self.root, key, value);
            self.root = Some(root);
        }
        Ok(RetainedCloneProgress { copied_items: 1, ..Default::default() })
    }

    pub fn vacant_pair_demand(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        self.vacant_batch_demand(2)
    }

    pub fn reserve_vacant_pair(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        self.reserve_vacant_batch(2, effect)
    }

    pub fn insert_vacant_pair_reserved(&mut self, rows: [(K, V); 2], grant: RetainedCloneGrant) -> Result<RetainedCloneProgress, (ValueError, [(K, V); 2])> {
        let mut rows = rows.map(Some);
        self.insert_vacant_batch_reserved(&mut rows, grant)
            .map_err(|error| (error, rows.map(|row| row.expect("refused pair row"))))
    }

    fn insert_at(&mut self,root:Option<usize>,key:K,value:V)->(usize,Option<V>) { let Some(root)=root else {self.mark_mutation();let node=FoldIndexNode{entry:Some((key,value)),retired_entry:None,left:None,right:None,height:1,count:1};let index=if let Some(index)=self.free_head{self.free_head=self.nodes[index].left;self.nodes[index]=node;index}else{let index=self.nodes.len();self.nodes.push(node);index};return(index,None)};let order=key.cmp(&self.nodes[root].entry.as_ref().unwrap().0);let previous=match order {Ordering::Less=>{let(child,previous)=self.insert_at(self.nodes[root].left,key,value);self.nodes[root].left=Some(child);previous},Ordering::Greater=>{let(child,previous)=self.insert_at(self.nodes[root].right,key,value);self.nodes[root].right=Some(child);previous},Ordering::Equal=>{self.mark_mutation();self.displaced_keys.push(key);return(root,Some(std::mem::replace(&mut self.nodes[root].entry.as_mut().unwrap().1,value)));}};(self.balance(root),previous) }
    pub fn insert(&mut self,key:K,value:V)->Option<V> { let(root,previous)=self.insert_at(self.root,key,value);self.root=Some(root);previous }
    pub fn get_or_insert(&mut self,key:K,value:V)->&mut V { if let Some(index)=self.locate(&key){self.displaced_keys.push(key);return &mut self.nodes[index].entry.as_mut().unwrap().1;}let index=self.free_head.unwrap_or(self.nodes.len());let(root,_)=self.insert_at(self.root,key,value);self.root=Some(root);&mut self.nodes[index].entry.as_mut().unwrap().1 }
    fn detach_first(&mut self,root:usize)->(Option<usize>,usize) {if let Some(left)=self.nodes[root].left {let(next,first)=self.detach_first(left);self.nodes[root].left=next;(Some(self.balance(root)),first)}else{(self.nodes[root].right,root)}}
    fn detach_last(&mut self,root:usize)->(Option<usize>,usize) {if let Some(right)=self.nodes[root].right {let(next,last)=self.detach_last(right);self.nodes[root].right=next;(Some(self.balance(root)),last)}else{(self.nodes[root].left,root)}}
    fn remove_at<Q:Ord+?Sized>(&mut self,root:Option<usize>,key:&Q)->(Option<usize>,Option<(K,V)>) where K:Borrow<Q> { let Some(root)=root else{return(None,None)};let order=key.cmp(self.nodes[root].entry.as_ref().unwrap().0.borrow());match order {Ordering::Less=>{let(next,entry)=self.remove_at(self.nodes[root].left,key);self.nodes[root].left=next;(Some(self.balance(root)),entry)},Ordering::Greater=>{let(next,entry)=self.remove_at(self.nodes[root].right,key);self.nodes[root].right=next;(Some(self.balance(root)),entry)},Ordering::Equal=>self.detach_entry(root)} }
    fn vacate_slot(&mut self,index:usize){self.nodes[index].left=self.free_head;self.nodes[index].right=None;self.nodes[index].count=0;self.nodes[index].height=0;self.free_head=Some(index)}
    fn detach_entry(&mut self,root:usize)->(Option<usize>,Option<(K,V)>) {self.mark_mutation();let entry=self.nodes[root].entry.take();let next=match(self.nodes[root].left,self.nodes[root].right){(None,right)=>right,(left,None)=>left,(left,Some(right))=>{let(next,successor)=self.detach_first(right);self.nodes[successor].left=left;self.nodes[successor].right=next;Some(self.balance(successor))}};self.vacate_slot(root);(next,entry)}
    fn remove_rank_at(&mut self,root:Option<usize>,rank:usize)->(Option<usize>,Option<(K,V)>) {let Some(root)=root else{return(None,None)};let left=self.count(self.nodes[root].left);match rank.cmp(&left){Ordering::Less=>{let(next,entry)=self.remove_rank_at(self.nodes[root].left,rank);self.nodes[root].left=next;(Some(self.balance(root)),entry)},Ordering::Greater=>{let(next,entry)=self.remove_rank_at(self.nodes[root].right,rank-left-1);self.nodes[root].right=next;(Some(self.balance(root)),entry)},Ordering::Equal=>self.detach_entry(root)}}
    /// 🎟️ Counts original arena slots, including holes, without collecting a key directory.
    pub fn slot_count(&self)->usize {self.nodes.len()}
    /// ⛔️ Borrows one exact original arena slot without scanning its siblings.
    pub fn slot_entry(&self,index:usize)->Option<(&K,&V)>{self.nodes.get(index)?.entry.as_ref().map(|(key,value)|(key,value))}
    /// 🧗️ Quotes the existing original page path before a borrowed slot access without AVL comparisons.
    pub fn next_slot_depth_demand(&self,index:usize)->Result<usize,ValueError>{self.nodes.next_get_depth_demand(index).map_err(|error|index_page_refusal(error.kind,error.reason))}
    /// 🎛️ Mutates one exact original arena row without constructing a directory.
    pub fn slot_entry_mut(&mut self,index:usize)->Option<(&K,&mut V)>{self.nodes.get_mut(index)?.entry.as_mut().map(|(key,value)|(&*key,value))}
    /// 📏️ Bounds the live AVL removal path while keeping the original selected slot borrowed.
    pub fn next_extract_slot_depth_demand(&self,index:usize)->Result<usize,ValueError>{if self.nodes.get(index).is_none_or(|node|node.entry.is_none()){return Ok(0)}self.height(self.root).checked_add(2).ok_or_else(||ValueError::literal(ValueRefusalKind::DepthLimit,"index extraction depth overflow"))}
    /// 🧲️ Examines one original slot and transfers its original row without allocation or cloning.
    pub fn extract_slot_if(&mut self,index:usize,keep:impl FnOnce(&K,&V)->bool)->Option<(K,V)> {
        let (key,value)=self.nodes.get(index)?.entry.as_ref()?;if keep(key,value){return None;}
        if self.locate(key)!=Some(index){self.mark_mutation();let entry=self.nodes[index].entry.take();self.vacate_slot(index);return entry;}
        let mut root=self.root;let mut rank=0;
        while let Some(cursor)=root {let left=self.count(self.nodes[cursor].left);match key.cmp(&self.nodes[cursor].entry.as_ref().unwrap().0){Ordering::Less=>root=self.nodes[cursor].left,Ordering::Greater=>{rank+=left+1;root=self.nodes[cursor].right;},Ordering::Equal=>{rank+=left;break;}}}
        let (root,entry)=self.remove_rank_at(self.root,rank);self.root=root;entry
    }
    /// 🪦️ Retains one removed original row in its already admitted native slot until owner retirement.
    pub fn retire_slot_if(&mut self,index:usize,keep:impl FnOnce(&K,&V)->bool,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>{
        let empty=RetainedCloneProgress::default();
        if grant.maximum_items==0{return Ok(empty);}
        let Some(node)=self.nodes.get(index)else{return Ok(empty)};
        if node.retired_entry.is_some(){return Ok(empty);}
        let depth=self.next_slot_depth_demand(index)?.max(self.next_extract_slot_depth_demand(index)?);
        if grant.maximum_depth<depth{return Ok(empty);}
        let Some((key,value))=node.entry.as_ref()else{return Ok(RetainedCloneProgress{copied_items:1,..empty})};
        if keep(key,value){return Ok(RetainedCloneProgress{copied_items:1,..empty});}
        let copied_bytes=size_of::<(K,V)>();
        if grant.maximum_copy_bytes<copied_bytes{return Ok(empty);}
        let free=self.free_head;
        let original=self.extract_slot_if(index,|_,_|false).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"retained native slot lost its original row"))?;
        self.free_head=free;
        self.nodes[index].left=None;
        self.nodes[index].retired_entry=Some(original);
        Ok(RetainedCloneProgress{copied_items:1,copied_bytes,..empty})
    }
    /// 👁️ Borrows the exact active or retired original payload without allocating a projection.
    pub fn retained_slot_entry(&self,index:usize)->Option<(&K,&V)>{let node=self.nodes.get(index)?;node.entry.as_ref().or(node.retired_entry.as_ref()).map(|(key,value)|(key,value))}

    /// ➖️ Transfers the original key and value while retaining every arena backing allocation.
    pub fn remove_entry<Q:Ord+?Sized>(&mut self,key:&Q)->Option<(K,V)> where K:Borrow<Q> {let(root,entry)=self.remove_at(self.root,key);self.root=root;entry}
    pub fn remove<Q:Ord+?Sized>(&mut self,key:&Q)->Option<V> where K:Borrow<Q> {self.remove_entry(key).map(|(key,value)|{self.displaced_keys.push(key);value})}
    pub fn pop_first(&mut self)->Option<(K,V)> {let(root,index)=self.detach_first(self.root?);self.root=root;self.mark_mutation();let entry=self.nodes[index].entry.take();self.vacate_slot(index);entry}
    /// 🪵️ Transfers the original greatest-key row while retaining its native arena slot.
    pub fn pop_last(&mut self)->Option<(K,V)> {let(root,index)=self.detach_last(self.root?);self.root=root;self.mark_mutation();let entry=self.nodes[index].entry.take();self.vacate_slot(index);entry}
    /// 🔎️ Borrows the existing rank path without copying preceding keys or manufacturing a source loan.
    /// 🔢️ Quotes the comparisons and original page reads of one ordered member.
    pub fn next_rank_depth_demand(&self, mut rank: usize) -> Result<usize, ValueError> {
        let (mut root, mut comparisons, mut depth) = (self.root, 0usize, 1usize);
        while let Some(index) = root {
            comparisons += 1;
            let page = self.next_slot_depth_demand(index)?;
            let node = &self.nodes[index];
            let left = self.count(node.left);
            let child_page = node.left.map(|child| self.next_slot_depth_demand(child)).transpose()?.unwrap_or(0);
            depth = depth.max(comparisons.saturating_add(page.max(child_page)).saturating_add(1));
            match rank.cmp(&left) {
                Ordering::Less => root = node.left,
                Ordering::Equal => break,
                Ordering::Greater => { rank -= left + 1; root = node.right; }
            }
        }
        Ok(depth)
    }

    pub fn ranked(&self,mut rank:usize)->Option<(&K,&V)> {let mut root=self.root;while let Some(index)=root{let left=self.count(self.nodes[index].left);if rank<left{root=self.nodes[index].left;}else if rank==left{let(key,value)=self.nodes[index].entry.as_ref().unwrap();return Some((key,value));}else{rank-=left+1;root=self.nodes[index].right;}}None}
    /// 🔎️ Borrows the next strictly greater key without allocating a range cursor.
    pub fn first_entry_after<Q:Ord+?Sized>(&self,key:&Q)->Option<(&K,&V)> where K:Borrow<Q> {let mut root=self.root;let mut candidate=None;while let Some(index)=root{let(entry,_)=self.nodes[index].entry.as_ref().unwrap();if entry.borrow()>key{candidate=Some(index);root=self.nodes[index].left;}else{root=self.nodes[index].right;}}candidate.map(|index|{let(key,value)=self.nodes[index].entry.as_ref().unwrap();(key,value)})}
    pub fn iter(&self)->HistoryFoldIndexIter<'_,K,V> { HistoryFoldIndexIter { owner:self, ranks:0..self.len() } }

    pub fn keys(&self)->impl DoubleEndedIterator<Item=&K>+ExactSizeIterator {self.iter().map(|(key,_)|key)}
    pub fn values(&self)->impl DoubleEndedIterator<Item=&V>+ExactSizeIterator {self.iter().map(|(_,value)|value)}
    /// 🔃️ Borrows live values in original arena order without a copied key directory.
    pub fn slot_values_mut(&mut self)->impl Iterator<Item=&mut V> {self.nodes.iter_mut().filter_map(|node|node.entry.as_mut().map(|(_,value)|value))}
    /// 🪨️ Borrows each live original key and mutable value in native arena order.
    pub fn slot_entries_mut(&mut self)->impl Iterator<Item=(&K,&mut V)>{self.nodes.iter_mut().filter_map(|node|node.entry.as_mut().map(|(key,value)|(&*key,value)))}
}
/// 🚦️ Preserves the defining native page refusal without allocating diagnostic prose.
fn index_page_refusal(kind:PagedListRefusalKind,reason:&'static str)->ValueError{ValueError::literal(match kind{PagedListRefusalKind::OwnershipLimit=>ValueRefusalKind::OwnershipLimit,PagedListRefusalKind::AllocationFailed=>ValueRefusalKind::AllocationFailed,PagedListRefusalKind::InvariantViolated=>ValueRefusalKind::InvariantViolated},reason)}
/// 🌿️ A lazy Copy-key lookup keeps the original index borrowed until its value is available.
pub struct HistoryFoldIndexEntry<'a,K:Ord+Copy,V>{owner:&'a mut HistoryFoldIndex<K,V>,key:K,slot:Option<usize>}
impl<'a,K:Ord+Copy,V> HistoryFoldIndexEntry<'a,K,V>{
    /// 🍃️ Mutates only an existing value while preserving the same source row.
    pub fn and_modify(self,update:impl FnOnce(&mut V))->Self{if let Some(slot)=self.slot{update(&mut self.owner.nodes[slot].entry.as_mut().unwrap().1)}self}
    /// 🌼️ Invokes the constructor only for an actually vacant original row.
    pub fn or_insert_with(self,create:impl FnOnce()->V)->&'a mut V{let slot=match self.slot{Some(slot)=>slot,None=>{let slot=self.owner.free_head.unwrap_or(self.owner.nodes.len());let(root,previous)=self.owner.insert_at(self.owner.root,self.key,create());assert!(previous.is_none(),"vacant original row already occupied");self.owner.root=Some(root);slot}};&mut self.owner.nodes[slot].entry.as_mut().unwrap().1}
    /// 🌾️ Creates an empty value only when the original row is vacant.
    pub fn or_default(self)->&'a mut V where V:Default{self.or_insert_with(V::default)}
}
/// 📇️ Sorted live entry traversal borrows the original arena without allocation.
pub struct HistoryFoldIndexIter<'a,K,V>{owner:&'a HistoryFoldIndex<K,V>,ranks:std::ops::Range<usize>}
impl<'a,K:Ord,V> Iterator for HistoryFoldIndexIter<'a,K,V>{type Item=(&'a K,&'a V);fn next(&mut self)->Option<Self::Item>{self.ranks.next().and_then(|rank|self.owner.ranked(rank))}fn size_hint(&self)->(usize,Option<usize>){self.ranks.size_hint()}}
impl<K:Ord,V> DoubleEndedIterator for HistoryFoldIndexIter<'_,K,V>{fn next_back(&mut self)->Option<Self::Item>{self.ranks.next_back().and_then(|rank|self.owner.ranked(rank))}}
impl<K:Ord,V> ExactSizeIterator for HistoryFoldIndexIter<'_,K,V>{}
impl<'a,K:Ord,V> IntoIterator for &'a HistoryFoldIndex<K,V>{type Item=(&'a K,&'a V);type IntoIter=HistoryFoldIndexIter<'a,K,V>;fn into_iter(self)->Self::IntoIter{self.iter()}}

impl<K:Ord,V> FromIterator<(K,V)> for HistoryFoldIndex<K,V>{fn from_iter<T:IntoIterator<Item=(K,V)>>(entries:T)->Self{let mut index=Self::new();for(key,value)in entries{index.insert(key,value);}index}}
impl<K:Ord,V,const N:usize> From<[(K,V);N]> for HistoryFoldIndex<K,V>{fn from(entries:[(K,V);N])->Self{entries.into_iter().collect()}}
impl<K:Ord,V> Extend<(K,V)> for HistoryFoldIndex<K,V>{fn extend<T:IntoIterator<Item=(K,V)>>(&mut self,entries:T){for(key,value)in entries{self.insert(key,value);}}}
/// 🔢️ Original sorted ranks selected by borrowed bounds without a copied directory.
impl<K:Ord,V> HistoryFoldIndex<K,V> {
    pub fn first_key_value(&self)->Option<(&K,&V)> { self.ranked(0) }
    fn bound_rank(&self,bound:std::ops::Bound<&K>,upper:bool)->usize {
        use std::ops::Bound;
        let (key,equal_before)=match bound {Bound::Unbounded=>return if upper{self.len()}else{0},Bound::Included(key)=>(key,upper),Bound::Excluded(key)=>(key,!upper)};
        let mut root=self.root;let mut rank=0;
        while let Some(index)=root {let node=&self.nodes[index];let candidate=&node.entry.as_ref().unwrap().0;let order=candidate.cmp(key);if order==Ordering::Less || (order==Ordering::Equal && equal_before) {rank+=self.count(node.left)+1;root=node.right;}else{root=node.left;}}
        rank
    }
    pub fn range<R:std::ops::RangeBounds<K>>(&self,bounds:R)->HistoryFoldIndexIter<'_,K,V> {
        let start=self.bound_rank(bounds.start_bound(),false);let end=self.bound_rank(bounds.end_bound(),true);
        HistoryFoldIndexIter {owner:self,ranks:start..end.max(start)}
    }
}
impl<K:Ord+Borrow<Q>,V,Q:Ord+?Sized> std::ops::Index<&Q> for HistoryFoldIndex<K,V> {type Output=V;fn index(&self,key:&Q)->&V {self.get(key).expect("ordered original key")}}

/// 📦️ Moves original entries while retaining the same arena backing and displaced keys.
pub struct HistoryFoldIndexIntoIter<K:Ord,V> { owner:HistoryFoldIndex<K,V> }
impl<K:Ord,V> Iterator for HistoryFoldIndexIntoIter<K,V> {type Item=(K,V);fn next(&mut self)->Option<Self::Item>{self.owner.pop_first()}fn size_hint(&self)->(usize,Option<usize>){let len=self.owner.len();(len,Some(len))}}
impl<K:Ord,V> ExactSizeIterator for HistoryFoldIndexIntoIter<K,V>{}
impl<K:Ord,V> IntoIterator for HistoryFoldIndex<K,V> {type Item=(K,V);type IntoIter=HistoryFoldIndexIntoIter<K,V>;fn into_iter(self)->Self::IntoIter{HistoryFoldIndexIntoIter{owner:self}}}
impl<K:Ord+RetireOwned,V:RetireOwned> RetireOwned for HistoryFoldIndexIntoIter<K,V> {type RetirementCursor=<HistoryFoldIndex<K,V> as RetireOwned>::RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor{self.owner.retirement_seed()}fn retirement_birth_bytes(&self)->Option<usize>{self.owner.retirement_birth_bytes()}fn controlled_retirement_supported()->bool{HistoryFoldIndex::<K,V>::controlled_retirement_supported()}}

impl<V:semio_framework_value::ToValue> semio_framework_value::ToValue for HistoryFoldIndex<String,V> {
    fn to_value(&self)->semio_framework_value::DslValue {semio_framework_value::DslValue::Object(self.iter().map(|(key,value)|(key.clone(),value.to_value())).collect())}
}
impl<V:semio_framework_value::FromValue> semio_framework_value::FromValue for HistoryFoldIndex<String,V> {
    fn from_value(value:semio_framework_value::DslValue)->Result<Self,ValueError> {
        let mut index=Self::new();for(key,value)in value.into_object()? {if index.contains_key(&key){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"duplicate ordered key"));}index.insert(key,V::from_value(value)?);}Ok(index)
    }
    fn from_value_controlled(value:&semio_framework_value::DslValue,control:&mut semio_framework_value::NativeDecodeControl<'_>)->Result<Self,ValueError>{control.scoped_depth(64,|control|control.scoped_stage(|control|{
        let entries=value.object_controlled(control)?;control.begin_stage(entries.len())?;
        let mut index=<Self as semio_framework_value::FromValue>::guard_decoded(Self::new());
        for(key,value)in entries{
            control.charge(std::mem::size_of::<FoldIndexNode<String,V>>())?;
            let key=control.copy_text(key)?;
            let value=V::from_value_controlled(value,control)?;
            index.get_mut().insert(key,value);
            control.step()?;
        }
        Ok(index.take())
    }))}
    fn default_value_controlled(control:&mut semio_framework_value::NativeDecodeControl<'_>)->Result<Self,ValueError>{control.checkpoint()?;Ok(Self::new())}
    fn retire_decoded(self){for(_,value)in self{V::retire_decoded(value)}}
}
impl<K:Ord+serde::Serialize,V:serde::Serialize> serde::Serialize for HistoryFoldIndex<K,V> {
    fn serialize<S:serde::Serializer>(&self,serializer:S)->Result<S::Ok,S::Error> {use serde::ser::SerializeMap;let mut map=serializer.serialize_map(Some(self.len()))?;for(key,value)in self{map.serialize_entry(key,value)?;}map.end()}
}
impl<'de,K:Ord+serde::Deserialize<'de>,V:serde::Deserialize<'de>> serde::Deserialize<'de> for HistoryFoldIndex<K,V> {
    fn deserialize<D:serde::Deserializer<'de>>(deserializer:D)->Result<Self,D::Error> {
        struct Visitor<K,V>(std::marker::PhantomData<(K,V)>);
        impl<'de,K:Ord+serde::Deserialize<'de>,V:serde::Deserialize<'de>> serde::de::Visitor<'de> for Visitor<K,V>{type Value=HistoryFoldIndex<K,V>;fn expecting(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{f.write_str("an original ordered map")}fn visit_map<A:serde::de::MapAccess<'de>>(self,mut access:A)->Result<Self::Value,A::Error>{let mut index=HistoryFoldIndex::new();while let Some((key,value))=access.next_entry()?{if index.insert(key,value).is_some(){return Err(serde::de::Error::custom("duplicate ordered key"));}}Ok(index)}}
        deserializer.deserialize_map(Visitor(std::marker::PhantomData))
    }
}

impl<K:RetireOwned,V:RetireOwned> RetireOwned for FoldIndexNode<K,V>{type RetirementCursor=semio_framework_value::retirement_fields_type!(Option<(K,V)>,Option<(K,V)>,Option<usize>,Option<usize>,usize,usize);fn retirement_seed(self)->Self::RetirementCursor{semio_framework_value::retirement_fields_seed!(self.entry,self.retired_entry,self.left,self.right,self.height,self.count)}fn controlled_retirement_supported()->bool{K::controlled_retirement_supported()&&V::controlled_retirement_supported()}}
impl<K:RetireOwned,V:RetireOwned> RetireOwned for HistoryFoldIndex<K,V>{
    fn retirement_cold_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(0)}
    type RetirementCursor=semio_framework_value::retirement_fields_type!(PagedList<FoldIndexNode<K,V>,{usize::MAX}>,Option<usize>,Option<usize>,PagedList<K,{usize::MAX}>,u64);fn retirement_seed(self)->Self::RetirementCursor{semio_framework_value::retirement_fields_seed!(self.nodes,self.root,self.free_head,self.displaced_keys,self.mutation_epoch)}fn controlled_retirement_supported()->bool{K::controlled_retirement_supported()&&V::controlled_retirement_supported()}}

/// 🧺️ Owns arbitrary original membership keys in the same retained ordered arena.
#[derive(Clone,Debug,PartialEq,Eq, semio_framework_value::RetainedClone)]
pub struct HistoryFoldSet<K:Ord>(pub HistoryFoldIndex<K,()>);
impl<K:Ord> Default for HistoryFoldSet<K>{fn default()->Self{Self(HistoryFoldIndex::default())}}
impl<K:Ord> HistoryFoldSet<K>{
    pub fn new()->Self{Self::default()}
    pub fn len(&self)->usize{self.0.len()}
    pub fn is_empty(&self)->bool{self.0.is_empty()}
    pub fn terminal_is_empty(&self)->bool{self.0.terminal_is_empty()}
    pub fn insert(&mut self,key:K)->bool{self.0.insert(key,()).is_none()}
    /// ➡️ Uses the same original index copy authority for membership insertion.
    pub fn next_insert_copy_byte_demand(&self,key:&K)->Result<usize,ValueError>{self.0.next_insert_copy_byte_demand(key)}
    /// 🔜️ Prices only the next actual original membership backing page.
    pub fn next_insert_capacity_byte_demand(&self,key:&K,copy:usize)->Result<usize,ValueError>{self.0.next_insert_capacity_byte_demand(key,copy)}
    /// 🍂️ Preserves every old membership backing during insertion.
    pub fn next_insert_release_byte_demand(&self,key:&K)->Result<usize,ValueError>{self.0.next_insert_release_byte_demand(key)}
    /// 📐️ Carries the same live tree and admitted page depth requirement.
    pub fn next_insert_depth_demand<Q:Ord+?Sized>(&self,key:&Q)->Result<usize,ValueError> where K:Borrow<Q>{self.0.next_insert_depth_demand(key)}
    /// 🎟️ Admits one original membership page under the unchanged supplied wallet.
    pub fn reserve_insert_step<Q:Ord+?Sized>(&mut self,key:&Q,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,(ValueError,RetainedCloneProgress)> where K:Borrow<Q>{self.0.reserve_insert_step(key,grant)}
    /// 🪴️ Places the exact incoming key in the original funded slot or returns it unchanged.
    pub fn insert_reserved(&mut self,key:K,grant:RetainedCloneGrant)->Result<(bool,RetainedCloneProgress),(ValueError,K)>{self.0.insert_reserved(key,(),grant).map(|(previous,receipt)|(previous.is_none(),receipt)).map_err(|(error,key,())|(error,key))}

    pub fn contains<Q:Ord+?Sized>(&self,key:&Q)->bool where K:Borrow<Q>{self.0.contains_key(key)}
    /// ⏭️ Carries the same original membership comparisons and page lookup depth unchanged.
    pub fn next_contains_depth_demand<Q:Ord+?Sized>(&self,key:&Q)->Result<usize,ValueError> where K:Borrow<Q>{self.0.next_contains_depth_demand(key)}
    pub fn get<Q:Ord+?Sized>(&self,key:&Q)->Option<&K> where K:Borrow<Q>{self.0.get_key_value(key).map(|(key,())|key)}
    pub fn remove<Q:Ord+?Sized>(&mut self,key:&Q)->bool where K:Borrow<Q>{self.0.remove(key).is_some()}
    pub fn take<Q:Ord+?Sized>(&mut self,key:&Q)->Option<K> where K:Borrow<Q>{self.0.remove_entry(key).map(|(key,())|key)}
    pub fn pop_first(&mut self)->Option<K>{self.0.pop_first().map(|(key,())|key)}
    pub fn pop_last(&mut self)->Option<K>{self.0.pop_last().map(|(key,())|key)}
    pub fn first(&self)->Option<&K>{self.0.first_key_value().map(|(key,())|key)}
    pub fn last(&self)->Option<&K>{self.0.keys().next_back()}
    pub fn iter(&self)->HistoryFoldSetIter<'_,K>{HistoryFoldSetIter{entries:self.0.iter()}}
    pub fn range<R:std::ops::RangeBounds<K>>(&self,bounds:R)->HistoryFoldSetIter<'_,K>{HistoryFoldSetIter{entries:self.0.range(bounds)}}
    /// ⌨️ Removes live membership while retaining every original key and arena allocation.
    pub fn clear(&mut self){self.0.clear();}
}
/// 👀️ Borrows original live membership keys in either ordered direction.
pub struct HistoryFoldSetIter<'a,K>{entries:HistoryFoldIndexIter<'a,K,()>}
impl<'a,K:Ord> Iterator for HistoryFoldSetIter<'a,K>{type Item=&'a K;fn next(&mut self)->Option<Self::Item>{self.entries.next().map(|(key,())|key)}fn size_hint(&self)->(usize,Option<usize>){self.entries.size_hint()}}
impl<K:Ord> DoubleEndedIterator for HistoryFoldSetIter<'_,K>{fn next_back(&mut self)->Option<Self::Item>{self.entries.next_back().map(|(key,())|key)}}
impl<K:Ord> ExactSizeIterator for HistoryFoldSetIter<'_,K>{}
impl<'a,K:Ord> IntoIterator for &'a HistoryFoldSet<K>{type Item=&'a K;type IntoIter=HistoryFoldSetIter<'a,K>;fn into_iter(self)->Self::IntoIter{self.iter()}}
impl<K:Ord> FromIterator<K> for HistoryFoldSet<K>{fn from_iter<T:IntoIterator<Item=K>>(keys:T)->Self{Self(keys.into_iter().map(|key|(key,())).collect())}}
impl<K:Ord> Extend<K> for HistoryFoldSet<K>{fn extend<T:IntoIterator<Item=K>>(&mut self,keys:T){for key in keys{self.insert(key);}}}
impl<K:Ord,const N:usize> From<[K;N]> for HistoryFoldSet<K>{fn from(keys:[K;N])->Self{keys.into_iter().collect()}}
/// 📤️ Moves original membership keys while retaining the same source arena.
pub struct HistoryFoldSetIntoIter<K:Ord>{entries:HistoryFoldIndexIntoIter<K,()>}
impl<K:Ord> Iterator for HistoryFoldSetIntoIter<K>{type Item=K;fn next(&mut self)->Option<Self::Item>{self.entries.next().map(|(key,())|key)}fn size_hint(&self)->(usize,Option<usize>){self.entries.size_hint()}}
impl<K:Ord> ExactSizeIterator for HistoryFoldSetIntoIter<K>{}
impl<K:Ord> IntoIterator for HistoryFoldSet<K>{type Item=K;type IntoIter=HistoryFoldSetIntoIter<K>;fn into_iter(self)->Self::IntoIter{HistoryFoldSetIntoIter{entries:self.0.into_iter()}}}
impl<K:RetireOwned+Ord> RetireOwned for HistoryFoldSet<K>{type RetirementCursor=<HistoryFoldIndex<K,()> as RetireOwned>::RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor{self.0.retirement_seed()}fn retirement_birth_bytes(&self)->Option<usize>{self.0.retirement_birth_bytes()}fn controlled_retirement_supported()->bool{K::controlled_retirement_supported()}}
impl<K:RetireOwned+Ord> RetireOwned for HistoryFoldSetIntoIter<K>{type RetirementCursor=<HistoryFoldIndex<K,()> as RetireOwned>::RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor{self.entries.retirement_seed()}fn retirement_birth_bytes(&self)->Option<usize>{self.entries.retirement_birth_bytes()}fn controlled_retirement_supported()->bool{K::controlled_retirement_supported()}}
impl<K:Ord+serde::Serialize> serde::Serialize for HistoryFoldSet<K>{fn serialize<S:serde::Serializer>(&self,serializer:S)->Result<S::Ok,S::Error>{use serde::ser::SerializeSeq;let mut sequence=serializer.serialize_seq(Some(self.len()))?;for key in self{sequence.serialize_element(key)?;}sequence.end()}}
impl<'de,K:Ord+serde::Deserialize<'de>> serde::Deserialize<'de> for HistoryFoldSet<K>{fn deserialize<D:serde::Deserializer<'de>>(deserializer:D)->Result<Self,D::Error>{<Vec<K> as serde::Deserialize>::deserialize(deserializer).map(|keys|keys.into_iter().collect())}}

/// 🌲️ String-keyed fold indexes render as JSON objects in sorted key order; ordinal access walks the live sorted ranks.
impl<K:AsRef<str>+Ord+Sync+'static,V:semio_framework_pack_json::ArtifactCanonicalJsonTree> semio_framework_pack_json::ArtifactCanonicalJsonTree for HistoryFoldIndex<K,V> {
    fn canonical_tree_node(&self)->Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>,ValueError>{Ok(semio_framework_pack_json::ArtifactCanonicalJsonNode::Object(self.len()))}
    fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn semio_framework_pack_json::ArtifactCanonicalJsonTree,ValueError>{self.iter().nth(ordinal).map(|(_,value)|value as&dyn semio_framework_pack_json::ArtifactCanonicalJsonTree).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"canonical fold index ordinal is absent"))}
    fn canonical_tree_key(&self,ordinal:usize)->Result<semio_framework_pack_json::ArtifactCanonicalJsonText<'_>,ValueError>{self.iter().nth(ordinal).map(|(key,_)|semio_framework_pack_json::ArtifactCanonicalJsonText::from(key.as_ref())).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"canonical fold index key is absent"))}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

#[path="🪴️insert/🦀️.rs"]
mod original_insertion;
pub use original_insertion::HistoryFoldIndexInsert;

#[cfg(test)]
#[path="🧪️tests/🔁️decode/🦀️.rs"]
mod decode_tests;
