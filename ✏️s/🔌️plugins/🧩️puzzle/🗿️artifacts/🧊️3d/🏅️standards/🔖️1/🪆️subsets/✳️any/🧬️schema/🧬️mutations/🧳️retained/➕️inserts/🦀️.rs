//! ➕️ Funded 3D insertions: creates and connects whose row is cloned stepwise into the diff, with a delete or disconnect as inverse.
use super::{Spec,Step,Fill,Mode,Verdict,Inverse,Text,OptText,Ref,Msg,Msgs,always};
use semio_framework_diagnostic::Severity;
use super::rows::{never,objects,volumes,references,attractions};
use super::super::{Puzzle3dMutation as M,Puzzle3dSnapshot,Puzzle3dDiff};
use super::super::{DeleteObject,DeleteTargetVolume,DeleteReference,DisconnectVortices,DisconnectKindCompatibility};
use semio_s_artifact_puzzle_3d_diff::{Puzzle3dMetaPatch,Puzzle3dKindCompatibilityDelta,Puzzle3dKindCompatibilityInsertion,Puzzle3dAttractionInsertion};
use semio_s_artifact_puzzle_3d_model::{Puzzle3dObject,Puzzle3dTargetVolume,Puzzle3dReference,Puzzle3dAttraction,Puzzle3dKindCompatibility};
use std::mem::size_of;
use std::collections::TryReserveError;

fn go(_:&M,_:&Puzzle3dSnapshot,_:usize)->Verdict{Verdict::Go}

macro_rules! create{
    ($name:ident,$coll:ident,$rows:ident,$Row:ident,$Var:ident,$field:ident,$Del:ident,$Fill:ident,$disc:literal,$noun:literal)=>{
        pub mod $name{
            use super::*;
            fn is_at(s:&Puzzle3dSnapshot,at:usize,m:&M)->bool{match m{M::$Var(p)=>s.$rows.get(at).is_some_and(|r|r.id==p.$field.id),_=>unreachable!("admitted leaf")}}
            fn place(m:&M,s:&Puzzle3dSnapshot)->usize{match m{M::$Var(p)=>p.index.map_or(s.$rows.len(),|i|i.min(s.$rows.len())),_=>unreachable!("admitted leaf")}}
            fn open(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize)->Result<usize,TryReserveError>{$coll::open_ins(d)}
            fn skeleton(_:&M,_:&Puzzle3dSnapshot,_:usize,rows:&mut Inverse){rows.push(M::$Del($Del{id:Text::default()}))}
            src!(row,$Row,$disc,$Var,|p|&p.$field);
            src!(row_id,Text,$disc+1,$Var,|p|&p.$field.id);
            fn put_diff(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,at:usize,v:$Row){$coll::put_ins(d,at,v)}
            fn put_id(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(M::$Del(p))=rows.first_mut(){p.id=v}}
            pid!(pid,$Var,|p|&p.$field.id);
            pub static SPEC:Spec=Spec{
                mode:Mode::Fresh{fatal:true},count:$coll::count,is_at,place,invalid:never,check:go,open,open_bytes:$coll::ins_bytes(),row_bytes:size_of::<$Row>(),skeleton,ireserve:1,cascade:None,
                msgs:Msgs{duplicate:Some(Msg::fixed(Severity::Fatal,"mutation.duplicate-id",concat!($noun," already exists"),&[pid])),..Msgs::none()},
                dfills:&[Fill::$Fill(Step{n:0,source:row,put:put_diff,when:always})],
                ifills:&[Fill::T(Step{n:0,source:row_id,put:put_id,when:always})],
            };
        }
    };
}
create!(create_object,objects,objects,Puzzle3dObject,CreateObject,object,DeleteObject,Obj,30,"object");
create!(create_target_volume,volumes,target_volumes,Puzzle3dTargetVolume,CreateTargetVolume,target_volume,DeleteTargetVolume,Vol,32,"target volume");
create!(create_reference,references,references,Puzzle3dReference,CreateReference,reference,DeleteReference,Rfc,34,"reference");

