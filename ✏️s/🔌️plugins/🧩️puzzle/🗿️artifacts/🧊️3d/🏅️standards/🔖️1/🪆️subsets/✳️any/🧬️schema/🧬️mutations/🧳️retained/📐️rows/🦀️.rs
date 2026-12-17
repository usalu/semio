//! 📐️ Funded 3D single-row leaves: object, target-volume, reference and attraction edits that patch one addressed row, plus the document-wide edits, each lending its field access to the shared retained engine.
use super::{Spec,Step,Fill,Mode,Verdict,Inverse,Text,OptText,OptCat,Ref,Msg,Msgs,always};
use protocol::RetainedDiagnosticPart as P;
use semio_framework_diagnostic::Severity;
use super::super::{Puzzle3dMutation as M,Puzzle3dSnapshot,Puzzle3dDiff};
use semio_s_artifact_puzzle_3d_diff::{Puzzle3dObjectsDelta,Puzzle3dObjectModification,Puzzle3dObjectPatch,Puzzle3dObjectInsertion,Puzzle3dObjectRemoval,Puzzle3dTargetVolumesDelta,Puzzle3dTargetVolumeModification,Puzzle3dTargetVolumePatch,Puzzle3dTargetVolumeInsertion,Puzzle3dTargetVolumeRemoval,Puzzle3dReferencesDelta,Puzzle3dReferenceModification,Puzzle3dReferencePatch,Puzzle3dReferenceInsertion,Puzzle3dReferenceRemoval,Puzzle3dAttractionsDelta,Puzzle3dAttractionModification,Puzzle3dAttractionPatch,Puzzle3dAttractionInsertion,Puzzle3dAttractionRemoval,Puzzle3dMetaPatch};
use semio_s_artifact_puzzle_3d_model::{Puzzle3dObject,Puzzle3dTargetVolume,Puzzle3dReference,Puzzle3dAttraction,Puzzle3dReferenceSource};
use super::super::{MoveObject,RotateObject,ScaleObject,ChangeObjectAnchor,ChangeObjectHidden,ChangeObjectLocked,ChangeObjectKind,EditObjectLabel,ChangeObjectMesh,MoveTargetVolume,RotateTargetVolume,ScaleTargetVolume,ChangeTargetVolumeHidden,ChangeTargetVolumeLocked,MoveReference,ResizeReference,ChangeReferenceHidden,ChangeReferenceLocked,ReplaceAttractionGeometry,ReplaceReferenceSource,ChangeDomain,ReplaceKindCatalogs};
use std::mem::size_of;
use std::collections::TryReserveError;

pub(crate) fn never(_:&M)->bool{false}
pub(crate) fn zero(_:&M,_:&Puzzle3dSnapshot)->usize{0}

macro_rules! src{($name:ident,$T:ty,$d:expr,$Var:ident,|$p:ident|$e:expr)=>{fn $name<'a>(m:Ref<'a,M>,_:Ref<'a,Puzzle3dSnapshot>,_:usize)->Ref<'a,$T>{m.project($d,|m|match m{M::$Var($p)=>$e,_=>unreachable!("admitted leaf")})}}}

macro_rules! pid{($name:ident,$Var:ident,|$p:ident|$e:expr)=>{fn $name(m:&M)->&str{match m{M::$Var($p)=>$e.as_str(),_=>unreachable!("admitted leaf")}}}}

