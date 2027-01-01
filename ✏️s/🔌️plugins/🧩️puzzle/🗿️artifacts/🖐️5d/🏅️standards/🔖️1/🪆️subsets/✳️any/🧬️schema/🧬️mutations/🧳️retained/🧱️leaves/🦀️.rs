//! 🧱️ Funded Puzzle5d leaves: each leaf lends its table, row key, scalar verdict, exact inverse skeleton and text slots to the shared retained engine.
use super::{Dup,InsSpec,InvB,InvRow,KeySpec,M,Patch,Probe,Ref,RowSpec,S,Spec,StrSpec,Table,Text,TextSpec,OptText};
use crate::standards::v1::subsets::any::schema::diff::{Puzzle5dDiff,Puzzle5dFastenerInsertion,Puzzle5dFastenerRemoval,Puzzle5dFastenersDelta,Puzzle5dKindCompatibilityKey,Puzzle5dKindCompatibilityRemoval,Puzzle5dTargetVolumeRemoval,Puzzle5dKindCompatibilityDelta,Puzzle5dKindCompatibilityInsertion,Puzzle5dPartInsertion,Puzzle5dPartsDelta,Puzzle5dTargetVolumeInsertion,Puzzle5dTargetVolumesDelta,Puzzle5dFastenerPatch,Puzzle5dMetaPatch,Puzzle5dPart2dPatch,Puzzle5dPart3dPatch,Puzzle5dPartPatch,Puzzle5dTargetVolumePatch};
use crate::standards::v1::subsets::any::schema::document_records::{Puzzle5dFastener,Puzzle5dKindCompatibility,Puzzle5dPart,Puzzle5dTargetVolume};
use std::mem::size_of;
use crate::standards::v1::subsets::any::schema::mutations as mu;
use protocol::list_delta::RowPatch;

fn at_of(at:Option<usize>)->usize{at.expect("admitted original row")}
fn part(b:&S,at:Option<usize>)->&Puzzle5dPart{b.parts.get(at_of(at)).expect("admitted original row")}
fn volume(b:&S,at:Option<usize>)->&Puzzle5dTargetVolume{b.target_volumes.get(at_of(at)).expect("admitted original row")}
fn fastener(b:&S,at:Option<usize>)->&Puzzle5dFastener{b.fasteners.get(at_of(at)).expect("admitted original row")}
fn part_ref<'a>(b:Ref<'a,S>,at:Option<usize>)->Ref<'a,Puzzle5dPart>{let at=at_of(at);b.project(301,|s|&s.parts).project(1000+at,move|v|v.get(at).expect("admitted original row"))}
fn volume_ref<'a>(b:Ref<'a,S>,at:Option<usize>)->Ref<'a,Puzzle5dTargetVolume>{let at=at_of(at);b.project(302,|s|&s.target_volumes).project(1000+at,move|v|v.get(at).expect("admitted original row"))}
fn fastener_ref<'a>(b:Ref<'a,S>,at:Option<usize>)->Ref<'a,Puzzle5dFastener>{let at=at_of(at);b.project(303,|s|&s.fasteners).project(1000+at,move|v|v.get(at).expect("admitted original row"))}
fn part_patch(d:&mut Puzzle5dDiff)->Option<&mut Puzzle5dPartPatch>{d.parts.as_mut()?.modified.first_mut().map(|r|&mut r.patch)}
fn volume_patch(d:&mut Puzzle5dDiff)->Option<&mut Puzzle5dTargetVolumePatch>{d.target_volumes.as_mut()?.modified.first_mut().map(|r|&mut r.patch)}
fn fastener_patch(d:&mut Puzzle5dDiff)->Option<&mut Puzzle5dFastenerPatch>{d.fasteners.as_mut()?.modified.first_mut().map(|r|&mut r.patch)}
fn part_2d_patch(d:&mut Puzzle5dDiff)->Option<&mut Puzzle5dPart2dPatch>{part_patch(d)?.part_2d.as_mut()}
fn part_3d_patch(d:&mut Puzzle5dDiff)->Option<&mut Puzzle5dPart3dPatch>{part_patch(d)?.part_3d.as_mut()}
fn never(_:&mut Puzzle5dDiff,_:Text)->bool{false}

macro_rules! row_leaf{
    ($name:ident,$Var:ident,$disc:literal,$table:expr,
     probe:|$pm:ident,$pb:ident,$pat:ident|$probe:expr,
     inverse:|$im:ident,$ib:ident,$iat:ident|$inverse:expr
     $(,text:($mf:ident,|$tb:ident,$tat:ident|$base:expr,$put:expr))?)=>{
        pub mod $name{
            use super::*;
            fn key(m:&M)->&str{match m{M::$Var(p)=>&p.id,_=>unreachable!("admitted leaf")}}
            fn id<'a>(m:Ref<'a,M>)->Ref<'a,Text>{m.project($disc,|m|match m{M::$Var(p)=>&p.id,_=>unreachable!("admitted leaf")})}
            fn put_inverse(m:&mut M,v:Text)->bool{if let M::$Var(p)=m{p.id=v;true}else{false}}
            fn probe($pm:&M,$pb:&S,$pat:Option<usize>)->Probe{$probe}
            fn inverse($im:&M,$ib:&S,$iat:Option<usize>)->M{$inverse}
            $(
                fn tsource<'a>(m:Ref<'a,M>)->Ref<'a,OptText>{m.project($disc+100,|m|match m{M::$Var(p)=>&p.$mf,_=>unreachable!("admitted leaf")})}
                fn tbase<'a>($tb:Ref<'a,S>,$tat:Option<usize>)->Ref<'a,OptText>{$base}
                fn tput(d:&mut Puzzle5dDiff,v:OptText)->bool{($put)(d,v)}
                fn tinverse(m:&mut M,v:OptText)->bool{if let M::$Var(p)=m{p.$mf=v;true}else{false}}
            )?
            pub static SPEC:Spec=Spec{table:$table,key,probe,inverse,id:Some(KeySpec{source:id,base:None,put:never,put_inverse}),text:row_text!($($mf)?),ins:None};
        }
    };
}
macro_rules! row_text{
    ()=>{None};
    ($mf:ident)=>{Some(TextSpec{source:tsource,base:tbase,put_patch:tput,put_inverse:tinverse})};
}

