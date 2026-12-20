//! Original cascade projections, independent of the mutation enum.
use super::{Puzzle2dSnapshot, Puzzle2dEdge, Ref, Text};
pub fn edge_id<'a>(s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,Text>{edge_row(s,at).project(600,|r|&r.id)}
pub fn edge_row<'a>(s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,Puzzle2dEdge>{s.project(2,|s|&s.edges).project(at,move|v|v.get(at).expect("admitted original row"))}