macro_rules! collection{
    ($coll:ident,$rows:ident,$Delta:ident,$Mod:ident,$Patch:ident,$Ins:ident,$Rem:ident,$Row:ident,$noun:literal)=>{
        pub mod $coll{
            use super::*;
            pub const NOUN:&str=$noun;
            pub fn count(s:&Puzzle3dSnapshot)->usize{s.$rows.len()}
            pub fn is_at(s:&Puzzle3dSnapshot,at:usize,id:&str)->bool{s.$rows.get(at).is_some_and(|row|row.id==id)}
            pub const fn mod_bytes()->usize{size_of::<$Mod>()}
            pub const fn ins_bytes()->usize{size_of::<$Ins>()}
            pub const fn rem_bytes()->usize{size_of::<$Rem>()}
            pub fn open_mod(d:&mut Puzzle3dDiff,patch:$Patch)->Result<usize,TryReserveError>{
                let mut delta=$Delta::default();
                delta.modified.try_reserve_exact(1)?;
                delta.modified.push($Mod{id:Text::default(),patch});
                let capacity=delta.modified.capacity()*size_of::<$Mod>();
                d.$rows=Some(delta);
                Ok(capacity)
            }
            pub fn put_mod_id(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(row)=d.$rows.as_mut().and_then(|d|d.modified.first_mut()){row.id=v}}
            #[allow(dead_code)] pub fn patch_mut(d:&mut Puzzle3dDiff)->Option<&mut $Patch>{d.$rows.as_mut().and_then(|d|d.modified.first_mut()).map(|row|&mut row.patch)}
            pub fn open_ins(d:&mut Puzzle3dDiff)->Result<usize,TryReserveError>{
                let mut delta=$Delta::default();
                delta.inserted.try_reserve_exact(1)?;
                let capacity=delta.inserted.capacity()*size_of::<$Ins>();
                d.$rows=Some(delta);
                Ok(capacity)
            }
            #[allow(dead_code)] pub fn put_ins(d:&mut Puzzle3dDiff,at:usize,row:$Row){if let Some(delta)=d.$rows.as_mut(){delta.inserted.push($Ins{index:at,row})}}
            pub fn open_rem(d:&mut Puzzle3dDiff)->Result<usize,TryReserveError>{
                let mut delta=$Delta::default();
                delta.removed.try_reserve_exact(1)?;
                let capacity=delta.removed.capacity()*size_of::<$Rem>();
                d.$rows=Some(delta);
                Ok(capacity)
            }
            #[allow(dead_code)] pub fn open_rem_n(d:&mut Puzzle3dDiff,n:usize)->Result<usize,TryReserveError>{
                let mut delta=$Delta::default();
                delta.removed.try_reserve_exact(n)?;
                let capacity=delta.removed.capacity()*size_of::<$Rem>();
                d.$rows=Some(delta);
                Ok(capacity)
            }
            pub fn put_rem(d:&mut Puzzle3dDiff,at:usize,id:Text){if let Some(delta)=d.$rows.as_mut(){delta.removed.push($Rem{id,index:at})}}
            pub fn row<'a>(s:&'a Puzzle3dSnapshot,at:usize)->&'a $Row{s.$rows.get(at).expect("admitted original row")}
            pub fn base_row<'a>(s:Ref<'a,Puzzle3dSnapshot>,at:usize,disc:usize)->Ref<'a,$Row>{s.project(disc,|s|&s.$rows).project(at,move|v|v.get(at).expect("admitted original row"))}
        }
    };
}
collection!(objects,objects,Puzzle3dObjectsDelta,Puzzle3dObjectModification,Puzzle3dObjectPatch,Puzzle3dObjectInsertion,Puzzle3dObjectRemoval,Puzzle3dObject,"object");
collection!(volumes,target_volumes,Puzzle3dTargetVolumesDelta,Puzzle3dTargetVolumeModification,Puzzle3dTargetVolumePatch,Puzzle3dTargetVolumeInsertion,Puzzle3dTargetVolumeRemoval,Puzzle3dTargetVolume,"target-volume");
collection!(references,references,Puzzle3dReferencesDelta,Puzzle3dReferenceModification,Puzzle3dReferencePatch,Puzzle3dReferenceInsertion,Puzzle3dReferenceRemoval,Puzzle3dReference,"reference");
collection!(attractions,attractions,Puzzle3dAttractionsDelta,Puzzle3dAttractionModification,Puzzle3dAttractionPatch,Puzzle3dAttractionInsertion,Puzzle3dAttractionRemoval,Puzzle3dAttraction,"attraction");

