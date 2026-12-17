//! 🪺️ Funded 2D nested edits: handle additions and replacements whose diff patches one node and whose handle fields are cloned stepwise.
use super::{RetainedDiagnosticPart,RetainedDiagnosticSpec,Severity,Msg,Tg,Sel,TG_A,TG_NONE,A,B,NONE,Spec,Step,Fill,Mode,Verdict,Inverse,Text,OptText,Ref,always};
use super::rows::{never,zero,nodes,handle_invariant};
use crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation as M;
use crate::standards::v1::subsets::any::schema::mutations::{RemoveNodeHandle,ReplaceNodeHandle};
use crate::standards::v1::subsets::any::schema::diff::{Puzzle2dDiff,Puzzle2dNodesDelta,Puzzle2dNodeModification,Puzzle2dNodePatch,Puzzle2dHandlesDelta,Puzzle2dHandleInsertion,Puzzle2dHandleModification,Puzzle2dHandlePatch,Puzzle2dHandleRemoval};
use crate::standards::v1::subsets::any::schema::records::{Puzzle2dHandle,Puzzle2dNode};
use crate::Puzzle2dSnapshot;
use std::mem::size_of;
use std::collections::TryReserveError;

const HANDLE_MISSING_PARTS:&[RetainedDiagnosticPart]=&[RetainedDiagnosticPart::Text("Handle \""),RetainedDiagnosticPart::Target(1),RetainedDiagnosticPart::Text("\" not found on node \""),RetainedDiagnosticPart::Detail(0),RetainedDiagnosticPart::Text("\".")];
pub(crate) const HANDLE_MISSING:Msg=Msg::Parts(HANDLE_MISSING_PARTS);
const _:RetainedDiagnosticSpec=RetainedDiagnosticSpec::with_parts(Severity::Error,"mutation.target-missing",HANDLE_MISSING_PARTS);
const HANDLE_EXISTS_PARTS:&[RetainedDiagnosticPart]=&[RetainedDiagnosticPart::Text("Handle \""),RetainedDiagnosticPart::Detail(1),RetainedDiagnosticPart::Text("\" already exists on node \""),RetainedDiagnosticPart::Detail(0),RetainedDiagnosticPart::Text("\".")];
const _:RetainedDiagnosticSpec=RetainedDiagnosticSpec::with_parts(Severity::Warning,"mutation.no-op",HANDLE_EXISTS_PARTS);
const NODE_MISSING:Msg=Msg::Quoted("node-handle \"","\" not found");

pub(crate) fn node(s:&Puzzle2dSnapshot,at:usize)->&Puzzle2dNode{nodes::row(s,at)}

pub(crate) fn handle_of<'a>(s:&'a Puzzle2dSnapshot,at:usize,id:&Text)->Option<&'a Puzzle2dHandle>{node(s,at).handles.iter().find(|h|h.id==*id)}

pub(crate) fn open_nested(d:&mut Puzzle2dDiff,handles:Puzzle2dHandlesDelta,reserve_inserted:bool)->Result<usize,TryReserveError>{
    let mut handles=handles;
    if reserve_inserted{handles.inserted.try_reserve_exact(1)?}
    let inner=handles.inserted.capacity()*size_of::<Puzzle2dHandleInsertion>()+handles.modified.capacity()*size_of::<Puzzle2dHandleModification>()+handles.removed.capacity()*size_of::<Puzzle2dHandleRemoval>();
    let mut delta=Puzzle2dNodesDelta::default();
    delta.modified.try_reserve_exact(1)?;
    delta.modified.push(Puzzle2dNodeModification{id:Text::default(),patch:Puzzle2dNodePatch{handles:Some(handles),..Default::default()}});
    let outer=delta.modified.capacity()*size_of::<Puzzle2dNodeModification>();
    d.nodes=Some(delta);
    Ok(inner+outer)
}

pub(crate) fn handles_mut(d:&mut Puzzle2dDiff)->Option<&mut Puzzle2dHandlesDelta>{d.nodes.as_mut().and_then(|d|d.modified.first_mut()).and_then(|m|m.patch.handles.as_mut())}