macro_rules! doc_leaf{
    ($name:ident,$Var:ident,$disc:literal,$field:ident,
     probe:|$pm:ident,$pb:ident|$probe:expr,
     inverse:$inverse:expr,
     base:|$kb:ident|$base:expr,
     put:$put:expr)=>{
        pub mod $name{
            use super::*;
            fn key(_:&M)->&str{""}
            fn id<'a>(m:Ref<'a,M>)->Ref<'a,Text>{m.project($disc,|m|match m{M::$Var(p)=>&p.$field,_=>unreachable!("admitted leaf")})}
            fn ibase<'a>($kb:Ref<'a,S>,_:Option<usize>)->Ref<'a,Text>{$base}
            fn put(d:&mut Puzzle5dDiff,v:Text)->bool{($put)(d,v)}
            fn put_inverse(m:&mut M,v:Text)->bool{if let M::$Var(p)=m{p.$field=v;true}else{false}}
            fn probe($pm:&M,$pb:&S,_:Option<usize>)->Probe{$probe}
            fn inverse(_:&M,_:&S,_:Option<usize>)->M{$inverse}
            pub static SPEC:Spec=Spec{table:Table::Doc,key,probe,inverse,id:Some(KeySpec{source:id,base:Some(ibase),put,put_inverse}),text:None,ins:None};
        }
    };
}

doc_leaf!(change_domain,ChangeDomain,1,new_domain,
    probe:|m,b|match m{M::ChangeDomain(p) if p.new_domain!=b.domain=>Probe::Change(Patch::Doc(Puzzle5dDiff{domain:Some(Text::new()),..Default::default()})),_=>Probe::Same},
    inverse:M::ChangeDomain(mu::change_domain::ChangeDomain{new_domain:Text::new()}),
    base:|b|b.project(321,|s|&s.domain),
    put:|d:&mut Puzzle5dDiff,v:Text|{d.domain=Some(v);true});

doc_leaf!(change_description,ChangeDescription,2,new_description,
    probe:|m,b|match m{M::ChangeDescription(p) if p.new_description!=b.meta.description=>Probe::Change(Patch::Doc(Puzzle5dDiff{meta:Some(Puzzle5dMetaPatch{description:Some(Text::new())}),..Default::default()})),_=>Probe::Same},
    inverse:M::ChangeDescription(mu::change_description::ChangeDescription{new_description:Text::new()}),
    base:|b|b.project(323,|s|&s.meta).project(324,|m|&m.description),
    put:|d:&mut Puzzle5dDiff,v:Text|d.meta.as_mut().map(|m|m.description=Some(v)).is_some());

pub mod rename_puzzle5d{
    use super::*;
    fn key(_:&M)->&str{""}
    fn tsource<'a>(m:Ref<'a,M>)->Ref<'a,OptText>{m.project(103,|m|match m{M::RenamePuzzle5d(p)=>&p.new_label,_=>unreachable!("admitted leaf")})}
    fn tbase<'a>(b:Ref<'a,S>,_:Option<usize>)->Ref<'a,OptText>{b.project(322,|s|&s.label)}
    fn tput(d:&mut Puzzle5dDiff,v:OptText)->bool{d.label=Some(v);true}
    fn tinverse(m:&mut M,v:OptText)->bool{if let M::RenamePuzzle5d(p)=m{p.new_label=v;true}else{false}}
    fn probe(m:&M,b:&S,_:Option<usize>)->Probe{match m{M::RenamePuzzle5d(p) if p.new_label!=b.label=>Probe::Change(Patch::Doc(Puzzle5dDiff{label:Some(None),..Default::default()})),_=>Probe::Same}}
    fn inverse(_:&M,_:&S,_:Option<usize>)->M{M::RenamePuzzle5d(mu::rename_puzzle5d::RenamePuzzle5d{new_label:None})}
    pub static SPEC:Spec=Spec{table:Table::Doc,key,probe,inverse,id:None,text:Some(TextSpec{source:tsource,base:tbase,put_patch:tput,put_inverse:tinverse}),ins:None};
}

row_leaf!(change_part_kind,ChangePartKind,4,Table::Parts,
    probe:|m,b,at|match m{M::ChangePartKind(p)=>Probe::of(Patch::Part(Puzzle5dPartPatch{part_kind:(p.new_part_kind!=part(b,at).part_kind).then_some(None),..Default::default()})),_=>unreachable!("admitted leaf")},
    inverse:|_m,_b,_at|M::ChangePartKind(mu::change_part_kind::ChangePartKind{id:Text::new(),new_part_kind:None}),
    text:(new_part_kind,|b,at|part_ref(b,at).project(404,|r|&r.part_kind),|d:&mut Puzzle5dDiff,v|part_patch(d).map(|p|p.part_kind=Some(v)).is_some()));

row_leaf!(change_part_anchor,ChangePartAnchor,5,Table::Parts,
    probe:|m,b,at|match m{M::ChangePartAnchor(p)=>Probe::of(Patch::Part(Puzzle5dPartPatch{anchor:(p.new_anchor!=part(b,at).anchor).then_some(p.new_anchor),..Default::default()})),_=>unreachable!("admitted leaf")},
    inverse:|_m,b,at|M::ChangePartAnchor(mu::change_part_anchor::ChangePartAnchor{id:Text::new(),new_anchor:part(b,at).anchor}));

row_leaf!(move_target_volume,MoveTargetVolume,6,Table::Volumes,
    probe:|m,b,at|match m{M::MoveTargetVolume(p)=>Probe::of(Patch::Volume(Puzzle5dTargetVolumePatch{origin:(p.new_origin!=volume(b,at).origin).then_some(p.new_origin),..Default::default()})),_=>unreachable!("admitted leaf")},
    inverse:|_m,b,at|M::MoveTargetVolume(mu::move_target_volume::MoveTargetVolume{id:Text::new(),new_origin:volume(b,at).origin}));

row_leaf!(rotate_target_volume,RotateTargetVolume,7,Table::Volumes,
    probe:|m,b,at|match m{M::RotateTargetVolume(p)=>Probe::of(Patch::Volume(Puzzle5dTargetVolumePatch{orientation:(p.new_orientation!=volume(b,at).orientation).then_some(p.new_orientation),..Default::default()})),_=>unreachable!("admitted leaf")},
    inverse:|_m,b,at|M::RotateTargetVolume(mu::rotate_target_volume::RotateTargetVolume{id:Text::new(),new_orientation:volume(b,at).orientation}));

row_leaf!(scale_target_volume,ScaleTargetVolume,8,Table::Volumes,
    probe:|m,b,at|match m{M::ScaleTargetVolume(p)=>Probe::of(Patch::Volume(Puzzle5dTargetVolumePatch{scale:(p.new_scale!=volume(b,at).scale).then_some(p.new_scale),..Default::default()})),_=>unreachable!("admitted leaf")},
    inverse:|_m,b,at|M::ScaleTargetVolume(mu::scale_target_volume::ScaleTargetVolume{id:Text::new(),new_scale:volume(b,at).scale}));

