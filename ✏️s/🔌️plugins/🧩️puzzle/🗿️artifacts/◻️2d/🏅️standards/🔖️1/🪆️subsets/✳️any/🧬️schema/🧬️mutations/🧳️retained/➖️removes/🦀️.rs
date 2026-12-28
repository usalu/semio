//! ➖️ Funded 2D removals without a cascade: deletes and disconnects whose removed row is cloned stepwise into the create or connect inverse.
use super::{Msg,Tg,Sel,TG_A,TG_NONE,A,B,NONE,Spec,Step,Fill,Mode,Verdict,Inverse,Text,OptText,Ref,always};
use super::rows::{never,zero,regions,edges};
use crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation as M;
use crate::standards::v1::subsets::any::schema::mutations::{CreateTargetRegion,ConnectHandles,ConnectKindCompatibility,ChangeEdgeVisible,ChangeEdgeLocked};
use crate::standards::v1::subsets::any::schema::diff::{Puzzle2dDiff,Puzzle2dMetaPatch,Puzzle2dKindCompatibilityDelta,Puzzle2dKindCompatibilityRemoval,Puzzle2dKindCompatibilityKey};
use crate::standards::v1::subsets::any::schema::records::{Puzzle2dTargetRegion,Puzzle2dKindCompatibility};
use crate::Puzzle2dSnapshot;
use std::mem::size_of;
use std::collections::TryReserveError;

fn go(_:&M,_:&Puzzle2dSnapshot,_:usize)->Verdict{Verdict::Go}

/// 🪦 Deletes one target region: the id is cloned into the removal and the whole region into the create inverse.
pub mod delete_target_region{
    use super::*;
    fn is_at(s:&Puzzle2dSnapshot,at:usize,m:&M)->bool{match m{M::DeleteTargetRegion(p)=>regions::is_at(s,at,&p.id),_=>unreachable!("admitted leaf")}}
    fn sel_id(m:&M)->&Text{match m{M::DeleteTargetRegion(p)=>&p.id,_=>unreachable!("admitted leaf")}}
    fn open(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize)->Result<usize,TryReserveError>{regions::open_rem(d)}
    fn skeleton(_:&M,_:&Puzzle2dSnapshot,_:usize,_:&mut Inverse){}
    src!(id,Text,400,DeleteTargetRegion,|p|&p.id);
    fn base<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,Puzzle2dTargetRegion>{regions::base_row(s,at)}
    fn put_diff(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,at:usize,v:Text){regions::put_rem(d,at,v)}
    fn put_inverse(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,at:usize,v:Puzzle2dTargetRegion){rows.push(M::CreateTargetRegion(CreateTargetRegion{target_region:v,index:Some(at)}))}
    pub static SPEC:Spec=Spec{
        mode:Mode::Target,count:regions::count,is_at,place:zero,invalid:never,missing:Msg::Quoted("target region \"","\" not found"),nested_missing:Msg::Fixed(""),duplicate:Msg::Fixed(""),noop:Msg::Fixed(""),tg:TG_A,ta:Some(sel_id),tb:None,shape:None,check:go,open,open_bytes:regions::rem_bytes(),row_bytes:regions::rem_bytes(),skeleton,ireserve:1,cascade:None,
        dfills:&[Fill::T(Step{n:0,source:id,put:put_diff,when:always})],
        ifills:&[Fill::R(Step{n:0,source:base,put:put_inverse,when:always})],
    };
}