macro_rules! leaf{
    ($name:ident,$coll:ident,$rows:ident,$Row:ident,$Patch:ident,$Var:ident,$disc:literal,
     same:|$sp:ident,$sr:ident|$same:expr,
     patch:|$pp:ident,$pr:ident|$patch:expr,
     inverse:|$ir:ident|$make:expr
     $(,text:($mf:ident,$rf:ident))?)=>{
        pub mod $name{
            use super::*;
            fn id<'a>(m:Ref<'a,M>,_:Ref<'a,Puzzle3dSnapshot>,_:usize)->Ref<'a,Text>{m.project($disc,|m|match m{M::$Var(p)=>&p.id,_=>unreachable!("admitted leaf")})}
            fn is_at(s:&Puzzle3dSnapshot,at:usize,m:&M)->bool{match m{M::$Var(p)=>$coll::is_at(s,at,&p.id),_=>unreachable!("admitted leaf")}}
            fn put_inverse_id(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(M::$Var(p))=rows.first_mut(){p.id=v}}
            fn check(m:&M,s:&Puzzle3dSnapshot,at:usize)->Verdict{let $sp=m;let $sr=$coll::row(s,at);if $same{Verdict::Same}else{Verdict::Go}}
            fn patch(m:&M,r:&$Row)->$Patch{let $pp=m;let $pr=r;$patch}
            fn open(d:&mut Puzzle3dDiff,m:&M,s:&Puzzle3dSnapshot,at:usize)->Result<usize,TryReserveError>{$coll::open_mod(d,patch(m,$coll::row(s,at)))}
            fn skeleton(_:&M,s:&Puzzle3dSnapshot,at:usize,rows:&mut Inverse){let $ir=$coll::row(s,at);rows.push($make)}
            $(
                fn tsource<'a>(m:Ref<'a,M>,_:Ref<'a,Puzzle3dSnapshot>,_:usize)->Ref<'a,OptText>{m.project($disc+100,|m|match m{M::$Var(p)=>&p.$mf,_=>unreachable!("admitted leaf")})}
                fn tbase<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle3dSnapshot>,at:usize)->Ref<'a,OptText>{$coll::base_row(s,at,1).project($disc+200,|r|&r.$rf)}
                fn tdiff(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize,v:OptText){if let Some(p)=$coll::patch_mut(d){p.$rf=Some(v)}}
                fn tinverse(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:OptText){if let Some(M::$Var(p))=rows.first_mut(){p.$mf=v}}
            )?
            pid!(pid,$Var,|p|&p.id);
            pub static SPEC:Spec=Spec{
                mode:Mode::Target,count:$coll::count,is_at,place:zero,invalid:never,check,open,open_bytes:$coll::mod_bytes(),row_bytes:$coll::mod_bytes(),skeleton,ireserve:1,cascade:None,
                msgs:Msgs{missing:Some(Msg::missing($coll::NOUN,&[pid])),same:Some(Msg::same(&[pid])),..Msgs::none()},
                dfills:&[Fill::T(Step{n:0,source:id,put:$coll::put_mod_id,when:always})$(,Fill::O(Step{n:{let _=stringify!($mf);0},source:tsource,put:tdiff,when:always}))?],
                ifills:&[Fill::T(Step{n:1,source:id,put:put_inverse_id,when:always})$(,Fill::O(Step{n:{let _=stringify!($mf);1},source:tbase,put:tinverse,when:always}))?],
            };
        }
    };
}