row_leaf!(change_target_volume_hidden,ChangeTargetVolumeHidden,9,Table::Volumes,
    probe:|m,b,at|match m{M::ChangeTargetVolumeHidden(p)=>Probe::of(Patch::Volume(Puzzle5dTargetVolumePatch{hidden:(p.new_hidden!=volume(b,at).hidden).then_some(p.new_hidden),..Default::default()})),_=>unreachable!("admitted leaf")},
    inverse:|_m,b,at|M::ChangeTargetVolumeHidden(mu::change_target_volume_hidden::ChangeTargetVolumeHidden{id:Text::new(),new_hidden:volume(b,at).hidden}));

row_leaf!(change_target_volume_locked,ChangeTargetVolumeLocked,10,Table::Volumes,
    probe:|m,b,at|match m{M::ChangeTargetVolumeLocked(p)=>Probe::of(Patch::Volume(Puzzle5dTargetVolumePatch{locked:(p.new_locked!=volume(b,at).locked).then_some(p.new_locked),..Default::default()})),_=>unreachable!("admitted leaf")},
    inverse:|_m,b,at|M::ChangeTargetVolumeLocked(mu::change_target_volume_locked::ChangeTargetVolumeLocked{id:Text::new(),new_locked:volume(b,at).locked}));

row_leaf!(change_fastener_kind,ChangeFastenerKind,11,Table::Fasteners,
    probe:|m,b,at|match m{M::ChangeFastenerKind(p)=>Probe::of(Patch::Fastener(Puzzle5dFastenerPatch{fastener_kind:(p.new_fastener_kind!=fastener(b,at).fastener_kind).then_some(None),..Default::default()})),_=>unreachable!("admitted leaf")},
    inverse:|_m,_b,_at|M::ChangeFastenerKind(mu::change_fastener_kind::ChangeFastenerKind{id:Text::new(),new_fastener_kind:None}),
    text:(new_fastener_kind,|b,at|fastener_ref(b,at).project(411,|r|&r.fastener_kind),|d:&mut Puzzle5dDiff,v|fastener_patch(d).map(|p|p.fastener_kind=Some(v)).is_some()));

row_leaf!(replace_fastener_geometry,ReplaceFastenerGeometry,12,Table::Fasteners,
    probe:|m,b,at|match m{M::ReplaceFastenerGeometry(p)=>{let r=fastener(b,at);Probe::of(Patch::Fastener(Puzzle5dFastenerPatch{gap:(p.new_gap!=r.gap).then_some(p.new_gap),shift:(p.new_shift!=r.shift).then_some(p.new_shift),rise:(p.new_rise!=r.rise).then_some(p.new_rise),rotation:(p.new_rotation!=r.rotation).then_some(p.new_rotation),turn:(p.new_turn!=r.turn).then_some(p.new_turn),tilt:(p.new_tilt!=r.tilt).then_some(p.new_tilt),x:(p.new_x!=r.x).then_some(p.new_x),y:(p.new_y!=r.y).then_some(p.new_y),..Default::default()}))},_=>unreachable!("admitted leaf")},
    inverse:|_m,b,at|{let r=fastener(b,at);M::ReplaceFastenerGeometry(mu::replace_fastener_geometry::ReplaceFastenerGeometry{id:Text::new(),new_gap:r.gap,new_shift:r.shift,new_rise:r.rise,new_rotation:r.rotation,new_turn:r.turn,new_tilt:r.tilt,new_x:r.x,new_y:r.y})});

row_leaf!(move_part_2d,MovePart2d,13,Table::Parts,
    probe:|m,b,at|match m{M::MovePart2d(p)=>{let r=part(b,at);Probe::of(Patch::Part(Puzzle5dPartPatch{part_2d:Some(Puzzle5dPart2dPatch{x:(p.new_x!=r.part_2d.x).then_some(p.new_x),y:(p.new_y!=r.part_2d.y).then_some(p.new_y),..Default::default()}).filter(|n|!n.is_empty()),..Default::default()}))},_=>unreachable!("admitted leaf")},
    inverse:|_m,b,at|{let r=part(b,at);M::MovePart2d(mu::move_part_2d::MovePart2d{id:Text::new(),new_x:r.part_2d.x,new_y:r.part_2d.y})});

row_leaf!(replace_part_2d_geometry,ReplacePart2dGeometry,14,Table::Parts,
    probe:|m,b,at|match m{M::ReplacePart2dGeometry(p)=>{let r=part(b,at);Probe::of(Patch::Part(Puzzle5dPartPatch{part_2d:Some(Puzzle5dPart2dPatch{shape:(p.new_shape!=r.part_2d.shape).then_some(None),radius:(p.new_radius!=r.part_2d.radius).then_some(p.new_radius),width:(p.new_width!=r.part_2d.width).then_some(p.new_width),height:(p.new_height!=r.part_2d.height).then_some(p.new_height),..Default::default()}).filter(|n|!n.is_empty()),..Default::default()}))},_=>unreachable!("admitted leaf")},
    inverse:|_m,b,at|{let r=part(b,at);M::ReplacePart2dGeometry(mu::replace_part_2d_geometry::ReplacePart2dGeometry{id:Text::new(),new_shape:None,new_radius:r.part_2d.radius,new_width:r.part_2d.width,new_height:r.part_2d.height})},
    text:(new_shape,|b,at|part_ref(b,at).project(414,|r|&r.part_2d).project(514,|r|&r.shape),|d:&mut Puzzle5dDiff,v|part_2d_patch(d).map(|p|p.shape=Some(v)).is_some()));

row_leaf!(edit_part_2d_text,EditPart2dText,15,Table::Parts,
    probe:|m,b,at|match m{M::EditPart2dText(p)=>Probe::of(Patch::Part(Puzzle5dPartPatch{part_2d:Some(Puzzle5dPart2dPatch{text:(p.new_text!=part(b,at).part_2d.text).then_some(None),..Default::default()}).filter(|n|!n.is_empty()),..Default::default()})),_=>unreachable!("admitted leaf")},
    inverse:|_m,_b,_at|M::EditPart2dText(mu::edit_part_2d_text::EditPart2dText{id:Text::new(),new_text:None}),
    text:(new_text,|b,at|part_ref(b,at).project(415,|r|&r.part_2d).project(515,|r|&r.text),|d:&mut Puzzle5dDiff,v|part_2d_patch(d).map(|p|p.text=Some(v)).is_some()));

