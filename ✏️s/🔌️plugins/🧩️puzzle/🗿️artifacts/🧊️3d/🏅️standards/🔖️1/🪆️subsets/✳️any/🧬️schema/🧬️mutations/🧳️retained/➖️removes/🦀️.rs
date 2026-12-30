//! ➖️ Funded 3D removals: deletes and disconnects whose removed row is cloned stepwise into the create or connect inverse, the object delete with the cascade of the severed attractions.
use super::{Spec,Step,Fill,Mode,Verdict,Inverse,Text,OptText,Ref,Msg,Msgs,always};
use semio_framework_diagnostic::Severity;
use super::rows::{never,zero,objects,volumes,references,attractions};
use super::cascades;
use super::super::{Puzzle3dMutation as M,Puzzle3dSnapshot,Puzzle3dDiff};
use super::super::{CreateObject,CreateTargetVolume,CreateReference,ConnectVortices,ConnectKindCompatibility};
use semio_s_artifact_puzzle_3d_diff::{Puzzle3dMetaPatch,Puzzle3dKindCompatibilityDelta,Puzzle3dKindCompatibilityRemoval,Puzzle3dKindCompatibilityKey};
use semio_s_artifact_puzzle_3d_model::{Puzzle3dObject,Puzzle3dTargetVolume,Puzzle3dReference};
use std::mem::size_of;
use std::collections::TryReserveError;

fn go(_:&M,_:&Puzzle3dSnapshot,_:usize)->Verdict{Verdict::Go}

macro_rules! delete{
    ($name:ident,$coll:ident,$Var:ident,$Create:ident,$field:ident,$Row:ident,$Fill:ident,$disc:literal,$cascade:expr,$noun:literal)=>{
        pub mod $name{
            use super::*;
            fn is_at(s:&Puzzle3dSnapshot,at:usize,m:&M)->bool{match m{M::$Var(p)=>$coll::is_at(s,at,&p.id),_=>unreachable!("admitted leaf")}}
            fn open(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize)->Result<usize,TryReserveError>{$coll::open_rem(d)}
            fn skeleton(_:&M,_:&Puzzle3dSnapshot,_:usize,_:&mut Inverse){}
            src!(id,Text,$disc,$Var,|p|&p.id);
            pid!(pid,$Var,|p|&p.id);
            fn base<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle3dSnapshot>,at:usize)->Ref<'a,$Row>{$coll::base_row(s,at,1)}
            fn put_diff(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,at:usize,v:Text){$coll::put_rem(d,at,v)}
            fn put_inverse(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,at:usize,v:$Row){rows.push(M::$Create($Create{$field:v,index:Some(at)}))}
            pub static SPEC:Spec=Spec{
                mode:Mode::Target,count:$coll::count,is_at,place:zero,invalid:never,check:go,open,open_bytes:$coll::rem_bytes(),row_bytes:$coll::rem_bytes(),skeleton,ireserve:1,cascade:$cascade,
                msgs:Msgs{missing:Some(Msg::missing($noun,&[pid])),..Msgs::none()},
                dfills:&[Fill::T(Step{n:0,source:id,put:put_diff,when:always})],
                ifills:&[Fill::$Fill(Step{n:0,source:base,put:put_inverse,when:always})],
            };
        }
    };
}
delete!(delete_target_volume,volumes,DeleteTargetVolume,CreateTargetVolume,target_volume,Puzzle3dTargetVolume,Vol,50,None,"target volume");
delete!(delete_reference,references,DeleteReference,CreateReference,reference,Puzzle3dReference,Rfc,51,None,"reference");
delete!(delete_object,objects,DeleteObject,CreateObject,object,Puzzle3dObject,Obj,70,Some(&cascades::DELETE_OBJECT),"object");

/// ✂️ Disconnects two vortices: the attraction id is cloned into the removal and the whole attraction into the connect inverse.
pub mod disconnect_vortices{
    use super::*;
    fn is_at(s:&Puzzle3dSnapshot,at:usize,m:&M)->bool{match m{M::DisconnectVortices(p)=>attractions::is_at(s,at,&p.id),_=>unreachable!("admitted leaf")}}
    fn open(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize)->Result<usize,TryReserveError>{attractions::open_rem(d)}
    fn skeleton(_:&M,s:&Puzzle3dSnapshot,at:usize,rows:&mut Inverse){let r=attractions::row(s,at);rows.push(M::ConnectVortices(ConnectVortices{id:Text::default(),attracting:Text::default(),attracted:Text::default(),gap:r.gap,shift:r.shift,rise:r.rise,rotation:r.rotation,turn:r.turn,tilt:r.tilt,x:r.x,y:r.y,index:Some(at)}))}
    src!(id,Text,52,DisconnectVortices,|p|&p.id);
    fn base_id<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle3dSnapshot>,at:usize)->Ref<'a,Text>{attractions::base_row(s,at,1).project(53,|r|&r.id)}
    fn base_attracting<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle3dSnapshot>,at:usize)->Ref<'a,Text>{attractions::base_row(s,at,1).project(54,|r|&r.attracting)}
    fn base_attracted<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle3dSnapshot>,at:usize)->Ref<'a,Text>{attractions::base_row(s,at,1).project(55,|r|&r.attracted)}
    fn put_diff(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,at:usize,v:Text){attractions::put_rem(d,at,v)}
    fn put_row_id(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(M::ConnectVortices(p))=rows.first_mut(){p.id=v}}
    fn put_attracting(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(M::ConnectVortices(p))=rows.first_mut(){p.attracting=v}}
    fn put_attracted(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(M::ConnectVortices(p))=rows.first_mut(){p.attracted=v}}
    pid!(pid,DisconnectVortices,|p|&p.id);
    pub static SPEC:Spec=Spec{
        mode:Mode::Target,count:attractions::count,is_at,place:zero,invalid:never,check:go,open,open_bytes:attractions::rem_bytes(),row_bytes:attractions::rem_bytes(),skeleton,ireserve:1,cascade:None,
        msgs:Msgs{missing:Some(Msg::missing("vortices",&[pid])),..Msgs::none()},
        dfills:&[Fill::T(Step{n:0,source:id,put:put_diff,when:always})],
        ifills:&[Fill::T(Step{n:1,source:base_id,put:put_row_id,when:always}),Fill::T(Step{n:2,source:base_attracting,put:put_attracting,when:always}),Fill::T(Step{n:3,source:base_attracted,put:put_attracted,when:always})],
    };
}