/// 🪢️ Connects two vortices: the attraction id and both endpoints are cloned stepwise into the inserted row.
pub mod connect_vortices{
    use super::*;
    fn is_at(s:&Puzzle3dSnapshot,at:usize,m:&M)->bool{match m{M::ConnectVortices(p)=>attractions::is_at(s,at,&p.id),_=>unreachable!("admitted leaf")}}
    fn place(m:&M,s:&Puzzle3dSnapshot)->usize{match m{M::ConnectVortices(p)=>p.index.map_or(s.attractions.len(),|i|i.min(s.attractions.len())),_=>unreachable!("admitted leaf")}}
    fn open(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize)->Result<usize,TryReserveError>{attractions::open_ins(d)}
    fn skeleton(_:&M,_:&Puzzle3dSnapshot,_:usize,rows:&mut Inverse){rows.push(M::DisconnectVortices(DisconnectVortices{id:Text::default()}))}
    src!(id,Text,36,ConnectVortices,|p|&p.id);
    src!(attracting,Text,37,ConnectVortices,|p|&p.attracting);
    src!(attracted,Text,38,ConnectVortices,|p|&p.attracted);
    fn put_id(d:&mut Puzzle3dDiff,m:&M,_:&Puzzle3dSnapshot,at:usize,v:Text){
        let M::ConnectVortices(p)=m else{unreachable!("admitted leaf")};
        if let Some(delta)=d.attractions.as_mut(){delta.inserted.push(Puzzle3dAttractionInsertion{index:at,row:Puzzle3dAttraction{id:v,attracting:Text::default(),attracted:Text::default(),gap:p.gap,shift:p.shift,rise:p.rise,rotation:p.rotation,turn:p.turn,tilt:p.tilt,x:p.x,y:p.y}})}
    }
    fn put_attracting(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(row)=d.attractions.as_mut().and_then(|d|d.inserted.last_mut()){row.row.attracting=v}}
    fn put_attracted(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(row)=d.attractions.as_mut().and_then(|d|d.inserted.last_mut()){row.row.attracted=v}}
    fn put_inverse_id(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(M::DisconnectVortices(p))=rows.first_mut(){p.id=v}}
    pid!(pid,ConnectVortices,|p|&p.id);
    pub static SPEC:Spec=Spec{
        mode:Mode::Fresh{fatal:false},count:attractions::count,is_at,place,invalid:never,check:go,open,open_bytes:attractions::ins_bytes(),row_bytes:size_of::<Text>(),skeleton,ireserve:1,cascade:None,
        msgs:Msgs{same:Some(Msg::fixed(Severity::Warning,"mutation.no-op","already connected",&[pid])),..Msgs::none()},
        dfills:&[Fill::T(Step{n:0,source:id,put:put_id,when:always}),Fill::T(Step{n:1,source:attracting,put:put_attracting,when:always}),Fill::T(Step{n:2,source:attracted,put:put_attracted,when:always})],
        ifills:&[Fill::T(Step{n:3,source:id,put:put_inverse_id,when:always})],
    };
}