row_leaf!(change_part_2d_icon,ChangePart2dIcon,16,Table::Parts,
    probe:|m,b,at|match m{M::ChangePart2dIcon(p)=>Probe::of(Patch::Part(Puzzle5dPartPatch{part_2d:Some(Puzzle5dPart2dPatch{icon_kind:(p.new_icon_kind!=part(b,at).part_2d.icon_kind).then_some(None),..Default::default()}).filter(|n|!n.is_empty()),..Default::default()})),_=>unreachable!("admitted leaf")},
    inverse:|_m,_b,_at|M::ChangePart2dIcon(mu::change_part_2d_icon::ChangePart2dIcon{id:Text::new(),new_icon_kind:None}),
    text:(new_icon_kind,|b,at|part_ref(b,at).project(416,|r|&r.part_2d).project(516,|r|&r.icon_kind),|d:&mut Puzzle5dDiff,v|part_2d_patch(d).map(|p|p.icon_kind=Some(v)).is_some()));

row_leaf!(change_part_2d_hidden,ChangePart2dHidden,17,Table::Parts,
    probe:|m,b,at|match m{M::ChangePart2dHidden(p)=>Probe::of(Patch::Part(Puzzle5dPartPatch{part_2d:Some(Puzzle5dPart2dPatch{hidden:(p.new_hidden!=part(b,at).part_2d.hidden).then_some(p.new_hidden),..Default::default()}).filter(|n|!n.is_empty()),..Default::default()})),_=>unreachable!("admitted leaf")},
    inverse:|_m,b,at|M::ChangePart2dHidden(mu::change_part_2d_hidden::ChangePart2dHidden{id:Text::new(),new_hidden:part(b,at).part_2d.hidden}));

row_leaf!(change_part_2d_locked,ChangePart2dLocked,18,Table::Parts,
    probe:|m,b,at|match m{M::ChangePart2dLocked(p)=>Probe::of(Patch::Part(Puzzle5dPartPatch{part_2d:Some(Puzzle5dPart2dPatch{locked:(p.new_locked!=part(b,at).part_2d.locked).then_some(p.new_locked),..Default::default()}).filter(|n|!n.is_empty()),..Default::default()})),_=>unreachable!("admitted leaf")},
    inverse:|_m,b,at|M::ChangePart2dLocked(mu::change_part_2d_locked::ChangePart2dLocked{id:Text::new(),new_locked:part(b,at).part_2d.locked}));

row_leaf!(move_part_3d,MovePart3d,19,Table::Parts,
    probe:|m,b,at|match m{M::MovePart3d(p)=>Probe::of(Patch::Part(Puzzle5dPartPatch{part_3d:Some(Puzzle5dPart3dPatch{origin:(p.new_origin!=part(b,at).part_3d.origin).then_some(p.new_origin),..Default::default()}).filter(|n|!n.is_empty()),..Default::default()})),_=>unreachable!("admitted leaf")},
    inverse:|_m,b,at|M::MovePart3d(mu::move_part_3d::MovePart3d{id:Text::new(),new_origin:part(b,at).part_3d.origin}));

row_leaf!(rotate_part_3d,RotatePart3d,20,Table::Parts,
    probe:|m,b,at|match m{M::RotatePart3d(p)=>Probe::of(Patch::Part(Puzzle5dPartPatch{part_3d:Some(Puzzle5dPart3dPatch{orientation:(p.new_orientation!=part(b,at).part_3d.orientation).then_some(p.new_orientation),..Default::default()}).filter(|n|!n.is_empty()),..Default::default()})),_=>unreachable!("admitted leaf")},
    inverse:|_m,b,at|M::RotatePart3d(mu::rotate_part_3d::RotatePart3d{id:Text::new(),new_orientation:part(b,at).part_3d.orientation}));

row_leaf!(scale_part_3d,ScalePart3d,21,Table::Parts,
    probe:|m,b,at|match m{M::ScalePart3d(p)=>Probe::of(Patch::Part(Puzzle5dPartPatch{part_3d:Some(Puzzle5dPart3dPatch{scale:(p.new_scale!=part(b,at).part_3d.scale).then_some(p.new_scale),..Default::default()}).filter(|n|!n.is_empty()),..Default::default()})),_=>unreachable!("admitted leaf")},
    inverse:|_m,b,at|M::ScalePart3d(mu::scale_part_3d::ScalePart3d{id:Text::new(),new_scale:part(b,at).part_3d.scale}));

row_leaf!(change_part_3d_mesh,ChangePart3dMesh,22,Table::Parts,
    probe:|m,b,at|match m{M::ChangePart3dMesh(p)=>Probe::of(Patch::Part(Puzzle5dPartPatch{part_3d:Some(Puzzle5dPart3dPatch{mesh_url:(p.new_mesh_url!=part(b,at).part_3d.mesh_url).then_some(None),..Default::default()}).filter(|n|!n.is_empty()),..Default::default()})),_=>unreachable!("admitted leaf")},
    inverse:|_m,_b,_at|M::ChangePart3dMesh(mu::change_part_3d_mesh::ChangePart3dMesh{id:Text::new(),new_mesh_url:None}),
    text:(new_mesh_url,|b,at|part_ref(b,at).project(422,|r|&r.part_3d).project(522,|r|&r.mesh_url),|d:&mut Puzzle5dDiff,v|part_3d_patch(d).map(|p|p.mesh_url=Some(v)).is_some()));

row_leaf!(select_part_3d_representation,SelectPart3dRepresentation,53,Table::Parts,
    probe:|m,b,at|match m{M::SelectPart3dRepresentation(p)=>Probe::of(Patch::Part(Puzzle5dPartPatch{part_3d:Some(Puzzle5dPart3dPatch{representation_id:(p.new_representation_id!=part(b,at).part_3d.representation_id).then_some(None),..Default::default()}).filter(|n|!n.is_empty()),..Default::default()})),_=>unreachable!("admitted leaf")},
    inverse:|_m,_b,_at|M::SelectPart3dRepresentation(mu::select_part_3d_representation::SelectPart3dRepresentation{id:Text::new(),new_representation_id:None}),
    text:(new_representation_id,|b,at|part_ref(b,at).project(453,|r|&r.part_3d).project(553,|r|&r.representation_id),|d:&mut Puzzle5dDiff,v|part_3d_patch(d).map(|p|p.representation_id=Some(v)).is_some()));

row_leaf!(edit_part_3d_label,EditPart3dLabel,23,Table::Parts,
    probe:|m,b,at|match m{M::EditPart3dLabel(p)=>Probe::of(Patch::Part(Puzzle5dPartPatch{part_3d:Some(Puzzle5dPart3dPatch{label:(p.new_label!=part(b,at).part_3d.label).then_some(None),..Default::default()}).filter(|n|!n.is_empty()),..Default::default()})),_=>unreachable!("admitted leaf")},
    inverse:|_m,_b,_at|M::EditPart3dLabel(mu::edit_part_3d_label::EditPart3dLabel{id:Text::new(),new_label:None}),
    text:(new_label,|b,at|part_ref(b,at).project(423,|r|&r.part_3d).project(523,|r|&r.label),|d:&mut Puzzle5dDiff,v|part_3d_patch(d).map(|p|p.label=Some(v)).is_some()));