leaf!(move_object,objects,objects,Puzzle3dObject,Puzzle3dObjectPatch,MoveObject,1,same:|m,r|{let M::MoveObject(p)=m else{unreachable!("admitted leaf")};p.new_origin==r.origin},patch:|m,r|{let M::MoveObject(p)=m else{unreachable!("admitted leaf")};Puzzle3dObjectPatch{origin:(p.new_origin!=r.origin).then_some(p.new_origin),..Default::default()}},inverse:|r|M::MoveObject(MoveObject{id:Text::default(),new_origin:r.origin.clone()}));
leaf!(rotate_object,objects,objects,Puzzle3dObject,Puzzle3dObjectPatch,RotateObject,2,same:|m,r|{let M::RotateObject(p)=m else{unreachable!("admitted leaf")};p.new_orientation==r.orientation},patch:|m,r|{let M::RotateObject(p)=m else{unreachable!("admitted leaf")};Puzzle3dObjectPatch{orientation:(p.new_orientation!=r.orientation).then_some(p.new_orientation),..Default::default()}},inverse:|r|M::RotateObject(RotateObject{id:Text::default(),new_orientation:r.orientation.clone()}));
leaf!(scale_object,objects,objects,Puzzle3dObject,Puzzle3dObjectPatch,ScaleObject,3,same:|m,r|{let M::ScaleObject(p)=m else{unreachable!("admitted leaf")};p.new_scale==r.scale},patch:|m,r|{let M::ScaleObject(p)=m else{unreachable!("admitted leaf")};Puzzle3dObjectPatch{scale:(p.new_scale!=r.scale).then_some(p.new_scale),..Default::default()}},inverse:|r|M::ScaleObject(ScaleObject{id:Text::default(),new_scale:r.scale.clone()}));
leaf!(change_object_anchor,objects,objects,Puzzle3dObject,Puzzle3dObjectPatch,ChangeObjectAnchor,4,same:|m,r|{let M::ChangeObjectAnchor(p)=m else{unreachable!("admitted leaf")};p.new_anchor==r.anchor},patch:|m,r|{let M::ChangeObjectAnchor(p)=m else{unreachable!("admitted leaf")};Puzzle3dObjectPatch{anchor:(p.new_anchor!=r.anchor).then_some(p.new_anchor),..Default::default()}},inverse:|r|M::ChangeObjectAnchor(ChangeObjectAnchor{id:Text::default(),new_anchor:r.anchor.clone()}));
leaf!(change_object_hidden,objects,objects,Puzzle3dObject,Puzzle3dObjectPatch,ChangeObjectHidden,5,same:|m,r|{let M::ChangeObjectHidden(p)=m else{unreachable!("admitted leaf")};p.new_hidden==r.hidden},patch:|m,r|{let M::ChangeObjectHidden(p)=m else{unreachable!("admitted leaf")};Puzzle3dObjectPatch{hidden:(p.new_hidden!=r.hidden).then_some(p.new_hidden),..Default::default()}},inverse:|r|M::ChangeObjectHidden(ChangeObjectHidden{id:Text::default(),new_hidden:r.hidden.clone()}));
leaf!(change_object_locked,objects,objects,Puzzle3dObject,Puzzle3dObjectPatch,ChangeObjectLocked,6,same:|m,r|{let M::ChangeObjectLocked(p)=m else{unreachable!("admitted leaf")};p.new_locked==r.locked},patch:|m,r|{let M::ChangeObjectLocked(p)=m else{unreachable!("admitted leaf")};Puzzle3dObjectPatch{locked:(p.new_locked!=r.locked).then_some(p.new_locked),..Default::default()}},inverse:|r|M::ChangeObjectLocked(ChangeObjectLocked{id:Text::default(),new_locked:r.locked.clone()}));
leaf!(change_object_kind,objects,objects,Puzzle3dObject,Puzzle3dObjectPatch,ChangeObjectKind,7,same:|m,r|{let M::ChangeObjectKind(p)=m else{unreachable!("admitted leaf")};p.new_object_kind==r.object_kind},patch:|m,r|{let _=(m,r);Puzzle3dObjectPatch::default()},inverse:|r|{let _=r;M::ChangeObjectKind(ChangeObjectKind{id:Text::default(),new_object_kind:None})},text:(new_object_kind,object_kind));
leaf!(edit_object_label,objects,objects,Puzzle3dObject,Puzzle3dObjectPatch,EditObjectLabel,8,same:|m,r|{let M::EditObjectLabel(p)=m else{unreachable!("admitted leaf")};p.new_label==r.label},patch:|m,r|{let _=(m,r);Puzzle3dObjectPatch::default()},inverse:|r|{let _=r;M::EditObjectLabel(EditObjectLabel{id:Text::default(),new_label:None})},text:(new_label,label));
leaf!(change_object_mesh,objects,objects,Puzzle3dObject,Puzzle3dObjectPatch,ChangeObjectMesh,9,same:|m,r|{let M::ChangeObjectMesh(p)=m else{unreachable!("admitted leaf")};p.new_mesh_url==r.mesh_url},patch:|m,r|{let _=(m,r);Puzzle3dObjectPatch::default()},inverse:|r|{let _=r;M::ChangeObjectMesh(ChangeObjectMesh{id:Text::default(),new_mesh_url:None})},text:(new_mesh_url,mesh_url));
leaf!(move_target_volume,volumes,target_volumes,Puzzle3dTargetVolume,Puzzle3dTargetVolumePatch,MoveTargetVolume,10,same:|m,r|{let M::MoveTargetVolume(p)=m else{unreachable!("admitted leaf")};p.new_origin==r.origin},patch:|m,r|{let M::MoveTargetVolume(p)=m else{unreachable!("admitted leaf")};Puzzle3dTargetVolumePatch{origin:(p.new_origin!=r.origin).then_some(p.new_origin),..Default::default()}},inverse:|r|M::MoveTargetVolume(MoveTargetVolume{id:Text::default(),new_origin:r.origin.clone()}));
leaf!(rotate_target_volume,volumes,target_volumes,Puzzle3dTargetVolume,Puzzle3dTargetVolumePatch,RotateTargetVolume,11,same:|m,r|{let M::RotateTargetVolume(p)=m else{unreachable!("admitted leaf")};p.new_orientation==r.orientation},patch:|m,r|{let M::RotateTargetVolume(p)=m else{unreachable!("admitted leaf")};Puzzle3dTargetVolumePatch{orientation:(p.new_orientation!=r.orientation).then_some(p.new_orientation),..Default::default()}},inverse:|r|M::RotateTargetVolume(RotateTargetVolume{id:Text::default(),new_orientation:r.orientation.clone()}));
leaf!(scale_target_volume,volumes,target_volumes,Puzzle3dTargetVolume,Puzzle3dTargetVolumePatch,ScaleTargetVolume,12,same:|m,r|{let M::ScaleTargetVolume(p)=m else{unreachable!("admitted leaf")};p.new_scale==r.scale},patch:|m,r|{let M::ScaleTargetVolume(p)=m else{unreachable!("admitted leaf")};Puzzle3dTargetVolumePatch{scale:(p.new_scale!=r.scale).then_some(p.new_scale),..Default::default()}},inverse:|r|M::ScaleTargetVolume(ScaleTargetVolume{id:Text::default(),new_scale:r.scale.clone()}));
leaf!(change_target_volume_hidden,volumes,target_volumes,Puzzle3dTargetVolume,Puzzle3dTargetVolumePatch,ChangeTargetVolumeHidden,13,same:|m,r|{let M::ChangeTargetVolumeHidden(p)=m else{unreachable!("admitted leaf")};p.new_hidden==r.hidden},patch:|m,r|{let M::ChangeTargetVolumeHidden(p)=m else{unreachable!("admitted leaf")};Puzzle3dTargetVolumePatch{hidden:(p.new_hidden!=r.hidden).then_some(p.new_hidden),..Default::default()}},inverse:|r|M::ChangeTargetVolumeHidden(ChangeTargetVolumeHidden{id:Text::default(),new_hidden:r.hidden.clone()}));
leaf!(change_target_volume_locked,volumes,target_volumes,Puzzle3dTargetVolume,Puzzle3dTargetVolumePatch,ChangeTargetVolumeLocked,14,same:|m,r|{let M::ChangeTargetVolumeLocked(p)=m else{unreachable!("admitted leaf")};p.new_locked==r.locked},patch:|m,r|{let M::ChangeTargetVolumeLocked(p)=m else{unreachable!("admitted leaf")};Puzzle3dTargetVolumePatch{locked:(p.new_locked!=r.locked).then_some(p.new_locked),..Default::default()}},inverse:|r|M::ChangeTargetVolumeLocked(ChangeTargetVolumeLocked{id:Text::default(),new_locked:r.locked.clone()}));
leaf!(move_reference,references,references,Puzzle3dReference,Puzzle3dReferencePatch,MoveReference,15,same:|m,r|{let M::MoveReference(p)=m else{unreachable!("admitted leaf")};p.new_origin==r.origin},patch:|m,r|{let M::MoveReference(p)=m else{unreachable!("admitted leaf")};Puzzle3dReferencePatch{origin:(p.new_origin!=r.origin).then_some(p.new_origin),..Default::default()}},inverse:|r|M::MoveReference(MoveReference{id:Text::default(),new_origin:r.origin.clone()}));
leaf!(resize_reference,references,references,Puzzle3dReference,Puzzle3dReferencePatch,ResizeReference,16,same:|m,r|{let M::ResizeReference(p)=m else{unreachable!("admitted leaf")};p.new_width_world==r.width_world},patch:|m,r|{let M::ResizeReference(p)=m else{unreachable!("admitted leaf")};Puzzle3dReferencePatch{width_world:(p.new_width_world!=r.width_world).then_some(p.new_width_world),..Default::default()}},inverse:|r|M::ResizeReference(ResizeReference{id:Text::default(),new_width_world:r.width_world.clone()}));
leaf!(change_reference_hidden,references,references,Puzzle3dReference,Puzzle3dReferencePatch,ChangeReferenceHidden,17,same:|m,r|{let M::ChangeReferenceHidden(p)=m else{unreachable!("admitted leaf")};p.new_hidden==r.hidden},patch:|m,r|{let M::ChangeReferenceHidden(p)=m else{unreachable!("admitted leaf")};Puzzle3dReferencePatch{hidden:(p.new_hidden!=r.hidden).then_some(p.new_hidden),..Default::default()}},inverse:|r|M::ChangeReferenceHidden(ChangeReferenceHidden{id:Text::default(),new_hidden:r.hidden.clone()}));
leaf!(change_reference_locked,references,references,Puzzle3dReference,Puzzle3dReferencePatch,ChangeReferenceLocked,18,same:|m,r|{let M::ChangeReferenceLocked(p)=m else{unreachable!("admitted leaf")};p.new_locked==r.locked},patch:|m,r|{let M::ChangeReferenceLocked(p)=m else{unreachable!("admitted leaf")};Puzzle3dReferencePatch{locked:(p.new_locked!=r.locked).then_some(p.new_locked),..Default::default()}},inverse:|r|M::ChangeReferenceLocked(ChangeReferenceLocked{id:Text::default(),new_locked:r.locked.clone()}));