/// ➕ Adds one handle to a node: the handle is cloned stepwise into the inserted row and the node and handle ids into the remove inverse.
pub mod add_node_handle{
    use super::*;
    fn sel_node(m:&M)->&Text{match m{M::AddNodeHandle(p)=>&p.node_id,_=>unreachable!("admitted leaf")}}
    fn sel_handle(m:&M)->&Text{match m{M::AddNodeHandle(p)=>&p.handle.id,_=>unreachable!("admitted leaf")}}
    fn invalid(m:&M)->Option<&'static str>{let M::AddNodeHandle(p)=m else{unreachable!("admitted leaf")};handle_invariant(&p.handle)}
    fn is_at(s:&Puzzle2dSnapshot,at:usize,m:&M)->bool{match m{M::AddNodeHandle(p)=>nodes::is_at(s,at,&p.node_id),_=>unreachable!("admitted leaf")}}
    fn check(m:&M,s:&Puzzle2dSnapshot,at:usize)->Verdict{let M::AddNodeHandle(p)=m else{unreachable!("admitted leaf")};if handle_of(s,at,&p.handle.id).is_some(){Verdict::Same}else{Verdict::Go}}
    fn open(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize)->Result<usize,TryReserveError>{open_nested(d,Puzzle2dHandlesDelta::default(),true)}
    fn skeleton(_:&M,_:&Puzzle2dSnapshot,_:usize,_:&mut Inverse){}
    src!(handle,Puzzle2dHandle,500,AddNodeHandle,|p|&p.handle);
    src!(node_id,Text,501,AddNodeHandle,|p|&p.node_id);
    src!(handle_id,Text,502,AddNodeHandle,|p|&p.handle.id);
    fn put_handle(d:&mut Puzzle2dDiff,m:&M,s:&Puzzle2dSnapshot,at:usize,v:Puzzle2dHandle){
        let M::AddNodeHandle(p)=m else{unreachable!("admitted leaf")};
        let len=node(s,at).handles.len();
        if let Some(delta)=handles_mut(d){delta.inserted.push(Puzzle2dHandleInsertion{index:p.index.map_or(len,|i|i.min(len)),row:v})}
    }
    fn put_inverse_node(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){rows.push(M::RemoveNodeHandle(RemoveNodeHandle{node_id:v,handle_id:Text::default()}))}
    fn put_inverse_handle(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(M::RemoveNodeHandle(p))=rows.first_mut(){p.handle_id=v}}
    pub static SPEC:Spec=Spec{
        mode:Mode::Target,count:nodes::count,is_at,place:zero,invalid,missing:NODE_MISSING,nested_missing:Msg::Fixed(""),duplicate:Msg::Fixed(""),noop:Msg::Parts(HANDLE_EXISTS_PARTS),tg:Tg{invalid:A|B,missing:A,nested:NONE,duplicate:NONE,noop:A|B},ta:Some(sel_node),tb:Some(sel_handle),shape:None,check,open,open_bytes:nodes::mod_bytes()+size_of::<Puzzle2dHandleInsertion>(),row_bytes:size_of::<Puzzle2dHandle>(),skeleton,ireserve:1,cascade:None,
        dfills:&[Fill::H(Step{n:0,source:handle,put:put_handle,when:always}),Fill::T(Step{n:0,source:node_id,put:nodes::put_mod_id,when:always})],
        ifills:&[Fill::T(Step{n:1,source:node_id,put:put_inverse_node,when:always}),Fill::T(Step{n:2,source:handle_id,put:put_inverse_handle,when:always})],
    };
}