fn grown<T>(row:T)->Result<(Vec<T>,usize),()>{let mut rows=Vec::new();rows.try_reserve_exact(1).map_err(|_|())?;rows.push(row);let bytes=rows.capacity()*size_of::<T>();Ok((rows,bytes))}
fn clamp(index:Option<usize>,len:usize)->usize{index.map_or(len,|index|index.min(len))}

pub mod create_part{
    use super::*;
    fn key(_:&M)->&str{""}
    fn probe(_:&M,_:&S,_:Option<usize>)->Probe{Probe::Same}
    fn id<'a>(m:Ref<'a,M>)->Ref<'a,Text>{m.project(31,|m|match m{M::CreatePart(p)=>&p.part.id,_=>unreachable!("admitted leaf")})}
    fn part<'a>(m:Ref<'a,M>)->Ref<'a,Puzzle5dPart>{m.project(131,|m|match m{M::CreatePart(p)=>&p.part,_=>unreachable!("admitted leaf")})}
    fn inverse(_:&M,_:&S,_:Option<usize>)->M{M::DeletePart(mu::delete_part::DeletePart{id:Text::new()})}
    fn put_inverse(m:&mut M,v:Text)->bool{if let M::DeletePart(p)=m{p.id=v;true}else{false}}
    fn found(m:&M,b:&S,at:usize)->Option<bool>{let M::CreatePart(p)=m else{return None};b.parts.get(at).map(|r|r.id==p.part.id)}
    fn start(m:&M,b:&S,_:Option<usize>)->Result<(Puzzle5dDiff,usize),()>{
        let M::CreatePart(p)=m else{return Err(())};
        let (rows,bytes)=grown(Puzzle5dPartInsertion{index:clamp(p.index,b.parts.len()),row:Puzzle5dPart::default()})?;
        Ok((Puzzle5dDiff{parts:Some(Puzzle5dPartsDelta{inserted:rows,..Default::default()}),..Default::default()},bytes))
    }
    fn put_row(d:&mut Puzzle5dDiff,v:Puzzle5dPart)->bool{d.parts.as_mut().and_then(|t|t.inserted.first_mut()).map(|i|i.row=v).is_some()}
    pub static SPEC:Spec=Spec{table:Table::Parts,key,probe,inverse,id:Some(KeySpec{source:id,base:None,put:never,put_inverse}),text:None,ins:Some(InsSpec{
        head:size_of::<Puzzle5dPartInsertion>(),capacity:size_of::<Puzzle5dPartInsertion>(),found,dup:Dup::Fatal,start,remove:false,inv_chain:&[1],chain:&[24],a:None,b:None,part:Some(RowSpec{source:part,put:put_row}),volume:None,inv_a:None,inv_b:None,inv_part:None,inv_volume:None})};
}

pub mod create_target_volume{
    use super::*;
    fn key(_:&M)->&str{""}
    fn probe(_:&M,_:&S,_:Option<usize>)->Probe{Probe::Same}
    fn id<'a>(m:Ref<'a,M>)->Ref<'a,Text>{m.project(32,|m|match m{M::CreateTargetVolume(p)=>&p.target_volume.id,_=>unreachable!("admitted leaf")})}
    fn volume<'a>(m:Ref<'a,M>)->Ref<'a,Puzzle5dTargetVolume>{m.project(132,|m|match m{M::CreateTargetVolume(p)=>&p.target_volume,_=>unreachable!("admitted leaf")})}
    fn inverse(_:&M,_:&S,_:Option<usize>)->M{M::DeleteTargetVolume(mu::delete_target_volume::DeleteTargetVolume{id:Text::new()})}
    fn put_inverse(m:&mut M,v:Text)->bool{if let M::DeleteTargetVolume(p)=m{p.id=v;true}else{false}}
    fn found(m:&M,b:&S,at:usize)->Option<bool>{let M::CreateTargetVolume(p)=m else{return None};b.target_volumes.get(at).map(|r|r.id==p.target_volume.id)}
    fn start(m:&M,b:&S,_:Option<usize>)->Result<(Puzzle5dDiff,usize),()>{
        let M::CreateTargetVolume(p)=m else{return Err(())};
        let (rows,bytes)=grown(Puzzle5dTargetVolumeInsertion{index:clamp(p.index,b.target_volumes.len()),row:Puzzle5dTargetVolume::default()})?;
        Ok((Puzzle5dDiff{target_volumes:Some(Puzzle5dTargetVolumesDelta{inserted:rows,..Default::default()}),..Default::default()},bytes))
    }
    fn put_row(d:&mut Puzzle5dDiff,v:Puzzle5dTargetVolume)->bool{d.target_volumes.as_mut().and_then(|t|t.inserted.first_mut()).map(|i|i.row=v).is_some()}
    pub static SPEC:Spec=Spec{table:Table::Volumes,key,probe,inverse,id:Some(KeySpec{source:id,base:None,put:never,put_inverse}),text:None,ins:Some(InsSpec{
        head:size_of::<Puzzle5dTargetVolumeInsertion>(),capacity:size_of::<Puzzle5dTargetVolumeInsertion>(),found,dup:Dup::Fatal,start,remove:false,inv_chain:&[1],chain:&[26],a:None,b:None,part:None,volume:Some(RowSpec{source:volume,put:put_row}),inv_a:None,inv_b:None,inv_part:None,inv_volume:None})};
}