leaf!(replace_attraction_geometry,attractions,attractions,Puzzle3dAttraction,Puzzle3dAttractionPatch,ReplaceAttractionGeometry,19,
    same:|m,r|{let M::ReplaceAttractionGeometry(p)=m else{unreachable!("admitted leaf")};p.new_gap==r.gap&&p.new_shift==r.shift&&p.new_rise==r.rise&&p.new_rotation==r.rotation&&p.new_turn==r.turn&&p.new_tilt==r.tilt&&p.new_x==r.x&&p.new_y==r.y},
    patch:|m,r|{let M::ReplaceAttractionGeometry(p)=m else{unreachable!("admitted leaf")};Puzzle3dAttractionPatch{gap:(p.new_gap!=r.gap).then_some(p.new_gap),shift:(p.new_shift!=r.shift).then_some(p.new_shift),rise:(p.new_rise!=r.rise).then_some(p.new_rise),rotation:(p.new_rotation!=r.rotation).then_some(p.new_rotation),turn:(p.new_turn!=r.turn).then_some(p.new_turn),tilt:(p.new_tilt!=r.tilt).then_some(p.new_tilt),x:(p.new_x!=r.x).then_some(p.new_x),y:(p.new_y!=r.y).then_some(p.new_y),..Default::default()}},
    inverse:|r|M::ReplaceAttractionGeometry(ReplaceAttractionGeometry{id:Text::default(),new_gap:r.gap,new_shift:r.shift,new_rise:r.rise,new_rotation:r.rotation,new_turn:r.turn,new_tilt:r.tilt,new_x:r.x,new_y:r.y}));