/// ✂️ Disconnects two handles: the edge id is cloned into the removal and the whole edge into the connect, visible and locked inverse rows.
pub mod disconnect_handles{
    use super::*;
    fn is_at(s:&Puzzle2dSnapshot,at:usize,m:&M)->bool{match m{M::DisconnectHandles(p)=>edges::is_at(s,at,&p.id),_=>unreachable!("admitted leaf")}}
    fn sel_id(m:&M)->&Text{match m{M::DisconnectHandles(p)=>&p.id,_=>unreachable!("admitted leaf")}}
    fn open(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize)->Result<usize,TryReserveError>{edges::open_rem(d)}
    fn skeleton(_:&M,s:&Puzzle2dSnapshot,at:usize,rows:&mut Inverse){
        let e=edges::row(s,at);
        if e.locked.is_some(){rows.push(M::ChangeEdgeLocked(ChangeEdgeLocked{id:Text::default(),new_locked:e.locked}))}
        if e.visible.is_some(){rows.push(M::ChangeEdgeVisible(ChangeEdgeVisible{id:Text::default(),new_visible:e.visible}))}
        rows.push(M::ConnectHandles(ConnectHandles{id:Text::default(),source:Text::default(),target:Text::default(),edge_kind:None,gap:e.gap,shift:e.shift,rise:e.rise,rotation:e.rotation,turn:e.turn,tilt:e.tilt,x:e.x,y:e.y,source_tip:None,target_tip:None,tolerance:None,index:Some(at)}))
    }
    fn has_visible(_:&M,s:&Puzzle2dSnapshot,at:usize)->bool{edges::row(s,at).visible.is_some()}
    fn has_locked(_:&M,s:&Puzzle2dSnapshot,at:usize)->bool{edges::row(s,at).locked.is_some()}
    src!(id,Text,410,DisconnectHandles,|p|&p.id);
    fn base_id<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,Text>{edges::base_row(s,at).project(411,|r|&r.id)}
    fn base_source<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,Text>{edges::base_row(s,at).project(412,|r|&r.source)}
    fn base_target<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,Text>{edges::base_row(s,at).project(413,|r|&r.target)}
    fn base_kind<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,OptText>{edges::base_row(s,at).project(414,|r|&r.edge_kind)}
    fn base_source_tip<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,OptText>{edges::base_row(s,at).project(415,|r|&r.source_tip)}
    fn base_target_tip<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,OptText>{edges::base_row(s,at).project(416,|r|&r.target_tip)}
    fn base_visible_id<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,Text>{edges::base_row(s,at).project(417,|r|&r.id)}
    fn base_locked_id<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,Text>{edges::base_row(s,at).project(418,|r|&r.id)}
    fn put_diff(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,at:usize,v:Text){edges::put_rem(d,at,v)}
    fn connect(rows:&mut Inverse)->Option<&mut ConnectHandles>{rows.iter_mut().find_map(|r|if let M::ConnectHandles(p)=r{Some(p)}else{None})}
    fn put_id(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(p)=connect(rows){p.id=v}}
    fn put_source(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(p)=connect(rows){p.source=v}}
    fn put_target(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(p)=connect(rows){p.target=v}}
    fn put_kind(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(p)=connect(rows){p.edge_kind=v}}
    fn put_source_tip(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(p)=connect(rows){p.source_tip=v}}
    fn put_target_tip(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(p)=connect(rows){p.target_tip=v}}
    fn put_visible_id(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(p)=rows.iter_mut().find_map(|r|if let M::ChangeEdgeVisible(p)=r{Some(p)}else{None}){p.id=v}}
    fn put_locked_id(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(p)=rows.iter_mut().find_map(|r|if let M::ChangeEdgeLocked(p)=r{Some(p)}else{None}){p.id=v}}
    pub static SPEC:Spec=Spec{
        mode:Mode::Target,count:edges::count,is_at,place:zero,invalid:never,missing:Msg::Quoted("handles \"","\" not found"),nested_missing:Msg::Fixed(""),duplicate:Msg::Fixed(""),noop:Msg::Fixed(""),tg:TG_A,ta:Some(sel_id),tb:None,shape:None,check:go,open,open_bytes:edges::rem_bytes(),row_bytes:edges::rem_bytes(),skeleton,ireserve:3,cascade:None,
        dfills:&[Fill::T(Step{n:0,source:id,put:put_diff,when:always})],
        ifills:&[
            Fill::T(Step{n:1,source:base_id,put:put_id,when:always}),Fill::T(Step{n:2,source:base_source,put:put_source,when:always}),Fill::T(Step{n:3,source:base_target,put:put_target,when:always}),
            Fill::O(Step{n:0,source:base_kind,put:put_kind,when:always}),Fill::O(Step{n:1,source:base_source_tip,put:put_source_tip,when:always}),Fill::O(Step{n:2,source:base_target_tip,put:put_target_tip,when:always}),
            Fill::T(Step{n:4,source:base_visible_id,put:put_visible_id,when:has_visible}),Fill::T(Step{n:5,source:base_locked_id,put:put_locked_id,when:has_locked}),
        ],
    };
}

