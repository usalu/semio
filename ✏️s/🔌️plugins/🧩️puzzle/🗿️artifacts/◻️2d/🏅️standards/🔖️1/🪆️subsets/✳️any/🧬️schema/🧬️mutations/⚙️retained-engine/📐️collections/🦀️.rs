//! Mutation-neutral row operations, preserving the original row projection identities.
use super::{Puzzle2dDiff, Puzzle2dSnapshot, Ref, Text};
use crate::standards::v1::subsets::any::schema::diff::Puzzle2dEdgeRemoval;
use crate::standards::v1::subsets::any::schema::records::{Puzzle2dNode, Puzzle2dTargetRegion};
use std::{collections::TryReserveError, mem::size_of};

pub mod nodes {
    use super::*;
    pub fn base_row<'a>(s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,Puzzle2dNode>{s.project(1,|s|&s.nodes).project(at,move|v|v.get(at).expect("admitted original row"))}
}
pub mod regions {
    use super::*;
    pub fn base_row<'a>(s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,Puzzle2dTargetRegion>{s.project(3,|s|&s.target_regions).project(at,move|v|v.get(at).expect("admitted original row"))}
}
pub mod edges {
    use super::*;
    pub const fn rem_bytes()->usize{size_of::<Puzzle2dEdgeRemoval>()}
    pub fn open_rem_n(d:&mut Puzzle2dDiff,n:usize)->Result<usize,TryReserveError>{
        let delta=d.edges.get_or_insert_with(Default::default);
        delta.removed.try_reserve_exact(n)?;
        Ok(delta.removed.capacity()*size_of::<Puzzle2dEdgeRemoval>())
    }
    pub fn put_rem(d:&mut Puzzle2dDiff,at:usize,id:Text){if let Some(delta)=d.edges.as_mut(){delta.removed.push(Puzzle2dEdgeRemoval{id,index:at})}}
}
