//! 🔀 Paid merge of an ordered wall stream with the single admitted door.

use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress};
use std::mem::size_of;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OpaqueFaceKey { Wall(u32),Door(u32) }

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct DoorFaceMerge { pub wall_index:usize,pub door_emitted:bool,pub previous:Option<u32> }

impl DoorFaceMerge {
    /// 🔀 Emits one sorted key or idles with unchanged state when a grant is denied.
    pub fn advance(&mut self,wall:Option<u32>,door:u32,grant:RetainedCloneGrant)->Result<(Option<OpaqueFaceKey>,bool,RetainedCloneProgress),&'static str>{
        if wall.is_none() && self.door_emitted { return Ok((None,true,RetainedCloneProgress::default())); }
        let copy=size_of::<OpaqueFaceKey>()+size_of::<Self>();
        if grant.maximum_items<1 || grant.maximum_depth<1 || grant.maximum_copy_bytes<copy { return Ok((None,false,RetainedCloneProgress::default())); }
        if wall==Some(door) { return Err("door-duplicate-id"); }
        let key=if !self.door_emitted && wall.is_none_or(|id|door<id) { OpaqueFaceKey::Door(door) } else { OpaqueFaceKey::Wall(wall.ok_or("door-merge-state")?) };
        let id=match key { OpaqueFaceKey::Wall(id)|OpaqueFaceKey::Door(id)=>id };
        if self.previous.is_some_and(|previous|id<=previous) { return Err("opaque-ids-unordered"); }
        let next=match key { OpaqueFaceKey::Wall(_)=>Some(self.wall_index.checked_add(1).ok_or("opaque-index-overflow")?),OpaqueFaceKey::Door(_)=>None };
        self.previous=Some(id);
        if let Some(index)=next { self.wall_index=index; } else { self.door_emitted=true; }
        Ok((Some(key),false,RetainedCloneProgress { copied_items:1,copied_bytes:copy,..Default::default() }))
    }
}
