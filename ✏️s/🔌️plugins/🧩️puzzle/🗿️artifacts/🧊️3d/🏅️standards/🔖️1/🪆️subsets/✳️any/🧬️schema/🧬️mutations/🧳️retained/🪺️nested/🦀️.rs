//! 🪺️ Funded 3D nested edits: vortex additions, removals and replacements whose diff patches one object and whose vortex is cloned stepwise.
use super::{Spec,Step,Fill,Mode,Verdict,Inverse,Text,OptText,Ref,Msg,Msgs,always};
use protocol::RetainedDiagnosticPart as P;
use semio_framework_diagnostic::Severity;
use super::cascades;
use super::rows::{never,zero,objects};
use super::super::{Puzzle3dMutation as M,Puzzle3dSnapshot,Puzzle3dDiff};
use super::super::{AddObjectVortex,RemoveObjectVortex,ReplaceObjectVortex};
use semio_s_artifact_puzzle_3d_diff::{Puzzle3dObjectsDelta,Puzzle3dObjectModification,Puzzle3dObjectPatch,Puzzle3dVorticesDelta,Puzzle3dVortexInsertion,Puzzle3dVortexModification,Puzzle3dVortexPatch,Puzzle3dVortexRemoval};
use semio_s_artifact_puzzle_3d_model::{Puzzle3dVortex,Puzzle3dObject};
use std::mem::size_of;
use std::collections::TryReserveError;

fn object(s:&Puzzle3dSnapshot,at:usize)->&Puzzle3dObject{objects::row(s,at)}

fn vortex_of<'a>(s:&'a Puzzle3dSnapshot,at:usize,id:&str)->Option<&'a Puzzle3dVortex>{object(s,at).vortices.iter().find(|v|v.id==id)}

fn open_nested(d:&mut Puzzle3dDiff,vortices:Puzzle3dVorticesDelta,reserve_inserted:bool,reserve_modified:bool,reserve_removed:bool)->Result<usize,TryReserveError>{
    let mut vortices=vortices;
    if reserve_inserted{vortices.inserted.try_reserve_exact(1)?}
    if reserve_modified{vortices.modified.try_reserve_exact(1)?}
    if reserve_removed{vortices.removed.try_reserve_exact(1)?}
    let inner=vortices.inserted.capacity()*size_of::<Puzzle3dVortexInsertion>()+vortices.modified.capacity()*size_of::<Puzzle3dVortexModification>()+vortices.removed.capacity()*size_of::<Puzzle3dVortexRemoval>();
    let mut delta=Puzzle3dObjectsDelta::default();
    delta.modified.try_reserve_exact(1)?;
    delta.modified.push(Puzzle3dObjectModification{id:Text::default(),patch:Puzzle3dObjectPatch{vortices:Some(vortices),..Default::default()}});
    let outer=delta.modified.capacity()*size_of::<Puzzle3dObjectModification>();
    d.objects=Some(delta);
    Ok(inner+outer)
}

fn vortices_mut(d:&mut Puzzle3dDiff)->Option<&mut Puzzle3dVorticesDelta>{d.objects.as_mut().and_then(|d|d.modified.first_mut()).and_then(|m|m.patch.vortices.as_mut())}