/// 💔 Disconnects two kinds: the pair is cloned into the removal and into the connect inverse.
pub mod disconnect_kind_compatibility{
    use super::*;
    fn count(s:&Puzzle2dSnapshot)->usize{s.meta.kind_compatibility.len()}
    fn is_at(s:&Puzzle2dSnapshot,at:usize,m:&M)->bool{match m{M::DisconnectKindCompatibility(p)=>s.meta.kind_compatibility.get(at).is_some_and(|r|r.identity()==p.identity()),_=>unreachable!("admitted leaf")}}
    fn open(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize)->Result<usize,TryReserveError>{
        let mut delta=Puzzle2dKindCompatibilityDelta::default();
        delta.removed.try_reserve_exact(1)?;
        let capacity=delta.removed.capacity()*size_of::<Puzzle2dKindCompatibilityRemoval>();
        d.meta=Some(Puzzle2dMetaPatch{kind_compatibility:Some(delta),..Default::default()});
        Ok(capacity)
    }
    fn skeleton(_:&M,s:&Puzzle2dSnapshot,at:usize,rows:&mut Inverse){let r=s.meta.kind_compatibility.get(at).expect("admitted original row");rows.push(M::ConnectKindCompatibility(ConnectKindCompatibility{source:Text::default(),target:Text::default(),bidirectional:r.bidirectional,important:r.important,specificity:r.specificity,index:Some(at),id:None,catalog_id:None}))}
    fn sel_source(m:&M)->&Text{match m{M::DisconnectKindCompatibility(p)=>&p.source,_=>unreachable!("admitted leaf")}}
    fn sel_target(m:&M)->&Text{match m{M::DisconnectKindCompatibility(p)=>&p.target,_=>unreachable!("admitted leaf")}}
    src!(source,Text,420,DisconnectKindCompatibility,|p|&p.source);
    src!(target,Text,421,DisconnectKindCompatibility,|p|&p.target);
    fn base_row<'a>(s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,Puzzle2dKindCompatibility>{s.project(4,|s|&s.meta).project(5,|m|&m.kind_compatibility).project(at,move|v|v.get(at).expect("admitted original row"))}
    fn base_source<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,Text>{base_row(s,at).project(422,|r|&r.source)}
    fn base_target<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,Text>{base_row(s,at).project(423,|r|&r.target)}
    fn base_id<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,OptText>{base_row(s,at).project(424,|r|&r.id)}
    fn base_catalog_id<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,OptText>{base_row(s,at).project(425,|r|&r.catalog_id)}
    fn owned(_:&M,s:&Puzzle2dSnapshot,at:usize)->bool{s.meta.kind_compatibility[at].catalog_id.is_some()}
    fn put_source(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,at:usize,v:Text){if let Some(delta)=d.meta.as_mut().and_then(|m|m.kind_compatibility.as_mut()){delta.removed.push(Puzzle2dKindCompatibilityRemoval{id:Puzzle2dKindCompatibilityKey{source:v,target:Text::default(),..Default::default()},index:at})}}
    fn put_target(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(row)=d.meta.as_mut().and_then(|m|m.kind_compatibility.as_mut()).and_then(|d|d.removed.last_mut()){row.id.target=v}}
    fn put_inverse_source(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(M::ConnectKindCompatibility(p))=rows.first_mut(){p.source=v}}
    fn put_inverse_target(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(M::ConnectKindCompatibility(p))=rows.first_mut(){p.target=v}}
    fn put_inverse_id(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(M::ConnectKindCompatibility(p))=rows.first_mut(){p.id=v}}
    fn put_catalog_id(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(row)=d.meta.as_mut().and_then(|m|m.kind_compatibility.as_mut()).and_then(|d|d.removed.last_mut()){row.id.catalog_id=v}}
    fn put_rule_id(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(row)=d.meta.as_mut().and_then(|m|m.kind_compatibility.as_mut()).and_then(|d|d.removed.last_mut()){row.id.rule_id=v}}
    fn put_inverse_catalog_id(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(M::ConnectKindCompatibility(p))=rows.first_mut(){p.catalog_id=v}}
    fn invalid(m:&M)->Option<&'static str>{match m{M::DisconnectKindCompatibility(p)=>p.ownership_error(),_=>unreachable!("admitted leaf")}}
    pub static SPEC:Spec=Spec{
        mode:Mode::Target,count,is_at,place:zero,invalid,missing:Msg::Fixed("kind-compatibility not found"),nested_missing:Msg::Fixed(""),duplicate:Msg::Fixed(""),noop:Msg::Fixed(""),tg:Tg{invalid:A|B,missing:A|B,nested:NONE,duplicate:NONE,noop:NONE},ta:Some(sel_source),tb:Some(sel_target),shape:None,check:go,open,open_bytes:size_of::<Puzzle2dKindCompatibilityRemoval>(),row_bytes:size_of::<Puzzle2dKindCompatibilityRemoval>(),skeleton,ireserve:1,cascade:None,
        dfills:&[Fill::T(Step{n:0,source,put:put_source,when:always}),Fill::T(Step{n:1,source:target,put:put_target,when:always}),Fill::O(Step{n:0,source:base_catalog_id,put:put_catalog_id,when:owned}),Fill::O(Step{n:1,source:base_id,put:put_rule_id,when:owned})],
        ifills:&[Fill::T(Step{n:2,source:base_source,put:put_inverse_source,when:always}),Fill::T(Step{n:3,source:base_target,put:put_inverse_target,when:always}),Fill::O(Step{n:2,source:base_id,put:put_inverse_id,when:always}),Fill::O(Step{n:3,source:base_catalog_id,put:put_inverse_catalog_id,when:owned})],
    };
}

/// 🧭️ The funded removal leaf of a mutation.
pub fn spec(m:&M)->Option<&'static Spec>{
    Some(match m{
        M::DeleteTargetRegion(_)=>&delete_target_region::SPEC,
        M::DisconnectHandles(_)=>&disconnect_handles::SPEC,
        M::DisconnectKindCompatibility(_)=>&disconnect_kind_compatibility::SPEC,
        _=>return None,
    })
}