/// 🖇️ Replaces the source of one reference: the command source and the base source are cloned stepwise into the diff patch and the inverse.
pub mod replace_reference_source{
    use super::*;
    fn id<'a>(m:Ref<'a,M>,_:Ref<'a,Puzzle3dSnapshot>,_:usize)->Ref<'a,Text>{m.project(20,|m|match m{M::ReplaceReferenceSource(p)=>&p.id,_=>unreachable!("admitted leaf")})}
    fn put_inverse_id(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(M::ReplaceReferenceSource(p))=rows.first_mut(){p.id=v}}
    fn is_at(s:&Puzzle3dSnapshot,at:usize,m:&M)->bool{match m{M::ReplaceReferenceSource(p)=>references::is_at(s,at,&p.id),_=>unreachable!("admitted leaf")}}
    fn check(m:&M,s:&Puzzle3dSnapshot,at:usize)->Verdict{let M::ReplaceReferenceSource(p)=m else{unreachable!("admitted leaf")};if p.new_source==references::row(s,at).source{Verdict::Same}else{Verdict::Go}}
    fn open(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize)->Result<usize,TryReserveError>{references::open_mod(d,Puzzle3dReferencePatch::default())}
    fn skeleton(_:&M,_:&Puzzle3dSnapshot,_:usize,rows:&mut Inverse){rows.push(M::ReplaceReferenceSource(ReplaceReferenceSource{id:Text::default(),new_source:Puzzle3dReferenceSource{url:Text::default(),media_kind:None}}))}
    fn source<'a>(m:Ref<'a,M>,_:Ref<'a,Puzzle3dSnapshot>,_:usize)->Ref<'a,Puzzle3dReferenceSource>{m.project(120,|m|match m{M::ReplaceReferenceSource(p)=>&p.new_source,_=>unreachable!("admitted leaf")})}
    fn base<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle3dSnapshot>,at:usize)->Ref<'a,Puzzle3dReferenceSource>{references::base_row(s,at,1).project(220,|r|&r.source)}
    fn put_diff(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Puzzle3dReferenceSource){if let Some(p)=references::patch_mut(d){p.source=Some(v)}}
    fn put_inverse(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Puzzle3dReferenceSource){if let Some(M::ReplaceReferenceSource(p))=rows.first_mut(){p.new_source=v}}
    pid!(pid,ReplaceReferenceSource,|p|&p.id);
    pub static SPEC:Spec=Spec{
        mode:Mode::Target,count:references::count,is_at,place:zero,invalid:never,check,open,open_bytes:references::mod_bytes(),row_bytes:references::mod_bytes(),skeleton,ireserve:1,cascade:None,
        msgs:Msgs{missing:Some(Msg::missing(references::NOUN,&[pid])),same:Some(Msg::same(&[pid])),..Msgs::none()},
        dfills:&[Fill::T(Step{n:0,source:id,put:references::put_mod_id,when:always}),Fill::S(Step{n:0,source,put:put_diff,when:always})],
        ifills:&[Fill::T(Step{n:1,source:id,put:put_inverse_id,when:always}),Fill::S(Step{n:1,source:base,put:put_inverse,when:always})],
    };
}