pub mod connect_grips{
    use super::*;
    fn key(_:&M)->&str{""}
    fn probe(_:&M,_:&S,_:Option<usize>)->Probe{Probe::Same}
    fn id<'a>(m:Ref<'a,M>)->Ref<'a,Text>{m.project(33,|m|match m{M::ConnectGrips(p)=>&p.id,_=>unreachable!("admitted leaf")})}
    fn source<'a>(m:Ref<'a,M>)->Ref<'a,Text>{m.project(133,|m|match m{M::ConnectGrips(p)=>&p.source,_=>unreachable!("admitted leaf")})}
    fn target<'a>(m:Ref<'a,M>)->Ref<'a,Text>{m.project(233,|m|match m{M::ConnectGrips(p)=>&p.target,_=>unreachable!("admitted leaf")})}
    fn tsource<'a>(m:Ref<'a,M>)->Ref<'a,OptText>{m.project(333,|m|match m{M::ConnectGrips(p)=>&p.fastener_kind,_=>unreachable!("admitted leaf")})}
    fn tbase<'a>(_:Ref<'a,S>,_:Option<usize>)->Ref<'a,OptText>{unreachable!("an insertion never reads a base text")}
    fn inverse(_:&M,_:&S,_:Option<usize>)->M{M::DisconnectGrips(mu::disconnect_grips::DisconnectGrips{id:Text::new()})}
    fn put_inverse(m:&mut M,v:Text)->bool{if let M::DisconnectGrips(p)=m{p.id=v;true}else{false}}
    fn put_id(d:&mut Puzzle5dDiff,v:Text)->bool{row(d).map(|r|r.id=v).is_some()}
    fn put_source(d:&mut Puzzle5dDiff,v:Text)->bool{row(d).map(|r|r.source=v).is_some()}
    fn put_target(d:&mut Puzzle5dDiff,v:Text)->bool{row(d).map(|r|r.target=v).is_some()}
    fn put_kind(d:&mut Puzzle5dDiff,v:OptText)->bool{row(d).map(|r|r.fastener_kind=v).is_some()}
    fn tinverse(_:&mut M,_:OptText)->bool{false}
    fn row(d:&mut Puzzle5dDiff)->Option<&mut Puzzle5dFastener>{d.fasteners.as_mut()?.inserted.first_mut().map(|i|&mut i.row)}
    fn found(m:&M,b:&S,at:usize)->Option<bool>{let M::ConnectGrips(p)=m else{return None};b.fasteners.get(at).map(|r|r.id==p.id)}
    fn start(m:&M,b:&S,_:Option<usize>)->Result<(Puzzle5dDiff,usize),()>{
        let M::ConnectGrips(p)=m else{return Err(())};
        let fastener=Puzzle5dFastener{id:Text::new(),source:Text::new(),target:Text::new(),fastener_kind:None,gap:p.gap,shift:p.shift,rise:p.rise,rotation:p.rotation,turn:p.turn,tilt:p.tilt,x:p.x,y:p.y};
        let (rows,bytes)=grown(Puzzle5dFastenerInsertion{index:clamp(p.index,b.fasteners.len()),row:fastener})?;
        Ok((Puzzle5dDiff{fasteners:Some(Puzzle5dFastenersDelta{inserted:rows,..Default::default()}),..Default::default()},bytes))
    }
    pub static SPEC:Spec=Spec{table:Table::Fasteners,key,probe,inverse,id:Some(KeySpec{source:id,base:None,put:put_id,put_inverse}),text:Some(TextSpec{source:tsource,base:tbase,put_patch:put_kind,put_inverse:tinverse}),ins:Some(InsSpec{
        head:size_of::<Puzzle5dFastenerInsertion>(),capacity:size_of::<Puzzle5dFastenerInsertion>(),found,dup:Dup::Noop,start,remove:false,inv_chain:&[1],chain:&[4,20,22,6],a:Some(StrSpec{source,put:put_source}),b:Some(StrSpec{source:target,put:put_target}),part:None,volume:None,inv_a:None,inv_b:None,inv_part:None,inv_volume:None})};
}

pub mod connect_kind_compatibility{
    use super::*;
    fn key(_:&M)->&str{""}
    fn probe(_:&M,_:&S,_:Option<usize>)->Probe{Probe::Same}
    fn id<'a>(m:Ref<'a,M>)->Ref<'a,Text>{m.project(34,|m|match m{M::ConnectKindCompatibility(p)=>&p.source,_=>unreachable!("admitted leaf")})}
    fn source<'a>(m:Ref<'a,M>)->Ref<'a,Text>{m.project(134,|m|match m{M::ConnectKindCompatibility(p)=>&p.source,_=>unreachable!("admitted leaf")})}
    fn target<'a>(m:Ref<'a,M>)->Ref<'a,Text>{m.project(234,|m|match m{M::ConnectKindCompatibility(p)=>&p.target,_=>unreachable!("admitted leaf")})}
    fn inverse(_:&M,_:&S,_:Option<usize>)->M{M::DisconnectKindCompatibility(mu::disconnect_kind_compatibility::DisconnectKindCompatibility{source:Text::new(),target:Text::new()})}
    fn put_inverse(m:&mut M,v:Text)->bool{if let M::DisconnectKindCompatibility(p)=m{p.source=v;true}else{false}}
    fn inverse_target<'a>(m:Ref<'a,M>,_:Ref<'a,S>,_:Option<usize>)->Ref<'a,Text>{target(m)}
    fn put_inverse_target(m:&mut M,v:Text)->bool{if let M::DisconnectKindCompatibility(p)=m{p.target=v;true}else{false}}
    fn row(d:&mut Puzzle5dDiff)->Option<&mut Puzzle5dKindCompatibility>{d.kind_compatibility.as_mut()?.inserted.first_mut().map(|i|&mut i.row)}
    fn put_source(d:&mut Puzzle5dDiff,v:Text)->bool{row(d).map(|r|r.source=v).is_some()}
    fn put_target(d:&mut Puzzle5dDiff,v:Text)->bool{row(d).map(|r|r.target=v).is_some()}
    fn found(m:&M,b:&S,at:usize)->Option<bool>{let M::ConnectKindCompatibility(p)=m else{return None};b.kind_compatibility.get(at).map(|r|r.source==p.source&&r.target==p.target)}
    fn start(m:&M,b:&S,_:Option<usize>)->Result<(Puzzle5dDiff,usize),()>{
        let M::ConnectKindCompatibility(p)=m else{return Err(())};
        let row=Puzzle5dKindCompatibility{source:Text::new(),target:Text::new(),bidirectional:p.bidirectional,important:p.important,specificity:p.specificity};
        let (rows,bytes)=grown(Puzzle5dKindCompatibilityInsertion{index:clamp(p.index,b.kind_compatibility.len()),row})?;
        Ok((Puzzle5dDiff{kind_compatibility:Some(Puzzle5dKindCompatibilityDelta{inserted:rows,..Default::default()}),..Default::default()},bytes))
    }
    pub static SPEC:Spec=Spec{table:Table::Compat,key,probe,inverse,id:Some(KeySpec{source:id,base:None,put:never,put_inverse}),text:None,ins:Some(InsSpec{
        head:size_of::<Puzzle5dKindCompatibilityInsertion>(),capacity:size_of::<Puzzle5dKindCompatibilityInsertion>(),found,dup:Dup::Noop,start,remove:false,inv_chain:&[1,5],chain:&[20,22],a:Some(StrSpec{source,put:put_source}),b:Some(StrSpec{source:target,put:put_target}),part:None,volume:None,inv_a:None,inv_b:Some(InvB{source:inverse_target,put:put_inverse_target}),inv_part:None,inv_volume:None})};
}

