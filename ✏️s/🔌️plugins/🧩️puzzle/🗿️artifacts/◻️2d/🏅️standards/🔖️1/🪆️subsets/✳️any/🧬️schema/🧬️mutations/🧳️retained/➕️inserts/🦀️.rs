//! ➕️ Funded 2D insertions: creates and connects whose row is cloned stepwise into the diff, with a delete or disconnect as inverse.
use super::{Msg,Tg,Sel,TG_A,TG_NONE,A,B,NONE,Spec,Step,Fill,Mode,Verdict,Inverse,Text,OptText,Ref,always};
use super::rows::{never,nodes,edges,regions,node_invariant,region_invariant};
use crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation as M;
use crate::standards::v1::subsets::any::schema::mutations::{DeleteNode,DeleteTargetRegion,DisconnectHandles,DisconnectKindCompatibility};
use crate::standards::v1::subsets::any::schema::diff::{Puzzle2dDiff,Puzzle2dMetaPatch,Puzzle2dKindCompatibilityDelta,Puzzle2dKindCompatibilityInsertion,Puzzle2dEdgeInsertion};
use crate::standards::v1::subsets::any::schema::records::{Puzzle2dNode,Puzzle2dTargetRegion,Puzzle2dEdge,Puzzle2dKindCompatibility};
use crate::Puzzle2dSnapshot;
use std::mem::size_of;
use std::collections::TryReserveError;

fn go(_:&M,_:&Puzzle2dSnapshot,_:usize)->Verdict{Verdict::Go}

macro_rules! create{
    ($name:ident,$coll:ident,$rows:ident,$Row:ident,$Var:ident,$field:ident,$Del:ident,$Fill:ident,$disc:literal,$invariant:path,$shape:expr,$duplicate:literal)=>{
        pub mod $name{
            use super::*;
            fn is_at(s:&Puzzle2dSnapshot,at:usize,m:&M)->bool{match m{M::$Var(p)=>s.$rows.get(at).is_some_and(|r|r.id==p.$field.id),_=>unreachable!("admitted leaf")}}
            fn place(m:&M,s:&Puzzle2dSnapshot)->usize{match m{M::$Var(p)=>p.index.map_or(s.$rows.len(),|i|i.min(s.$rows.len())),_=>unreachable!("admitted leaf")}}
            fn invalid(m:&M)->Option<&'static str>{match m{M::$Var(p)=>$invariant(&p.$field),_=>unreachable!("admitted leaf")}}
            fn sel_id(m:&M)->&Text{match m{M::$Var(p)=>&p.$field.id,_=>unreachable!("admitted leaf")}}
            fn open(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize)->Result<usize,TryReserveError>{$coll::open_ins(d)}
            fn skeleton(_:&M,_:&Puzzle2dSnapshot,_:usize,rows:&mut Inverse){rows.push(M::$Del($Del{id:Text::default()}))}
            src!(row,$Row,$disc,$Var,|p|&p.$field);
            src!(row_id,Text,$disc+1,$Var,|p|&p.$field.id);
            fn put_diff(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,at:usize,v:$Row){$coll::put_ins(d,at,v)}
            fn put_id(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(M::$Del(p))=rows.first_mut(){p.id=v}}
            pub static SPEC:Spec=Spec{
                mode:Mode::Fresh{fatal:true},count:$coll::count,is_at,place,invalid,missing:Msg::Fixed(""),nested_missing:Msg::Fixed(""),duplicate:Msg::Fixed($duplicate),noop:Msg::Fixed(""),tg:TG_A,ta:Some(sel_id),tb:None,shape:$shape,check:go,open,open_bytes:$coll::ins_bytes(),row_bytes:size_of::<$Row>(),skeleton,ireserve:1,cascade:None,
                dfills:&[Fill::$Fill(Step{n:0,source:row,put:put_diff,when:always})],
                ifills:&[Fill::T(Step{n:0,source:row_id,put:put_id,when:always})],
            };
        }
    };
}
fn node_shape(m:&M)->&Text{match m{M::CreateNode(p)=>p.node.shape.as_ref().expect("invalid shape is present"),_=>unreachable!("admitted leaf")}}
create!(create_node,nodes,nodes,Puzzle2dNode,CreateNode,node,DeleteNode,N,300,node_invariant,Some(node_shape),"node already exists");
create!(create_target_region,regions,target_regions,Puzzle2dTargetRegion,CreateTargetRegion,target_region,DeleteTargetRegion,R,302,region_invariant,None,"target region already exists");