/// 🔌 Replaces one handle of a node: the differing optional texts are cloned stepwise into the handle patch and the base handle into the replace inverse.
pub mod replace_node_handle{
    use super::*;
    fn sel_node(m:&M)->&Text{match m{M::ReplaceNodeHandle(p)=>&p.node_id,_=>unreachable!("admitted leaf")}}
    fn sel_handle(m:&M)->&Text{match m{M::ReplaceNodeHandle(p)=>&p.handle_id,_=>unreachable!("admitted leaf")}}
    fn invalid(m:&M)->Option<&'static str>{
        let M::ReplaceNodeHandle(p)=m else{unreachable!("admitted leaf")};
        if let Some(text)=handle_invariant(&p.new_handle){return Some(text)}
        (p.new_handle.id!=p.handle_id).then_some("a replacement handle keeps the addressed handle's id")
    }
    fn is_at(s:&Puzzle2dSnapshot,at:usize,m:&M)->bool{match m{M::ReplaceNodeHandle(p)=>nodes::is_at(s,at,&p.node_id),_=>unreachable!("admitted leaf")}}
    fn patch(p:&ReplaceNodeHandle,base:&Puzzle2dHandle)->Puzzle2dHandlePatch{
        let next=&p.new_handle;
        Puzzle2dHandlePatch{angle:(next.angle!=base.angle).then_some(next.angle),radius:(next.radius!=base.radius).then_some(next.radius),scale:(next.scale!=base.scale).then_some(next.scale),visible:(next.visible!=base.visible).then_some(next.visible),locked:(next.locked!=base.locked).then_some(next.locked),..Default::default()}
    }
    fn check(m:&M,s:&Puzzle2dSnapshot,at:usize)->Verdict{
        let M::ReplaceNodeHandle(p)=m else{unreachable!("admitted leaf")};
        match handle_of(s,at,&p.handle_id){
            None=>Verdict::Missing,
            Some(base)=>if patch(p,base)==Puzzle2dHandlePatch::default()&&p.new_handle.handle_kind==base.handle_kind&&p.new_handle.color==base.color&&p.new_handle.icon_kind==base.icon_kind{Verdict::Same}else{Verdict::Go},
        }
    }
    fn open(d:&mut Puzzle2dDiff,m:&M,s:&Puzzle2dSnapshot,at:usize)->Result<usize,TryReserveError>{
        let M::ReplaceNodeHandle(p)=m else{unreachable!("admitted leaf")};
        let base=handle_of(s,at,&p.handle_id).expect("admitted original handle");
        let mut handles=Puzzle2dHandlesDelta::default();
        handles.modified.try_reserve_exact(1)?;
        handles.modified.push(Puzzle2dHandleModification{id:Text::default(),patch:patch(p,base)});
        open_nested(d,handles,false)
    }
    fn skeleton(_:&M,_:&Puzzle2dSnapshot,_:usize,_:&mut Inverse){}
    fn kind_differs(m:&M,s:&Puzzle2dSnapshot,at:usize)->bool{let M::ReplaceNodeHandle(p)=m else{unreachable!("admitted leaf")};handle_of(s,at,&p.handle_id).is_some_and(|b|p.new_handle.handle_kind!=b.handle_kind)}
    fn color_differs(m:&M,s:&Puzzle2dSnapshot,at:usize)->bool{let M::ReplaceNodeHandle(p)=m else{unreachable!("admitted leaf")};handle_of(s,at,&p.handle_id).is_some_and(|b|p.new_handle.color!=b.color)}
    fn icon_differs(m:&M,s:&Puzzle2dSnapshot,at:usize)->bool{let M::ReplaceNodeHandle(p)=m else{unreachable!("admitted leaf")};handle_of(s,at,&p.handle_id).is_some_and(|b|p.new_handle.icon_kind!=b.icon_kind)}
    src!(node_id,Text,510,ReplaceNodeHandle,|p|&p.node_id);
    src!(handle_id,Text,511,ReplaceNodeHandle,|p|&p.handle_id);
    src!(kind,OptText,512,ReplaceNodeHandle,|p|&p.new_handle.handle_kind);
    src!(color,OptText,513,ReplaceNodeHandle,|p|&p.new_handle.color);
    src!(icon,OptText,514,ReplaceNodeHandle,|p|&p.new_handle.icon_kind);
    fn base_handle<'a>(m:Ref<'a,M>,s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,Puzzle2dHandle>{
        let M::ReplaceNodeHandle(p)=m.get() else{unreachable!("admitted leaf")};
        let idx=node(s.get(),at).handles.iter().position(|h|h.id==p.handle_id).expect("admitted original handle");
        nodes::base_row(s,at).project(515,|n|&n.handles).project(idx,move|v|v.get(idx).expect("admitted original handle"))
    }
    fn put_handle_id(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(row)=handles_mut(d).and_then(|d|d.modified.first_mut()){row.id=v}}
    fn put_kind(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(row)=handles_mut(d).and_then(|d|d.modified.first_mut()){row.patch.handle_kind=Some(v)}}
    fn put_color(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(row)=handles_mut(d).and_then(|d|d.modified.first_mut()){row.patch.color=Some(v)}}
    fn put_icon(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(row)=handles_mut(d).and_then(|d|d.modified.first_mut()){row.patch.icon_kind=Some(v)}}
    fn put_inverse_handle(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Puzzle2dHandle){rows.push(M::ReplaceNodeHandle(ReplaceNodeHandle{node_id:Text::default(),handle_id:Text::default(),new_handle:v}))}
    fn put_inverse_node(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(M::ReplaceNodeHandle(p))=rows.first_mut(){p.node_id=v}}
    fn put_inverse_handle_id(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(M::ReplaceNodeHandle(p))=rows.first_mut(){p.handle_id=v}}
    pub static SPEC:Spec=Spec{
        mode:Mode::Target,count:nodes::count,is_at,place:zero,invalid,missing:NODE_MISSING,nested_missing:HANDLE_MISSING,duplicate:Msg::Fixed(""),noop:Msg::Fixed("no changes to apply"),tg:Tg{invalid:A|B,missing:A,nested:A|B,duplicate:NONE,noop:A},ta:Some(sel_node),tb:Some(sel_handle),shape:None,check,open,open_bytes:nodes::mod_bytes()+size_of::<Puzzle2dHandleModification>(),row_bytes:size_of::<Puzzle2dHandle>(),skeleton,ireserve:1,cascade:None,
        dfills:&[Fill::T(Step{n:0,source:node_id,put:nodes::put_mod_id,when:always}),Fill::T(Step{n:1,source:handle_id,put:put_handle_id,when:always}),Fill::O(Step{n:0,source:kind,put:put_kind,when:kind_differs}),Fill::O(Step{n:1,source:color,put:put_color,when:color_differs}),Fill::O(Step{n:2,source:icon,put:put_icon,when:icon_differs})],
        ifills:&[Fill::H(Step{n:0,source:base_handle,put:put_inverse_handle,when:always}),Fill::T(Step{n:2,source:node_id,put:put_inverse_node,when:always}),Fill::T(Step{n:3,source:handle_id,put:put_inverse_handle_id,when:always})],
    };
}

/// 🧭️ The funded nested leaf of a mutation.
pub fn spec(m:&M)->Option<&'static Spec>{
    Some(match m{
        M::AddNodeHandle(_)=>&add_node_handle::SPEC,
        M::ReplaceNodeHandle(_)=>&replace_node_handle::SPEC,
        _=>return None,
    })
}