/// 🤝 Connects two kinds: source and target are cloned stepwise into the inserted pair and into the disconnect inverse.
pub mod connect_kind_compatibility{
    use super::*;
    fn count(s:&Puzzle3dSnapshot)->usize{s.meta.kind_compatibility.len()}
    fn is_at(s:&Puzzle3dSnapshot,at:usize,m:&M)->bool{match m{M::ConnectKindCompatibility(p)=>s.meta.kind_compatibility.get(at).is_some_and(|r|r.source==p.source&&r.target==p.target),_=>unreachable!("admitted leaf")}}
    fn place(m:&M,s:&Puzzle3dSnapshot)->usize{let len=s.meta.kind_compatibility.len();match m{M::ConnectKindCompatibility(p)=>p.index.map_or(len,|i|i.min(len)),_=>unreachable!("admitted leaf")}}
    fn open(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize)->Result<usize,TryReserveError>{
        let mut delta=Puzzle3dKindCompatibilityDelta::default();
        delta.inserted.try_reserve_exact(1)?;
        let capacity=delta.inserted.capacity()*size_of::<Puzzle3dKindCompatibilityInsertion>();
        d.meta=Some(Puzzle3dMetaPatch{kind_compatibility:Some(delta),..Default::default()});
        Ok(capacity)
    }
    fn skeleton(_:&M,_:&Puzzle3dSnapshot,_:usize,_:&mut Inverse){}
    src!(source,Text,40,ConnectKindCompatibility,|p|&p.source);
    src!(target,Text,41,ConnectKindCompatibility,|p|&p.target);
    src!(id,OptText,42,ConnectKindCompatibility,|p|&p.id);
    fn put_source(d:&mut Puzzle3dDiff,m:&M,_:&Puzzle3dSnapshot,at:usize,v:Text){
        let M::ConnectKindCompatibility(p)=m else{unreachable!("admitted leaf")};
        if let Some(delta)=d.meta.as_mut().and_then(|m|m.kind_compatibility.as_mut()){delta.inserted.push(Puzzle3dKindCompatibilityInsertion{index:at,row:Puzzle3dKindCompatibility{id:None,source:v,target:Text::default(),bidirectional:p.bidirectional,important:p.important,specificity:p.specificity}})}
    }
    fn put_target(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(row)=d.meta.as_mut().and_then(|m|m.kind_compatibility.as_mut()).and_then(|d|d.inserted.last_mut()){row.row.target=v}}
    fn put_row_id(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize,v:OptText){if let Some(row)=d.meta.as_mut().and_then(|m|m.kind_compatibility.as_mut()).and_then(|d|d.inserted.last_mut()){row.row.id=v}}
    fn put_inverse_source(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){rows.push(M::DisconnectKindCompatibility(DisconnectKindCompatibility{source:v,target:Text::default()}))}
    fn put_inverse_target(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(M::DisconnectKindCompatibility(p))=rows.first_mut(){p.target=v}}
    pid!(pid_source,ConnectKindCompatibility,|p|&p.source);
    pid!(pid_target,ConnectKindCompatibility,|p|&p.target);
    pub static SPEC:Spec=Spec{
        mode:Mode::Fresh{fatal:false},count,is_at,place,invalid:never,check:go,open,open_bytes:size_of::<Puzzle3dKindCompatibilityInsertion>(),row_bytes:size_of::<Text>(),skeleton,ireserve:1,cascade:None,
        msgs:Msgs{same:Some(Msg::fixed(Severity::Warning,"mutation.no-op","already connected",&[pid_source,pid_target])),..Msgs::none()},
        dfills:&[Fill::T(Step{n:0,source,put:put_source,when:always}),Fill::T(Step{n:1,source:target,put:put_target,when:always}),Fill::O(Step{n:0,source:id,put:put_row_id,when:always})],
        ifills:&[Fill::T(Step{n:2,source,put:put_inverse_source,when:always}),Fill::T(Step{n:3,source:target,put:put_inverse_target,when:always})],
    };
}

/// 🧭️ The funded insertion leaf of a mutation.
pub fn spec(m:&M)->Option<&'static Spec>{
    Some(match m{
        M::CreateObject(_)=>&create_object::SPEC,
        M::CreateTargetVolume(_)=>&create_target_volume::SPEC,
        M::CreateReference(_)=>&create_reference::SPEC,
        M::ConnectVortices(_)=>&connect_vortices::SPEC,
        M::ConnectKindCompatibility(_)=>&connect_kind_compatibility::SPEC,
        _=>return None,
    })
}
