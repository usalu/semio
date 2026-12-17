//! 🌊️ Funded 2D cascades: the edges that a deleted node or a removed handle severs, found and cloned one edge per turn into the removals and, in reverse scan order, into the locked, visible and connect inverse rows.
use super::{Msg,Tg,Sel,TG_A,TG_NONE,A,B,NONE,Spec,Step,Fill,Mode,Verdict,Inverse,Text,Ref,Cascade,always};
use super::rows::{never,zero,nodes,edges};
use super::nested_rows::{open_nested,handles_mut,handle_of,node,HANDLE_MISSING};
use crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation as M;
use crate::standards::v1::subsets::any::schema::mutations::{CreateNode,AddNodeHandle,ConnectHandles,ChangeEdgeVisible,ChangeEdgeLocked};
use crate::standards::v1::subsets::any::schema::diff::{Puzzle2dDiff,Puzzle2dHandlesDelta,Puzzle2dHandleRemoval};
use crate::standards::v1::subsets::any::schema::records::{Puzzle2dEdge,Puzzle2dNode,Puzzle2dHandle};
use crate::Puzzle2dSnapshot;
use std::mem::size_of;
use std::collections::TryReserveError;

const NODE_MISSING:Msg=Msg::Quoted("node \"","\" not found");
const NODE_HANDLE_MISSING:Msg=Msg::Quoted("node-handle \"","\" not found");

fn go(_:&M,_:&Puzzle2dSnapshot,_:usize)->Verdict{Verdict::Go}

/// 🆔 The id of one severed edge, read from the original snapshot.
pub(crate) fn edge_id<'a>(s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,Text>{edges::base_row(s,at).project(600,|r|&r.id)}

/// 🔗 The whole severed edge, read from the original snapshot.
pub(crate) fn edge_row<'a>(s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,Puzzle2dEdge>{edges::base_row(s,at)}

/// 🚩 Restores the locked or visible flag of one severed edge.
pub(crate) fn put_flag(rows:&mut Inverse,sub:u8,e:&Puzzle2dEdge,id:Text){
    rows.push(if sub==0{M::ChangeEdgeLocked(ChangeEdgeLocked{id,new_locked:e.locked})}else{M::ChangeEdgeVisible(ChangeEdgeVisible{id,new_visible:e.visible})})
}

/// 🔌 Reconnects one severed edge at its original ordinal.
pub(crate) fn put_connect(rows:&mut Inverse,e:Puzzle2dEdge,at:usize){
    rows.push(M::ConnectHandles(ConnectHandles{id:e.id,source:e.source,target:e.target,edge_kind:e.edge_kind,gap:e.gap,shift:e.shift,rise:e.rise,rotation:e.rotation,turn:e.turn,tilt:e.tilt,x:e.x,y:e.y,source_tip:e.source_tip,target_tip:e.target_tip,tolerance:None,index:Some(at)}))
}

/// 🗑️ Deletes one node: the node id is cloned into the removal, every edge on one of its handles is severed, and the whole node is cloned last into the create inverse.
pub mod delete_node{
    use super::*;
    fn is_at(s:&Puzzle2dSnapshot,at:usize,m:&M)->bool{match m{M::DeleteNode(p)=>nodes::is_at(s,at,&p.id),_=>unreachable!("admitted leaf")}}
    fn touches(_:&M,s:&Puzzle2dSnapshot,at:usize,e:&Puzzle2dEdge)->bool{nodes::row(s,at).handles.iter().any(|h|h.id==e.source||h.id==e.target)}
    fn open(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize)->Result<usize,TryReserveError>{nodes::open_rem(d)}
    fn skeleton(_:&M,_:&Puzzle2dSnapshot,_:usize,_:&mut Inverse){}
    src!(id,Text,520,DeleteNode,|p|&p.id);
    fn sel_id(m:&M)->&Text{match m{M::DeleteNode(p)=>&p.id,_=>unreachable!("admitted leaf")}}
    fn base<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,Puzzle2dNode>{nodes::base_row(s,at)}
    fn put_diff(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,at:usize,v:Text){nodes::put_rem(d,at,v)}
    fn put_inverse(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,at:usize,v:Puzzle2dNode){rows.push(M::CreateNode(CreateNode{node:v,index:Some(at)}))}
    static CASCADE:Cascade=Cascade{touches};
    pub static SPEC:Spec=Spec{
        mode:Mode::Target,count:nodes::count,is_at,place:zero,invalid:never,missing:NODE_MISSING,nested_missing:Msg::Fixed(""),duplicate:Msg::Fixed(""),noop:Msg::Fixed(""),tg:TG_A,ta:Some(sel_id),tb:None,shape:None,check:go,open,open_bytes:nodes::rem_bytes(),row_bytes:nodes::rem_bytes(),skeleton,ireserve:1,cascade:Some(&CASCADE),
        dfills:&[Fill::T(Step{n:0,source:id,put:put_diff,when:always})],
        ifills:&[Fill::N(Step{n:0,source:base,put:put_inverse,when:always})],
    };
}