pub mod delete_target_volume{
    use super::*;
    fn key(_:&M)->&str{""}
    fn probe(_:&M,_:&S,_:Option<usize>)->Probe{Probe::Same}
    fn id<'a>(m:Ref<'a,M>)->Ref<'a,Text>{m.project(35,|m|match m{M::DeleteTargetVolume(p)=>&p.id,_=>unreachable!("admitted leaf")})}
    fn inverse(_:&M,_:&S,at:Option<usize>)->M{M::CreateTargetVolume(mu::create_target_volume::CreateTargetVolume{target_volume:Puzzle5dTargetVolume::default(),index:at})}
    fn put_inverse(_:&mut M,_:Text)->bool{false}
    fn put_id(d:&mut Puzzle5dDiff,v:Text)->bool{d.target_volumes.as_mut().and_then(|t|t.removed.first_mut()).map(|r|r.id=v).is_some()}
    fn volume<'a>(b:Ref<'a,S>,at:Option<usize>)->Ref<'a,Puzzle5dTargetVolume>{volume_ref(b,at)}
    fn put_volume(m:&mut M,v:Puzzle5dTargetVolume)->bool{if let M::CreateTargetVolume(p)=m{p.target_volume=v;true}else{false}}
    fn found(m:&M,b:&S,at:usize)->Option<bool>{let M::DeleteTargetVolume(p)=m else{return None};b.target_volumes.get(at).map(|r|r.id==p.id)}
    fn start(_:&M,_:&S,at:Option<usize>)->Result<(Puzzle5dDiff,usize),()>{
        let (rows,bytes)=grown(Puzzle5dTargetVolumeRemoval{id:Text::new(),index:at.ok_or(())?})?;
        Ok((Puzzle5dDiff{target_volumes:Some(Puzzle5dTargetVolumesDelta{removed:rows,..Default::default()}),..Default::default()},bytes))
    }
    pub static SPEC:Spec=Spec{table:Table::Volumes,key,probe,inverse,id:Some(KeySpec{source:id,base:None,put:put_id,put_inverse}),text:None,ins:Some(InsSpec{
        head:size_of::<Puzzle5dTargetVolumeRemoval>(),capacity:size_of::<Puzzle5dTargetVolumeRemoval>(),found,dup:Dup::Noop,start,remove:true,inv_chain:&[9],chain:&[4],a:None,b:None,part:None,volume:None,inv_a:None,inv_b:None,inv_part:None,inv_volume:Some(InvRow{source:volume,put:put_volume})})};
}

pub mod disconnect_grips{
    use super::*;
    fn key(_:&M)->&str{""}
    fn probe(_:&M,_:&S,_:Option<usize>)->Probe{Probe::Same}
    fn id<'a>(m:Ref<'a,M>)->Ref<'a,Text>{m.project(36,|m|match m{M::DisconnectGrips(p)=>&p.id,_=>unreachable!("admitted leaf")})}
    fn base_id<'a>(b:Ref<'a,S>,at:Option<usize>)->Ref<'a,Text>{fastener_ref(b,at).project(436,|r|&r.id)}
    fn base_source<'a>(_:Ref<'a,M>,b:Ref<'a,S>,at:Option<usize>)->Ref<'a,Text>{fastener_ref(b,at).project(536,|r|&r.source)}
    fn base_target<'a>(_:Ref<'a,M>,b:Ref<'a,S>,at:Option<usize>)->Ref<'a,Text>{fastener_ref(b,at).project(636,|r|&r.target)}
    fn base_kind<'a>(b:Ref<'a,S>,at:Option<usize>)->Ref<'a,OptText>{fastener_ref(b,at).project(736,|r|&r.fastener_kind)}
    fn tsource<'a>(_:Ref<'a,M>)->Ref<'a,OptText>{unreachable!("a removal never reads a command text")}
    fn inverse(_:&M,b:&S,at:Option<usize>)->M{
        let r=fastener(b,at);
        M::ConnectGrips(mu::connect_grips::ConnectGrips{id:Text::new(),source:Text::new(),target:Text::new(),fastener_kind:None,gap:r.gap,shift:r.shift,rise:r.rise,rotation:r.rotation,turn:r.turn,tilt:r.tilt,x:r.x,y:r.y,index:at})
    }
    fn put_inverse(m:&mut M,v:Text)->bool{if let M::ConnectGrips(p)=m{p.id=v;true}else{false}}
    fn put_source(m:&mut M,v:Text)->bool{if let M::ConnectGrips(p)=m{p.source=v;true}else{false}}
    fn put_target(m:&mut M,v:Text)->bool{if let M::ConnectGrips(p)=m{p.target=v;true}else{false}}
    fn put_kind(m:&mut M,v:OptText)->bool{if let M::ConnectGrips(p)=m{p.fastener_kind=v;true}else{false}}
    fn put_patch(_:&mut Puzzle5dDiff,_:OptText)->bool{false}
    fn put_id(d:&mut Puzzle5dDiff,v:Text)->bool{d.fasteners.as_mut().and_then(|t|t.removed.first_mut()).map(|r|r.id=v).is_some()}
    fn found(m:&M,b:&S,at:usize)->Option<bool>{let M::DisconnectGrips(p)=m else{return None};b.fasteners.get(at).map(|r|r.id==p.id)}
    fn start(_:&M,_:&S,at:Option<usize>)->Result<(Puzzle5dDiff,usize),()>{
        let (rows,bytes)=grown(Puzzle5dFastenerRemoval{id:Text::new(),index:at.ok_or(())?})?;
        Ok((Puzzle5dDiff{fasteners:Some(Puzzle5dFastenersDelta{removed:rows,..Default::default()}),..Default::default()},bytes))
    }
    fn text_base<'a>(b:Ref<'a,S>,at:Option<usize>)->Ref<'a,OptText>{base_kind(b,at)}
    pub static SPEC:Spec=Spec{table:Table::Fasteners,key,probe,inverse,id:Some(KeySpec{source:id,base:Some(base_id),put:put_id,put_inverse}),text:Some(TextSpec{source:tsource,base:text_base,put_patch,put_inverse:put_kind}),ins:Some(InsSpec{
        head:size_of::<Puzzle5dFastenerRemoval>(),capacity:size_of::<Puzzle5dFastenerRemoval>(),found,dup:Dup::Noop,start,remove:true,inv_chain:&[1,7,5,3],chain:&[4],a:None,b:None,part:None,volume:None,inv_a:Some(InvB{source:base_source,put:put_source}),inv_b:Some(InvB{source:base_target,put:put_target}),inv_part:None,inv_volume:None})};
}