/// 💔 Disconnects two kinds: the pair is cloned into the removal and into the connect inverse.
pub mod disconnect_kind_compatibility{
    use super::*;
    fn count(s:&Puzzle3dSnapshot)->usize{s.meta.kind_compatibility.len()}
    fn is_at(s:&Puzzle3dSnapshot,at:usize,m:&M)->bool{match m{M::DisconnectKindCompatibility(p)=>s.meta.kind_compatibility.get(at).is_some_and(|r|r.source==p.source&&r.target==p.target),_=>unreachable!("admitted leaf")}}
    fn open(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize)->Result<usize,TryReserveError>{
        let mut delta=Puzzle3dKindCompatibilityDelta::default();
        delta.removed.try_reserve_exact(1)?;
        let capacity=delta.removed.capacity()*size_of::<Puzzle3dKindCompatibilityRemoval>();
        d.meta=Some(Puzzle3dMetaPatch{kind_compatibility:Some(delta),..Default::default()});
        Ok(capacity)
    }
    fn skeleton(_:&M,s:&Puzzle3dSnapshot,at:usize,rows:&mut Inverse){let r=&s.meta.kind_compatibility[at];rows.push(M::ConnectKindCompatibility(ConnectKindCompatibility{id:None,source:Text::default(),target:Text::default(),bidirectional:r.bidirectional,important:r.important,specificity:r.specificity,index:Some(at)}))}
    src!(source,Text,56,DisconnectKindCompatibility,|p|&p.source);
    src!(target,Text,57,DisconnectKindCompatibility,|p|&p.target);
    fn base_row<'a>(s:Ref<'a,Puzzle3dSnapshot>,at:usize)->Ref<'a,semio_s_artifact_puzzle_3d_model::Puzzle3dKindCompatibility>{s.project(3,|s|&s.meta).project(4,|m|&m.kind_compatibility).project(at,move|v|v.get(at).expect("admitted original row"))}
    fn base_source<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle3dSnapshot>,at:usize)->Ref<'a,Text>{base_row(s,at).project(58,|r|&r.source)}
    fn base_target<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle3dSnapshot>,at:usize)->Ref<'a,Text>{base_row(s,at).project(59,|r|&r.target)}
    fn base_id<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle3dSnapshot>,at:usize)->Ref<'a,OptText>{base_row(s,at).project(60,|r|&r.id)}
    fn put_source(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,at:usize,v:Text){if let Some(delta)=d.meta.as_mut().and_then(|m|m.kind_compatibility.as_mut()){delta.removed.push(Puzzle3dKindCompatibilityRemoval{id:Puzzle3dKindCompatibilityKey{source:v,target:Text::default()},index:at})}}
    fn put_target(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(row)=d.meta.as_mut().and_then(|m|m.kind_compatibility.as_mut()).and_then(|d|d.removed.last_mut()){row.id.target=v}}
    fn put_inverse_source(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(M::ConnectKindCompatibility(p))=rows.first_mut(){p.source=v}}
    fn put_inverse_target(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(M::ConnectKindCompatibility(p))=rows.first_mut(){p.target=v}}
    fn put_inverse_id(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:OptText){if let Some(M::ConnectKindCompatibility(p))=rows.first_mut(){p.id=v}}
    pid!(pid_source,DisconnectKindCompatibility,|p|&p.source);
    pid!(pid_target,DisconnectKindCompatibility,|p|&p.target);
    pub static SPEC:Spec=Spec{
        mode:Mode::Target,count,is_at,place:zero,invalid:never,check:go,open,open_bytes:size_of::<Puzzle3dKindCompatibilityRemoval>(),row_bytes:size_of::<Puzzle3dKindCompatibilityRemoval>(),skeleton,ireserve:1,cascade:None,
        msgs:Msgs{missing:Some(Msg::fixed(Severity::Error,"mutation.target-missing","kind-compatibility not found",&[pid_source,pid_target])),..Msgs::none()},
        dfills:&[Fill::T(Step{n:0,source,put:put_source,when:always}),Fill::T(Step{n:1,source:target,put:put_target,when:always})],
        ifills:&[Fill::T(Step{n:2,source:base_source,put:put_inverse_source,when:always}),Fill::T(Step{n:3,source:base_target,put:put_inverse_target,when:always}),Fill::O(Step{n:0,source:base_id,put:put_inverse_id,when:always})],
    };
}

/// 🧭️ The funded removal leaf of a mutation.
pub fn spec(m:&M)->Option<&'static Spec>{
    Some(match m{
        M::DeleteObject(_)=>&delete_object::SPEC,
        M::DeleteTargetVolume(_)=>&delete_target_volume::SPEC,
        M::DeleteReference(_)=>&delete_reference::SPEC,
        M::DisconnectVortices(_)=>&disconnect_vortices::SPEC,
        M::DisconnectKindCompatibility(_)=>&disconnect_kind_compatibility::SPEC,
        _=>return None,
    })
}