/// ➕ Adds one vortex to an object: the vortex is cloned stepwise into the inserted row and the object and vortex ids into the remove inverse.
pub mod add_object_vortex{
    use super::*;
    fn is_at(s:&Puzzle3dSnapshot,at:usize,m:&M)->bool{match m{M::AddObjectVortex(p)=>objects::is_at(s,at,&p.object_id),_=>unreachable!("admitted leaf")}}
    fn check(m:&M,s:&Puzzle3dSnapshot,at:usize)->Verdict{let M::AddObjectVortex(p)=m else{unreachable!("admitted leaf")};if vortex_of(s,at,&p.vortex.id).is_some(){Verdict::Same}else{Verdict::Go}}
    fn open(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize)->Result<usize,TryReserveError>{open_nested(d,Puzzle3dVorticesDelta::default(),true,false,false)}
    fn skeleton(_:&M,_:&Puzzle3dSnapshot,_:usize,_:&mut Inverse){}
    src!(vortex,Puzzle3dVortex,60,AddObjectVortex,|p|&p.vortex);
    src!(object_id,Text,61,AddObjectVortex,|p|&p.object_id);
    src!(vortex_id,Text,62,AddObjectVortex,|p|&p.vortex.id);
    fn put_vortex(d:&mut Puzzle3dDiff,m:&M,s:&Puzzle3dSnapshot,at:usize,v:Puzzle3dVortex){
        let M::AddObjectVortex(p)=m else{unreachable!("admitted leaf")};
        let len=object(s,at).vortices.len();
        if let Some(delta)=vortices_mut(d){delta.inserted.push(Puzzle3dVortexInsertion{index:p.index.map_or(len,|i|i.min(len)),row:v})}
    }
    fn put_object_id(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){rows.push(M::RemoveObjectVortex(RemoveObjectVortex{object_id:v,vortex_id:Text::default()}))}
    fn put_vortex_id(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(M::RemoveObjectVortex(p))=rows.first_mut(){p.vortex_id=v}}
    pid!(pid_object,AddObjectVortex,|p|&p.object_id);
    pid!(pid_vortex,AddObjectVortex,|p|&p.vortex.id);
    pub static SPEC:Spec=Spec{
        mode:Mode::Target,count:objects::count,is_at,place:zero,invalid:never,check,open,open_bytes:objects::mod_bytes()+size_of::<Puzzle3dVortexInsertion>(),row_bytes:size_of::<Puzzle3dVortex>(),skeleton,ireserve:1,cascade:None,
        msgs:Msgs{missing:Some(Msg::missing("object-vortex",&[pid_object])),same:Some(Msg::parts(Severity::Warning,"mutation.no-op",&[P::Text("Vortex \""),P::Detail(0),P::Text("\" already exists on object \""),P::Detail(1),P::Text("\".")],&[pid_vortex,pid_object])),..Msgs::none()},
        dfills:&[Fill::V(Step{n:0,source:vortex,put:put_vortex,when:always}),Fill::T(Step{n:0,source:object_id,put:objects::put_mod_id,when:always})],
        ifills:&[Fill::T(Step{n:1,source:object_id,put:put_object_id,when:always}),Fill::T(Step{n:2,source:vortex_id,put:put_vortex_id,when:always})],
    };
}