pub mod disconnect_kind_compatibility{
    use super::*;
    fn key(_:&M)->&str{""}
    fn probe(_:&M,_:&S,_:Option<usize>)->Probe{Probe::Same}
    fn source<'a>(m:Ref<'a,M>)->Ref<'a,Text>{m.project(37,|m|match m{M::DisconnectKindCompatibility(p)=>&p.source,_=>unreachable!("admitted leaf")})}
    fn target<'a>(m:Ref<'a,M>)->Ref<'a,Text>{m.project(137,|m|match m{M::DisconnectKindCompatibility(p)=>&p.target,_=>unreachable!("admitted leaf")})}
    fn compat<'a>(b:Ref<'a,S>,at:Option<usize>)->Ref<'a,Puzzle5dKindCompatibility>{let at=at_of(at);b.project(304,|s|&s.kind_compatibility).project(1000+at,move|v|v.get(at).expect("admitted original row"))}
    fn base_source<'a>(b:Ref<'a,S>,at:Option<usize>)->Ref<'a,Text>{compat(b,at).project(437,|r|&r.source)}
    fn base_target<'a>(_:Ref<'a,M>,b:Ref<'a,S>,at:Option<usize>)->Ref<'a,Text>{compat(b,at).project(537,|r|&r.target)}
    fn inverse(_:&M,b:&S,at:Option<usize>)->M{
        let r=b.kind_compatibility.get(at_of(at)).expect("admitted original row");
        M::ConnectKindCompatibility(mu::connect_kind_compatibility::ConnectKindCompatibility{source:Text::new(),target:Text::new(),bidirectional:r.bidirectional,important:r.important,specificity:r.specificity,index:at})
    }
    fn put_inverse(m:&mut M,v:Text)->bool{if let M::ConnectKindCompatibility(p)=m{p.source=v;true}else{false}}
    fn put_inverse_target(m:&mut M,v:Text)->bool{if let M::ConnectKindCompatibility(p)=m{p.target=v;true}else{false}}
    fn removal(d:&mut Puzzle5dDiff)->Option<&mut Puzzle5dKindCompatibilityKey>{d.kind_compatibility.as_mut()?.removed.first_mut().map(|r|&mut r.id)}
    fn put_source(d:&mut Puzzle5dDiff,v:Text)->bool{removal(d).map(|k|k.source=v).is_some()}
    fn put_target(d:&mut Puzzle5dDiff,v:Text)->bool{removal(d).map(|k|k.target=v).is_some()}
    fn found(m:&M,b:&S,at:usize)->Option<bool>{let M::DisconnectKindCompatibility(p)=m else{return None};b.kind_compatibility.get(at).map(|r|r.source==p.source&&r.target==p.target)}
    fn start(_:&M,_:&S,at:Option<usize>)->Result<(Puzzle5dDiff,usize),()>{
        let (rows,bytes)=grown(Puzzle5dKindCompatibilityRemoval{id:Puzzle5dKindCompatibilityKey{source:Text::new(),target:Text::new()},index:at.ok_or(())?})?;
        Ok((Puzzle5dDiff{kind_compatibility:Some(Puzzle5dKindCompatibilityDelta{removed:rows,..Default::default()}),..Default::default()},bytes))
    }
    pub static SPEC:Spec=Spec{table:Table::Compat,key,probe,inverse,id:Some(KeySpec{source,base:Some(base_source),put:never,put_inverse}),text:None,ins:Some(InsSpec{
        head:size_of::<Puzzle5dKindCompatibilityRemoval>(),capacity:size_of::<Puzzle5dKindCompatibilityRemoval>(),found,dup:Dup::Noop,start,remove:true,inv_chain:&[1,5],chain:&[20,22],a:Some(StrSpec{source,put:put_source}),b:Some(StrSpec{source:target,put:put_target}),part:None,volume:None,inv_a:None,inv_b:Some(InvB{source:base_target,put:put_inverse_target}),inv_part:None,inv_volume:None})};
}

/// 🧭️ The funded leaf spec of a command, or `None` for a leaf that is not funded yet.
pub(crate) fn spec(m:&M)->Option<&'static Spec>{
    Some(match m{
        M::ChangeDomain(_)=>&change_domain::SPEC,
        M::ChangeDescription(_)=>&change_description::SPEC,
        M::RenamePuzzle5d(_)=>&rename_puzzle5d::SPEC,
        M::ChangePartKind(_)=>&change_part_kind::SPEC,
        M::ChangePartAnchor(_)=>&change_part_anchor::SPEC,
        M::MoveTargetVolume(_)=>&move_target_volume::SPEC,
        M::RotateTargetVolume(_)=>&rotate_target_volume::SPEC,
        M::ScaleTargetVolume(_)=>&scale_target_volume::SPEC,
        M::ChangeTargetVolumeHidden(_)=>&change_target_volume_hidden::SPEC,
        M::ChangeTargetVolumeLocked(_)=>&change_target_volume_locked::SPEC,
        M::ChangeFastenerKind(_)=>&change_fastener_kind::SPEC,
        M::ReplaceFastenerGeometry(_)=>&replace_fastener_geometry::SPEC,
        M::MovePart2d(_)=>&move_part_2d::SPEC,
        M::ReplacePart2dGeometry(_)=>&replace_part_2d_geometry::SPEC,
        M::EditPart2dText(_)=>&edit_part_2d_text::SPEC,
        M::ChangePart2dIcon(_)=>&change_part_2d_icon::SPEC,
        M::ChangePart2dHidden(_)=>&change_part_2d_hidden::SPEC,
        M::ChangePart2dLocked(_)=>&change_part_2d_locked::SPEC,
        M::MovePart3d(_)=>&move_part_3d::SPEC,
        M::RotatePart3d(_)=>&rotate_part_3d::SPEC,
        M::ScalePart3d(_)=>&scale_part_3d::SPEC,
        M::ChangePart3dMesh(_)=>&change_part_3d_mesh::SPEC,
        M::SelectPart3dRepresentation(_)=>&select_part_3d_representation::SPEC,
        M::EditPart3dLabel(_)=>&edit_part_3d_label::SPEC,
        M::CreatePart(_)=>&create_part::SPEC,
        M::CreateTargetVolume(_)=>&create_target_volume::SPEC,
        M::ConnectGrips(_)=>&connect_grips::SPEC,
        M::ConnectKindCompatibility(_)=>&connect_kind_compatibility::SPEC,
        M::DeleteTargetVolume(_)=>&delete_target_volume::SPEC,
        M::DisconnectGrips(_)=>&disconnect_grips::SPEC,
        M::DisconnectKindCompatibility(_)=>&disconnect_kind_compatibility::SPEC,
        _=>return None,
    })
}