/// 🪢️ Connects two handles: the edge id, both endpoints and the optional kind and tips are cloned stepwise into the inserted row.
pub mod connect_handles{
    use super::*;
    fn is_at(s:&Puzzle2dSnapshot,at:usize,m:&M)->bool{match m{M::ConnectHandles(p)=>edges::is_at(s,at,&p.id),_=>unreachable!("admitted leaf")}}
    fn place(m:&M,s:&Puzzle2dSnapshot)->usize{match m{M::ConnectHandles(p)=>p.index.map_or(s.edges.len(),|i|i.min(s.edges.len())),_=>unreachable!("admitted leaf")}}
    fn invalid(m:&M)->Option<&'static str>{
        let M::ConnectHandles(p)=m else{unreachable!("admitted leaf")};
        finite!("gap"=>p.gap,"shift"=>p.shift,"rise"=>p.rise,"rotation"=>p.rotation,"turn"=>p.turn,"tilt"=>p.tilt,"x"=>p.x,"y"=>p.y,"tolerance"=>p.tolerance.unwrap_or(0.0));
        if p.tolerance.is_some_and(|t|t<0.0){return Some("tolerance must not be negative")}
        None
    }
    fn open(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize)->Result<usize,TryReserveError>{edges::open_ins(d)}
    fn sel_id(m:&M)->&Text{match m{M::ConnectHandles(p)=>&p.id,_=>unreachable!("admitted leaf")}}
    fn skeleton(_:&M,_:&Puzzle2dSnapshot,_:usize,rows:&mut Inverse){rows.push(M::DisconnectHandles(DisconnectHandles{id:Text::default()}))}
    src!(id,Text,310,ConnectHandles,|p|&p.id);
    src!(source,Text,311,ConnectHandles,|p|&p.source);
    src!(target,Text,312,ConnectHandles,|p|&p.target);
    src!(kind,OptText,313,ConnectHandles,|p|&p.edge_kind);
    src!(source_tip,OptText,314,ConnectHandles,|p|&p.source_tip);
    src!(target_tip,OptText,315,ConnectHandles,|p|&p.target_tip);
    fn row_mut(d:&mut Puzzle2dDiff)->Option<&mut Puzzle2dEdge>{d.edges.as_mut().and_then(|d|d.inserted.last_mut()).map(|i|&mut i.row)}
    fn put_id(d:&mut Puzzle2dDiff,m:&M,_:&Puzzle2dSnapshot,at:usize,v:Text){
        let M::ConnectHandles(p)=m else{unreachable!("admitted leaf")};
        if let Some(delta)=d.edges.as_mut(){delta.inserted.push(Puzzle2dEdgeInsertion{index:at,row:Puzzle2dEdge{id:v,source:Text::default(),target:Text::default(),edge_kind:None,gap:p.gap,shift:p.shift,rise:p.rise,rotation:p.rotation,turn:p.turn,tilt:p.tilt,x:p.x,y:p.y,source_tip:None,target_tip:None,visible:None,locked:None}})}
    }
    fn put_source(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(r)=row_mut(d){r.source=v}}
    fn put_target(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(r)=row_mut(d){r.target=v}}
    fn put_kind(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(r)=row_mut(d){r.edge_kind=v}}
    fn put_source_tip(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(r)=row_mut(d){r.source_tip=v}}
    fn put_target_tip(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(r)=row_mut(d){r.target_tip=v}}
    fn put_inverse_id(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(M::DisconnectHandles(p))=rows.first_mut(){p.id=v}}
    pub static SPEC:Spec=Spec{
        mode:Mode::Fresh{fatal:false},count:edges::count,is_at,place,invalid,missing:Msg::Fixed(""),nested_missing:Msg::Fixed(""),duplicate:Msg::Fixed(""),noop:Msg::Fixed("already connected"),tg:Tg{invalid:A,missing:NONE,nested:NONE,duplicate:NONE,noop:A},ta:Some(sel_id),tb:None,shape:None,check:go,open,open_bytes:edges::ins_bytes(),row_bytes:size_of::<Text>(),skeleton,ireserve:1,cascade:None,
        dfills:&[Fill::T(Step{n:0,source:id,put:put_id,when:always}),Fill::T(Step{n:1,source,put:put_source,when:always}),Fill::T(Step{n:2,source:target,put:put_target,when:always}),Fill::O(Step{n:0,source:kind,put:put_kind,when:always}),Fill::O(Step{n:1,source:source_tip,put:put_source_tip,when:always}),Fill::O(Step{n:2,source:target_tip,put:put_target_tip,when:always})],
        ifills:&[Fill::T(Step{n:3,source:id,put:put_inverse_id,when:always})],
    };
}