/// 🔌 Replaces one vortex of an object: the differing optional texts are cloned stepwise into the vortex patch and the base vortex into the replace inverse.
pub mod replace_object_vortex{
    use super::*;
    fn invalid(m:&M)->bool{match m{M::ReplaceObjectVortex(p)=>p.new_vortex.id!=p.vortex_id,_=>unreachable!("admitted leaf")}}
    fn is_at(s:&Puzzle3dSnapshot,at:usize,m:&M)->bool{match m{M::ReplaceObjectVortex(p)=>objects::is_at(s,at,&p.object_id),_=>unreachable!("admitted leaf")}}
    fn patch(p:&ReplaceObjectVortex,base:&Puzzle3dVortex)->Puzzle3dVortexPatch{
        let next=&p.new_vortex;
        Puzzle3dVortexPatch{vortex_kind:(next.vortex_kind!=base.vortex_kind).then_some(None),label:(next.label!=base.label).then_some(None),position:(next.position!=base.position).then_some(next.position),direction:(next.direction!=base.direction).then_some(next.direction),radius:(next.radius!=base.radius).then_some(next.radius),hidden:(next.hidden!=base.hidden).then_some(next.hidden),locked:(next.locked!=base.locked).then_some(next.locked)}
    }
    fn is_empty(p:&Puzzle3dVortexPatch)->bool{p.vortex_kind.is_none()&&p.label.is_none()&&p.position.is_none()&&p.direction.is_none()&&p.radius.is_none()&&p.hidden.is_none()&&p.locked.is_none()}
    fn check(m:&M,s:&Puzzle3dSnapshot,at:usize)->Verdict{
        let M::ReplaceObjectVortex(p)=m else{unreachable!("admitted leaf")};
        match vortex_of(s,at,&p.vortex_id){None=>Verdict::Missing,Some(base)=>if is_empty(&patch(p,base)){Verdict::Same}else{Verdict::Go}}
    }
    fn open(d:&mut Puzzle3dDiff,m:&M,s:&Puzzle3dSnapshot,at:usize)->Result<usize,TryReserveError>{
        let M::ReplaceObjectVortex(p)=m else{unreachable!("admitted leaf")};
        let base=vortex_of(s,at,&p.vortex_id).expect("admitted original vortex");
        let mut vortices=Puzzle3dVorticesDelta::default();
        vortices.modified.try_reserve_exact(1)?;
        vortices.modified.push(Puzzle3dVortexModification{id:Text::default(),patch:patch(p,base)});
        open_nested(d,vortices,false,false,false)
    }
    fn skeleton(_:&M,_:&Puzzle3dSnapshot,_:usize,_:&mut Inverse){}
    fn kind_differs(m:&M,s:&Puzzle3dSnapshot,at:usize)->bool{let M::ReplaceObjectVortex(p)=m else{unreachable!("admitted leaf")};vortex_of(s,at,&p.vortex_id).is_some_and(|b|p.new_vortex.vortex_kind!=b.vortex_kind)}
    fn label_differs(m:&M,s:&Puzzle3dSnapshot,at:usize)->bool{let M::ReplaceObjectVortex(p)=m else{unreachable!("admitted leaf")};vortex_of(s,at,&p.vortex_id).is_some_and(|b|p.new_vortex.label!=b.label)}
    src!(object_id,Text,63,ReplaceObjectVortex,|p|&p.object_id);
    src!(vortex_id,Text,64,ReplaceObjectVortex,|p|&p.vortex_id);
    src!(kind,OptText,65,ReplaceObjectVortex,|p|&p.new_vortex.vortex_kind);
    src!(label,OptText,66,ReplaceObjectVortex,|p|&p.new_vortex.label);
    fn base_vortex<'a>(m:Ref<'a,M>,s:Ref<'a,Puzzle3dSnapshot>,at:usize)->Ref<'a,Puzzle3dVortex>{
        let M::ReplaceObjectVortex(p)=m.get() else{unreachable!("admitted leaf")};
        let idx=object(s.get(),at).vortices.iter().position(|v|v.id==p.vortex_id).expect("admitted original vortex");
        objects::base_row(s,at,1).project(67,|o|&o.vortices).project(idx,move|v|v.get(idx).expect("admitted original vortex"))
    }
    fn put_vortex_id(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(row)=vortices_mut(d).and_then(|d|d.modified.first_mut()){row.id=v}}
    fn put_kind(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize,v:OptText){if let Some(row)=vortices_mut(d).and_then(|d|d.modified.first_mut()){row.patch.vortex_kind=Some(v)}}
    fn put_label(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize,v:OptText){if let Some(row)=vortices_mut(d).and_then(|d|d.modified.first_mut()){row.patch.label=Some(v)}}
    fn put_inverse_vortex(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Puzzle3dVortex){rows.push(M::ReplaceObjectVortex(ReplaceObjectVortex{object_id:Text::default(),vortex_id:Text::default(),new_vortex:v}))}
    fn put_inverse_object(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(M::ReplaceObjectVortex(p))=rows.first_mut(){p.object_id=v}}
    fn put_inverse_vortex_id(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(M::ReplaceObjectVortex(p))=rows.first_mut(){p.vortex_id=v}}
    pid!(pid_object,ReplaceObjectVortex,|p|&p.object_id);
    pid!(pid_vortex,ReplaceObjectVortex,|p|&p.vortex_id);
    pub static SPEC:Spec=Spec{
        mode:Mode::Target,count:objects::count,is_at,place:zero,invalid,check,open,open_bytes:objects::mod_bytes()+size_of::<Puzzle3dVortexModification>(),row_bytes:size_of::<Puzzle3dVortexModification>(),skeleton,ireserve:1,cascade:None,
        msgs:Msgs{missing:Some(Msg::missing("object-vortex",&[pid_object])),second:Some(Msg::vortex_missing(&[pid_vortex,pid_object])),same:Some(Msg::same(&[pid_object])),invariant:Some(Msg::fixed(Severity::Fatal,"mutation.invariant","a replacement vortex keeps the addressed vortex's id",&[pid_object,pid_vortex])),..Msgs::none()},
        dfills:&[Fill::T(Step{n:0,source:object_id,put:objects::put_mod_id,when:always}),Fill::T(Step{n:1,source:vortex_id,put:put_vortex_id,when:always}),Fill::O(Step{n:0,source:kind,put:put_kind,when:kind_differs}),Fill::O(Step{n:1,source:label,put:put_label,when:label_differs})],
        ifills:&[Fill::V(Step{n:1,source:base_vortex,put:put_inverse_vortex,when:always}),Fill::T(Step{n:2,source:object_id,put:put_inverse_object,when:always}),Fill::T(Step{n:3,source:vortex_id,put:put_inverse_vortex_id,when:always})],
    };
}