/// 🌐 Changes the document domain: the command domain and the base domain are cloned stepwise.
pub mod change_domain{
    use super::*;
    fn new_domain<'a>(m:Ref<'a,M>,_:Ref<'a,Puzzle3dSnapshot>,_:usize)->Ref<'a,Text>{m.project(21,|m|match m{M::ChangeDomain(p)=>&p.new_domain,_=>unreachable!("admitted leaf")})}
    fn base_domain<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle3dSnapshot>,_:usize)->Ref<'a,Text>{s.project(2,|s|&s.domain)}
    fn put_diff(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){d.domain=Some(v)}
    fn put_inverse(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:Text){if let Some(M::ChangeDomain(p))=rows.first_mut(){p.new_domain=v}}
    fn count(_:&Puzzle3dSnapshot)->usize{1}
    fn is_at(_:&Puzzle3dSnapshot,_:usize,_:&M)->bool{true}
    fn check(m:&M,s:&Puzzle3dSnapshot,_:usize)->Verdict{let M::ChangeDomain(p)=m else{unreachable!("admitted leaf")};if p.new_domain==s.domain{Verdict::Same}else{Verdict::Go}}
    fn open(_:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize)->Result<usize,TryReserveError>{Ok(0)}
    fn skeleton(_:&M,_:&Puzzle3dSnapshot,_:usize,rows:&mut Inverse){rows.push(M::ChangeDomain(ChangeDomain{new_domain:Text::default()}))}
    pid!(new_domain_text,ChangeDomain,|p|&p.new_domain);
    pub static SPEC:Spec=Spec{
        mode:Mode::Single,count,is_at,place:zero,invalid:never,check,open,open_bytes:0,row_bytes:size_of::<Text>(),skeleton,ireserve:1,cascade:None,
        msgs:Msgs{same:Some(Msg::parts(Severity::Warning,"mutation.no-op",&[P::Text("Domain is already \""),P::Detail(0),P::Text("\".")],&[new_domain_text])),..Msgs::none()},
        dfills:&[Fill::T(Step{n:0,source:new_domain,put:put_diff,when:always})],
        ifills:&[Fill::T(Step{n:1,source:base_domain,put:put_inverse,when:always})],
    };
}