/// 🤝 Connects two kinds: source and target are cloned stepwise into the inserted pair and into the disconnect inverse.
pub mod connect_kind_compatibility{
    use super::*;
    fn count(s:&Puzzle2dSnapshot)->usize{s.meta.kind_compatibility.len()}
    fn is_at(s:&Puzzle2dSnapshot,at:usize,m:&M)->bool{match m{M::ConnectKindCompatibility(p)=>s.meta.kind_compatibility.get(at).is_some_and(|r|r.identity()==p.identity()),_=>unreachable!("admitted leaf")}}
    fn place(m:&M,s:&Puzzle2dSnapshot)->usize{let len=s.meta.kind_compatibility.len();match m{M::ConnectKindCompatibility(p)=>p.index.map_or(len,|i|i.min(len)),_=>unreachable!("admitted leaf")}}
    fn open(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize)->Result<usize,TryReserveError>{
        let mut delta=Puzzle2dKindCompatibilityDelta::default();
        delta.inserted.try_reserve_exact(1)?;
        let capacity=delta.inserted.capacity()*size_of::<Puzzle2dKindCompatibilityInsertion>();
        d.meta=Some(Puzzle2dMetaPatch{kind_compatibility:Some(delta),..Default::default()});
        Ok(capacity)
    }
    fn skeleton(_:&M,_:&Puzzle2dSnapshot,_:usize,_:&mut Inverse){}
    fn sel_source(m:&M)->&Text{match m{M::ConnectKindCompatibility(p)=>&p.source,_=>unreachable!("admitted leaf")}}
    fn sel_target(m:&M)->&Text{match m{M::ConnectKindCompatibility(p)=>&p.target,_=>unreachable!("admitted leaf")}}
    src!(source,Text,320,ConnectKindCompatibility,|p|&p.source);
    src!(target,Text,321,ConnectKindCompatibility,|p|&p.target);
    src!(id,OptText,322,ConnectKindCompatibility,|p|&p.id);
    src!(catalog_id,OptText,323,ConnectKindCompatibility,|p|&p.catalog_id);
    fn put_source(d:&mut Puzzle2dDiff,m:&M,_:&Puzzle2dSnapshot,at:usize,v:Text){
        let M::ConnectKindCompatibility(p)=m else{unreachable!("admitted leaf")};
        if let Some(delta)=d.meta.as_mut().and_then(|m|m.kind_compatibility.as_mut()){delta.inserted.push(Puzzle2dKindCompatibilityInsertion{index:at,row:Puzzle2dKindCompatibility{source:v,target:Text::default(),bidirectional:p.bidirectional,important:p.important,specificity:p.specificity,id:None,catalog_id:None}})}
    }
    fn put_target(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(row)=d.meta.as_mut().and_then(|m|m.kind_compatibility.as_mut()).and_then(|d|d.inserted.last_mut()){row.row.target=v}}
    fn put_id(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(row)=d.meta.as_mut().and_then(|m|m.kind_compatibility.as_mut()).and_then(|d|d.inserted.last_mut()){row.row.id=v}}
    fn put_inverse_source(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){rows.push(M::DisconnectKindCompatibility(DisconnectKindCompatibility{source:v,target:Text::default(),catalog_id:None,rule_id:None}))}
    fn put_inverse_target(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(M::DisconnectKindCompatibility(p))=rows.first_mut(){p.target=v}}
    fn put_catalog_id(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(row)=d.meta.as_mut().and_then(|m|m.kind_compatibility.as_mut()).and_then(|d|d.inserted.last_mut()){row.row.catalog_id=v}}
    fn put_inverse_catalog_id(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(M::DisconnectKindCompatibility(p))=rows.first_mut(){p.catalog_id=v}}
    fn put_inverse_rule_id(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(M::DisconnectKindCompatibility(p))=rows.first_mut(){p.rule_id=v}}
    fn owned(m:&M,_:&Puzzle2dSnapshot,_:usize)->bool{matches!(m,M::ConnectKindCompatibility(p) if p.catalog_id.is_some())}
    fn invalid(m:&M)->Option<&'static str>{match m{M::ConnectKindCompatibility(p)=>p.ownership_error(),_=>unreachable!("admitted leaf")}}
    pub static SPEC:Spec=Spec{
        mode:Mode::Fresh{fatal:false},count,is_at,place,invalid,missing:Msg::Fixed(""),nested_missing:Msg::Fixed(""),duplicate:Msg::Fixed(""),noop:Msg::Fixed("already connected"),tg:Tg{invalid:A|B,missing:NONE,nested:NONE,duplicate:NONE,noop:A|B},ta:Some(sel_source),tb:Some(sel_target),shape:None,check:go,open,open_bytes:size_of::<Puzzle2dKindCompatibilityInsertion>(),row_bytes:size_of::<Text>(),skeleton,ireserve:1,cascade:None,
        dfills:&[Fill::T(Step{n:0,source,put:put_source,when:always}),Fill::T(Step{n:1,source:target,put:put_target,when:always}),Fill::O(Step{n:0,source:id,put:put_id,when:always}),Fill::O(Step{n:1,source:catalog_id,put:put_catalog_id,when:owned})],
        ifills:&[Fill::T(Step{n:2,source,put:put_inverse_source,when:always}),Fill::T(Step{n:3,source:target,put:put_inverse_target,when:always}),Fill::O(Step{n:2,source:catalog_id,put:put_inverse_catalog_id,when:owned}),Fill::O(Step{n:3,source:id,put:put_inverse_rule_id,when:owned})],
    };
}

/// 🧭️ The funded insertion leaf of a mutation.
pub fn spec(m:&M)->Option<&'static Spec>{
    Some(match m{
        M::CreateNode(_)=>&create_node::SPEC,
        M::CreateTargetRegion(_)=>&create_target_region::SPEC,
        M::ConnectHandles(_)=>&connect_handles::SPEC,
        M::ConnectKindCompatibility(_)=>&connect_kind_compatibility::SPEC,
        _=>return None,
    })
}