/// ➖ Removes one vortex of an object: the vortex id is cloned stepwise into the nested removal and the object and the vortex into the add inverse that follows the reconnects of the severed attractions.
pub mod remove_object_vortex{
    use super::*;
    fn is_at(s:&Puzzle3dSnapshot,at:usize,m:&M)->bool{match m{M::RemoveObjectVortex(p)=>objects::is_at(s,at,&p.object_id),_=>unreachable!("admitted leaf")}}
    fn check(m:&M,s:&Puzzle3dSnapshot,at:usize)->Verdict{let M::RemoveObjectVortex(p)=m else{unreachable!("admitted leaf")};if vortex_of(s,at,&p.vortex_id).is_some(){Verdict::Go}else{Verdict::Missing}}
    fn open(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize)->Result<usize,TryReserveError>{open_nested(d,Puzzle3dVorticesDelta::default(),false,false,true)}
    fn skeleton(_:&M,_:&Puzzle3dSnapshot,_:usize,_:&mut Inverse){}
    fn position(m:&M,s:&Puzzle3dSnapshot,at:usize)->usize{let M::RemoveObjectVortex(p)=m else{unreachable!("admitted leaf")};object(s,at).vortices.iter().position(|v|v.id==p.vortex_id).expect("admitted original vortex")}
    src!(object_id,Text,68,RemoveObjectVortex,|p|&p.object_id);
    src!(vortex_id,Text,69,RemoveObjectVortex,|p|&p.vortex_id);
    fn base_vortex<'a>(m:Ref<'a,M>,s:Ref<'a,Puzzle3dSnapshot>,at:usize)->Ref<'a,Puzzle3dVortex>{
        let idx=position(m.get(),s.get(),at);
        objects::base_row(s,at,1).project(71,|o|&o.vortices).project(idx,move|v|v.get(idx).expect("admitted original vortex"))
    }
    fn put_vortex_id(d:&mut Puzzle3dDiff,m:&M,s:&Puzzle3dSnapshot,at:usize,v:Text){let index=position(m,s,at);if let Some(delta)=vortices_mut(d){delta.removed.push(Puzzle3dVortexRemoval{id:v,index})}}
    fn put_inverse_vortex(rows:&mut Inverse,m:&M,s:&Puzzle3dSnapshot,at:usize,v:Puzzle3dVortex){rows.push(M::AddObjectVortex(AddObjectVortex{object_id:Text::default(),vortex:v,index:Some(position(m,s,at))}))}
    fn put_inverse_object(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(M::AddObjectVortex(p))=rows.last_mut(){p.object_id=v}}
    pid!(pid_object,RemoveObjectVortex,|p|&p.object_id);
    pid!(pid_vortex,RemoveObjectVortex,|p|&p.vortex_id);
    pub static SPEC:Spec=Spec{
        mode:Mode::Target,count:objects::count,is_at,place:zero,invalid:never,check,open,open_bytes:objects::mod_bytes()+size_of::<Puzzle3dVortexRemoval>(),row_bytes:objects::mod_bytes(),skeleton,ireserve:1,cascade:Some(&cascades::REMOVE_VORTEX),
        msgs:Msgs{missing:Some(Msg::missing("object-vortex",&[pid_object])),second:Some(Msg::vortex_missing(&[pid_vortex,pid_object])),..Msgs::none()},
        dfills:&[Fill::T(Step{n:0,source:object_id,put:objects::put_mod_id,when:always}),Fill::T(Step{n:1,source:vortex_id,put:put_vortex_id,when:always})],
        ifills:&[Fill::V(Step{n:0,source:base_vortex,put:put_inverse_vortex,when:always}),Fill::T(Step{n:2,source:object_id,put:put_inverse_object,when:always})],
    };
}

/// 🧭️ The funded nested leaf of a mutation.
pub fn spec(m:&M)->Option<&'static Spec>{
    Some(match m{
        M::AddObjectVortex(_)=>&add_object_vortex::SPEC,
        M::ReplaceObjectVortex(_)=>&replace_object_vortex::SPEC,
        M::RemoveObjectVortex(_)=>&remove_object_vortex::SPEC,
        _=>return None,
    })
}