/// 📚 Replaces the kind catalogs: the command catalogs and the base catalogs are cloned stepwise.
pub mod replace_kind_catalogs{
    use super::*;
    fn count(_:&Puzzle3dSnapshot)->usize{1}
    fn is_at(_:&Puzzle3dSnapshot,_:usize,_:&M)->bool{true}
    fn check(m:&M,s:&Puzzle3dSnapshot,_:usize)->Verdict{let M::ReplaceKindCatalogs(p)=m else{unreachable!("admitted leaf")};if p.new_catalogs==s.meta.kind_catalogs{Verdict::Same}else{Verdict::Go}}
    fn open(_:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize)->Result<usize,TryReserveError>{Ok(0)}
    fn skeleton(_:&M,_:&Puzzle3dSnapshot,_:usize,rows:&mut Inverse){rows.push(M::ReplaceKindCatalogs(ReplaceKindCatalogs{new_catalogs:None}))}
    fn source<'a>(m:Ref<'a,M>,_:Ref<'a,Puzzle3dSnapshot>,_:usize)->Ref<'a,OptCat>{m.project(122,|m|match m{M::ReplaceKindCatalogs(p)=>&p.new_catalogs,_=>unreachable!("admitted leaf")})}
    fn base<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle3dSnapshot>,_:usize)->Ref<'a,OptCat>{s.project(3,|s|&s.meta).project(222,|m|&m.kind_catalogs)}
    fn put_diff(d:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize,v:OptCat){d.meta=Some(Puzzle3dMetaPatch{kind_catalogs:Some(v),..Default::default()})}
    fn put_inverse(rows:&mut Inverse,_:&M,_:&Puzzle3dSnapshot,_:usize,v:OptCat){if let Some(M::ReplaceKindCatalogs(p))=rows.first_mut(){p.new_catalogs=v}}
    pub static SPEC:Spec=Spec{
        mode:Mode::Single,count,is_at,place:zero,invalid:never,check,open,open_bytes:0,row_bytes:size_of::<OptCat>(),skeleton,ireserve:1,cascade:None,
        msgs:Msgs{same:Some(Msg::fixed(Severity::Warning,"mutation.no-op","Kind catalogs are unchanged.",&[])),..Msgs::none()},
        dfills:&[Fill::C(Step{n:0,source,put:put_diff,when:always})],
        ifills:&[Fill::C(Step{n:1,source:base,put:put_inverse,when:always})],
    };
}

/// 🧭️ The funded leaf of a mutation, absent for the leaves another shape module funds or the engine does not fund yet.
pub fn spec(m:&M)->Option<&'static Spec>{
    Some(match m{
        M::MoveObject(_)=>&move_object::SPEC,
        M::RotateObject(_)=>&rotate_object::SPEC,
        M::ScaleObject(_)=>&scale_object::SPEC,
        M::ChangeObjectAnchor(_)=>&change_object_anchor::SPEC,
        M::ChangeObjectHidden(_)=>&change_object_hidden::SPEC,
        M::ChangeObjectLocked(_)=>&change_object_locked::SPEC,
        M::ChangeObjectKind(_)=>&change_object_kind::SPEC,
        M::EditObjectLabel(_)=>&edit_object_label::SPEC,
        M::ChangeObjectMesh(_)=>&change_object_mesh::SPEC,
        M::MoveTargetVolume(_)=>&move_target_volume::SPEC,
        M::RotateTargetVolume(_)=>&rotate_target_volume::SPEC,
        M::ScaleTargetVolume(_)=>&scale_target_volume::SPEC,
        M::ChangeTargetVolumeHidden(_)=>&change_target_volume_hidden::SPEC,
        M::ChangeTargetVolumeLocked(_)=>&change_target_volume_locked::SPEC,
        M::MoveReference(_)=>&move_reference::SPEC,
        M::ResizeReference(_)=>&resize_reference::SPEC,
        M::ChangeReferenceHidden(_)=>&change_reference_hidden::SPEC,
        M::ChangeReferenceLocked(_)=>&change_reference_locked::SPEC,
        M::ReplaceAttractionGeometry(_)=>&replace_attraction_geometry::SPEC,
        M::ReplaceReferenceSource(_)=>&replace_reference_source::SPEC,
        M::ChangeDomain(_)=>&change_domain::SPEC,
        M::ReplaceKindCatalogs(_)=>&replace_kind_catalogs::SPEC,
        _=>return None,
    })
}