/// ✂️ Removes one handle of a node: the node and handle ids are cloned into the nested removal, every edge on the handle is severed, and the whole handle is cloned last into the add inverse.
pub mod remove_node_handle{
    use super::*;
    fn is_at(s:&Puzzle2dSnapshot,at:usize,m:&M)->bool{match m{M::RemoveNodeHandle(p)=>nodes::is_at(s,at,&p.node_id),_=>unreachable!("admitted leaf")}}
    fn check(m:&M,s:&Puzzle2dSnapshot,at:usize)->Verdict{let M::RemoveNodeHandle(p)=m else{unreachable!("admitted leaf")};if handle_of(s,at,&p.handle_id).is_some(){Verdict::Go}else{Verdict::Missing}}
    fn touches(m:&M,_:&Puzzle2dSnapshot,_:usize,e:&Puzzle2dEdge)->bool{let M::RemoveNodeHandle(p)=m else{unreachable!("admitted leaf")};e.source==p.handle_id||e.target==p.handle_id}
    fn at_of(m:&M,s:&Puzzle2dSnapshot,at:usize)->usize{let M::RemoveNodeHandle(p)=m else{unreachable!("admitted leaf")};node(s,at).handles.iter().position(|h|h.id==p.handle_id).expect("admitted original handle")}
    fn open(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize)->Result<usize,TryReserveError>{
        let mut handles=Puzzle2dHandlesDelta::default();
        handles.removed.try_reserve_exact(1)?;
        open_nested(d,handles,false)
    }
    fn skeleton(_:&M,_:&Puzzle2dSnapshot,_:usize,_:&mut Inverse){}
    src!(node_id,Text,521,RemoveNodeHandle,|p|&p.node_id);
    fn sel_node(m:&M)->&Text{match m{M::RemoveNodeHandle(p)=>&p.node_id,_=>unreachable!("admitted leaf")}}
    fn sel_handle(m:&M)->&Text{match m{M::RemoveNodeHandle(p)=>&p.handle_id,_=>unreachable!("admitted leaf")}}
    src!(handle_id,Text,522,RemoveNodeHandle,|p|&p.handle_id);
    fn base_handle<'a>(m:Ref<'a,M>,s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,Puzzle2dHandle>{
        let idx=at_of(m.get(),s.get(),at);
        nodes::base_row(s,at).project(523,|n|&n.handles).project(idx,move|v|v.get(idx).expect("admitted original handle"))
    }
    fn put_handle_removal(d:&mut Puzzle2dDiff,m:&M,s:&Puzzle2dSnapshot,at:usize,v:Text){let index=at_of(m,s,at);if let Some(delta)=handles_mut(d){delta.removed.push(Puzzle2dHandleRemoval{id:v,index})}}
    fn put_inverse_handle(rows:&mut Inverse,m:&M,s:&Puzzle2dSnapshot,at:usize,v:Puzzle2dHandle){rows.push(M::AddNodeHandle(AddNodeHandle{node_id:Text::default(),handle:v,index:Some(at_of(m,s,at))}))}
    fn put_inverse_node(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(M::AddNodeHandle(p))=rows.last_mut(){p.node_id=v}}
    static CASCADE:Cascade=Cascade{touches};
    pub static SPEC:Spec=Spec{
        mode:Mode::Target,count:nodes::count,is_at,place:zero,invalid:never,missing:NODE_HANDLE_MISSING,nested_missing:HANDLE_MISSING,duplicate:Msg::Fixed(""),noop:Msg::Fixed(""),tg:Tg{invalid:NONE,missing:A,nested:A|B,duplicate:NONE,noop:NONE},ta:Some(sel_node),tb:Some(sel_handle),shape:None,check,open,open_bytes:nodes::mod_bytes()+size_of::<Puzzle2dHandleRemoval>(),row_bytes:size_of::<Puzzle2dHandleRemoval>(),skeleton,ireserve:1,cascade:Some(&CASCADE),
        dfills:&[Fill::T(Step{n:0,source:node_id,put:nodes::put_mod_id,when:always}),Fill::T(Step{n:1,source:handle_id,put:put_handle_removal,when:always})],
        ifills:&[Fill::H(Step{n:0,source:base_handle,put:put_inverse_handle,when:always}),Fill::T(Step{n:2,source:node_id,put:put_inverse_node,when:always})],
    };
}

/// 🧭️ The funded cascade leaf of a mutation.
pub fn spec(m:&M)->Option<&'static Spec>{
    Some(match m{
        M::DeleteNode(_)=>&delete_node::SPEC,
        M::RemoveNodeHandle(_)=>&remove_node_handle::SPEC,
        _=>return None,
    })
}
