//! 📐️ Funded 2D single-row leaves: node, edge and target-region edits that patch one addressed row, plus the document-wide manifest and catalog edits, each lending its field access to the shared retained engine.
use super::{Msg,Tg,Sel,TG_A,TG_NONE,A,B,NONE,Spec,Step,Fill,Mode,Verdict,Inverse,Text,OptText,OptCat,Ref,always};
use crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation as M;
use crate::standards::v1::subsets::any::schema::mutations::{MoveNode,ScaleNode,ChangeNodeVisible,ChangeNodeLocked,ChangeNodeRoot,ChangeNodeAnchor,ChangeNodeKind,ChangeNodeIcon,EditNodeText,ReplaceNodeGeometry,ChangeEdgeKind,ChangeEdgeTips,ChangeEdgeVisible,ChangeEdgeLocked,ReplaceEdgeGeometry,MoveTargetRegion,ResizeTargetRegion,EditTargetRegionLabel,ChangeTargetRegionHidden,ChangeTargetRegionLocked,ChangeManifestId,ReplaceKindCatalogs};
use crate::standards::v1::subsets::any::schema::diff::{Puzzle2dDiff,Puzzle2dNodesDelta,Puzzle2dNodeModification,Puzzle2dNodePatch,Puzzle2dNodeInsertion,Puzzle2dNodeRemoval,Puzzle2dEdgesDelta,Puzzle2dEdgeModification,Puzzle2dEdgePatch,Puzzle2dEdgeInsertion,Puzzle2dEdgeRemoval,Puzzle2dTargetRegionsDelta,Puzzle2dTargetRegionModification,Puzzle2dTargetRegionPatch,Puzzle2dTargetRegionInsertion,Puzzle2dTargetRegionRemoval,Puzzle2dMetaPatch};
use crate::standards::v1::subsets::any::schema::records::{Puzzle2dNode,Puzzle2dEdge,Puzzle2dTargetRegion,Puzzle2dHandle,puzzle2d_catalogs_invariant};
use crate::Puzzle2dSnapshot;
use std::mem::size_of;
use std::collections::TryReserveError;

macro_rules! src{($name:ident,$T:ty,$d:expr,$Var:ident,|$p:ident|$e:expr)=>{fn $name<'a>(m:Ref<'a,M>,_:Ref<'a,Puzzle2dSnapshot>,_:usize)->Ref<'a,$T>{m.project($d,|m|match m{M::$Var($p)=>$e,_=>unreachable!("admitted leaf")})}}}
macro_rules! finite{($($name:literal=>$v:expr),+ $(,)?)=>{$(if !$v.is_finite(){return Some(concat!($name," must be a finite number"))})+}}
macro_rules! positive{($($name:literal=>$v:expr),+ $(,)?)=>{$(if $v.is_some_and(|v|!(v.is_finite()&&v>0.0)){return Some(concat!($name," must be a finite number greater than 0"))})+}}

pub(crate) fn never(_:&M)->Option<&'static str>{None}
fn bad(v:f64)->bool{!(v.is_finite()&&v>0.0)}

/// 🔘️ The static text of the first violated handle bound, in the order of the cold check.
pub(crate) fn handle_invariant(h:&Puzzle2dHandle)->Option<&'static str>{
    if !h.angle.is_finite(){return Some("handle angle must be a finite number")}
    if h.radius.is_some_and(bad){return Some("handle radius must be a finite number greater than 0")}
    if h.scale.is_some_and(bad){return Some("handle scale must be a finite number greater than 0")}
    None
}

/// 🔵️ The static text of the first violated node bound, in the order of the cold check.
pub(crate) fn node_invariant(n:&Puzzle2dNode)->Option<&'static str>{
    if !n.x.is_finite(){return Some("node x must be a finite number")}
    if !n.y.is_finite(){return Some("node y must be a finite number")}
    if n.shape.as_ref().is_some_and(|s|!(s.eq_str("circle")||s.eq_str("rectangle"))){return Some("node shape must be circle or rectangle, not \"")}
    if n.radius.is_some_and(bad){return Some("node radius must be a finite number greater than 0")}
    if n.width.is_some_and(bad){return Some("node width must be a finite number greater than 0")}
    if n.height.is_some_and(bad){return Some("node height must be a finite number greater than 0")}
    if n.scale.is_some_and(bad){return Some("node scale must be a finite number greater than 0")}
    n.handles.iter().find_map(handle_invariant)
}

/// 📐️ The static text of the first violated region bound, in the order of the cold check.
pub(crate) fn region_invariant(r:&Puzzle2dTargetRegion)->Option<&'static str>{
    finite!("region x"=>r.x,"region y"=>r.y,"region width"=>r.width,"region height"=>r.height);
    None
}

pub(crate) fn zero(_:&M,_:&Puzzle2dSnapshot)->usize{0}


macro_rules! collection{
    ($coll:ident,$rows:ident,$disc:literal,$Delta:ident,$Mod:ident,$Patch:ident,$Ins:ident,$Rem:ident,$Row:ident)=>{
        pub mod $coll{
            use super::*;
            pub const DISC:usize=$disc;
            pub fn count(s:&Puzzle2dSnapshot)->usize{s.$rows.len()}
            pub fn is_at(s:&Puzzle2dSnapshot,at:usize,id:&Text)->bool{s.$rows.get(at).is_some_and(|row|row.id==*id)}
            pub const fn mod_bytes()->usize{size_of::<$Mod>()}
            pub const fn ins_bytes()->usize{size_of::<$Ins>()}
            pub const fn rem_bytes()->usize{size_of::<$Rem>()}
            pub fn open_mod(d:&mut Puzzle2dDiff,patch:$Patch)->Result<usize,TryReserveError>{
                let mut delta=$Delta::default();
                delta.modified.try_reserve_exact(1)?;
                delta.modified.push($Mod{id:Text::default(),patch});
                let capacity=delta.modified.capacity()*size_of::<$Mod>();
                d.$rows=Some(delta);
                Ok(capacity)
            }
            pub fn put_mod_id(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(row)=d.$rows.as_mut().and_then(|d|d.modified.first_mut()){row.id=v}}
            pub fn patch_mut(d:&mut Puzzle2dDiff)->Option<&mut $Patch>{d.$rows.as_mut().and_then(|d|d.modified.first_mut()).map(|row|&mut row.patch)}
            pub fn open_ins(d:&mut Puzzle2dDiff)->Result<usize,TryReserveError>{
                let mut delta=$Delta::default();
                delta.inserted.try_reserve_exact(1)?;
                let capacity=delta.inserted.capacity()*size_of::<$Ins>();
                d.$rows=Some(delta);
                Ok(capacity)
            }
            pub fn put_ins(d:&mut Puzzle2dDiff,at:usize,row:$Row){if let Some(delta)=d.$rows.as_mut(){delta.inserted.push($Ins{index:at,row})}}
            pub fn open_rem(d:&mut Puzzle2dDiff)->Result<usize,TryReserveError>{
                let mut delta=$Delta::default();
                delta.removed.try_reserve_exact(1)?;
                let capacity=delta.removed.capacity()*size_of::<$Rem>();
                d.$rows=Some(delta);
                Ok(capacity)
            }
            pub fn open_rem_n(d:&mut Puzzle2dDiff,n:usize)->Result<usize,TryReserveError>{
                let delta=d.$rows.get_or_insert_with(Default::default);
                delta.removed.try_reserve_exact(n)?;
                Ok(delta.removed.capacity()*size_of::<$Rem>())
            }
            pub fn put_rem(d:&mut Puzzle2dDiff,at:usize,id:Text){if let Some(delta)=d.$rows.as_mut(){delta.removed.push($Rem{id,index:at})}}
            pub fn row<'a>(s:&'a Puzzle2dSnapshot,at:usize)->&'a $Row{s.$rows.get(at).expect("admitted original row")}
            pub fn base_row<'a>(s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,$Row>{s.project($disc,|s|&s.$rows).project(at,move|v|v.get(at).expect("admitted original row"))}
        }
    };
}
collection!(nodes,nodes,1,Puzzle2dNodesDelta,Puzzle2dNodeModification,Puzzle2dNodePatch,Puzzle2dNodeInsertion,Puzzle2dNodeRemoval,Puzzle2dNode);
collection!(edges,edges,2,Puzzle2dEdgesDelta,Puzzle2dEdgeModification,Puzzle2dEdgePatch,Puzzle2dEdgeInsertion,Puzzle2dEdgeRemoval,Puzzle2dEdge);
collection!(regions,target_regions,3,Puzzle2dTargetRegionsDelta,Puzzle2dTargetRegionModification,Puzzle2dTargetRegionPatch,Puzzle2dTargetRegionInsertion,Puzzle2dTargetRegionRemoval,Puzzle2dTargetRegion);

macro_rules! leaf_shape{()=>{None};($x:ident)=>{Some(shape_sel as Sel)}}

macro_rules! leaf{
    ($name:ident,$coll:ident,$Row:ident,$Patch:ident,$Var:ident,$disc:literal,
     msg:($missing:expr,$noop:expr),
     invalid:|$ip:ident|$invalid:block,
     $(shape:|$sp:ident|$shape:expr,)?
     patch:|$pp:ident,$pr:ident|$patch:expr,
     texts:[$(($tm:ident,$k:literal,$mf:ident,$rf:ident)),*],
     inverse:|$ir:ident|$make:expr)=>{
        pub mod $name{
            use super::*;
            fn id_sel(m:&M)->&Text{match m{M::$Var(p)=>&p.id,_=>unreachable!("admitted leaf")}}
            fn id<'a>(m:Ref<'a,M>,_:Ref<'a,Puzzle2dSnapshot>,_:usize)->Ref<'a,Text>{m.project($disc*10,|m|match m{M::$Var(p)=>&p.id,_=>unreachable!("admitted leaf")})}
            fn is_at(s:&Puzzle2dSnapshot,at:usize,m:&M)->bool{match m{M::$Var(p)=>$coll::is_at(s,at,&p.id),_=>unreachable!("admitted leaf")}}
            fn put_inverse_id(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:Text){if let Some(M::$Var(p))=rows.first_mut(){p.id=v}}
            fn invalid(m:&M)->Option<&'static str>{let $ip=match m{M::$Var(p)=>p,_=>unreachable!("admitted leaf")};let _=&$ip;$invalid}
            $(fn shape_sel(m:&M)->&Text{let $sp=match m{M::$Var(p)=>p,_=>unreachable!("admitted leaf")};$shape})?
            fn patch(m:&M,r:&$Row)->$Patch{let $pp=match m{M::$Var(p)=>p,_=>unreachable!("admitted leaf")};let $pr=r;let _=(&$pp,&$pr);$patch}
            fn check(m:&M,s:&Puzzle2dSnapshot,at:usize)->Verdict{
                let r=$coll::row(s,at);
                let M::$Var(p)=m else{unreachable!("admitted leaf")};
                let _=p;
                if patch(m,r)==$Patch::default()$(&&p.$mf==r.$rf)*{Verdict::Same}else{Verdict::Go}
            }
            fn open(d:&mut Puzzle2dDiff,m:&M,s:&Puzzle2dSnapshot,at:usize)->Result<usize,TryReserveError>{$coll::open_mod(d,patch(m,$coll::row(s,at)))}
            fn skeleton(_:&M,s:&Puzzle2dSnapshot,at:usize,rows:&mut Inverse){let $ir=$coll::row(s,at);let _=&$ir;rows.push($make)}
            $(
                pub mod $tm{
                    use super::*;
                    pub fn source<'a>(m:Ref<'a,M>,_:Ref<'a,Puzzle2dSnapshot>,_:usize)->Ref<'a,OptText>{m.project($disc*10+1+$k,|m|match m{M::$Var(p)=>&p.$mf,_=>unreachable!("admitted leaf")})}
                    pub fn base<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle2dSnapshot>,at:usize)->Ref<'a,OptText>{$coll::base_row(s,at).project($disc*10+5+$k,|r|&r.$rf)}
                    pub fn to_diff(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(p)=$coll::patch_mut(d){p.$rf=Some(v)}}
                    pub fn to_inverse(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(M::$Var(p))=rows.first_mut(){p.$mf=v}}
                    pub fn differs(m:&M,s:&Puzzle2dSnapshot,at:usize)->bool{match m{M::$Var(p)=>p.$mf!=$coll::row(s,at).$rf,_=>unreachable!("admitted leaf")}}
                }
            )*
            pub static SPEC:Spec=Spec{
                mode:Mode::Target,count:$coll::count,is_at,place:zero,invalid,missing:$missing,nested_missing:$missing,duplicate:Msg::Fixed(""),noop:$noop,tg:TG_A,ta:Some(id_sel),tb:None,shape:leaf_shape!($($sp)?),check,open,open_bytes:$coll::mod_bytes(),row_bytes:$coll::mod_bytes(),skeleton,ireserve:1,cascade:None,
                dfills:&[Fill::T(Step{n:0,source:id,put:$coll::put_mod_id,when:always})$(,Fill::O(Step{n:$k,source:$tm::source,put:$tm::to_diff,when:$tm::differs}))*],
                ifills:&[Fill::T(Step{n:1,source:id,put:put_inverse_id,when:always})$(,Fill::O(Step{n:2+$k,source:$tm::base,put:$tm::to_inverse,when:always}))*],
            };
        }
    };
}

const NODE_MISSING:Msg=Msg::Quoted("node \"","\" not found");
const EDGE_MISSING:Msg=Msg::Quoted("edge \"","\" not found");
const REGION_MISSING:Msg=Msg::Quoted("target region \"","\" not found");
const NOOP:Msg=Msg::Fixed("no changes to apply");

leaf!(move_node,nodes,Puzzle2dNode,Puzzle2dNodePatch,MoveNode,1,msg:(NODE_MISSING,NOOP),
    invalid:|p|{finite!("newX"=>p.new_x,"newY"=>p.new_y);None},
    patch:|p,r|Puzzle2dNodePatch{x:(p.new_x!=r.x).then_some(p.new_x),y:(p.new_y!=r.y).then_some(p.new_y),..Default::default()},
    texts:[],
    inverse:|r|M::MoveNode(MoveNode{id:Text::default(),new_x:r.x,new_y:r.y}));
leaf!(scale_node,nodes,Puzzle2dNode,Puzzle2dNodePatch,ScaleNode,2,msg:(NODE_MISSING,NOOP),
    invalid:|p|{positive!("newScale"=>p.new_scale);None},
    patch:|p,r|Puzzle2dNodePatch{scale:(p.new_scale!=r.scale).then_some(p.new_scale),..Default::default()},
    texts:[],
    inverse:|r|M::ScaleNode(ScaleNode{id:Text::default(),new_scale:r.scale}));
leaf!(change_node_visible,nodes,Puzzle2dNode,Puzzle2dNodePatch,ChangeNodeVisible,3,msg:(NODE_MISSING,NOOP),
    invalid:|p|{None},
    patch:|p,r|Puzzle2dNodePatch{visible:(p.new_visible!=r.visible).then_some(p.new_visible),..Default::default()},
    texts:[],
    inverse:|r|M::ChangeNodeVisible(ChangeNodeVisible{id:Text::default(),new_visible:r.visible}));
leaf!(change_node_locked,nodes,Puzzle2dNode,Puzzle2dNodePatch,ChangeNodeLocked,4,msg:(NODE_MISSING,NOOP),
    invalid:|p|{None},
    patch:|p,r|Puzzle2dNodePatch{locked:(p.new_locked!=r.locked).then_some(p.new_locked),..Default::default()},
    texts:[],
    inverse:|r|M::ChangeNodeLocked(ChangeNodeLocked{id:Text::default(),new_locked:r.locked}));
leaf!(change_node_root,nodes,Puzzle2dNode,Puzzle2dNodePatch,ChangeNodeRoot,5,msg:(NODE_MISSING,NOOP),
    invalid:|p|{None},
    patch:|p,r|Puzzle2dNodePatch{root:(p.new_root!=r.root).then_some(p.new_root),..Default::default()},
    texts:[],
    inverse:|r|M::ChangeNodeRoot(ChangeNodeRoot{id:Text::default(),new_root:r.root}));
leaf!(change_node_anchor,nodes,Puzzle2dNode,Puzzle2dNodePatch,ChangeNodeAnchor,6,msg:(NODE_MISSING,NOOP),
    invalid:|p|{None},
    patch:|p,r|Puzzle2dNodePatch{anchor:(p.new_anchor!=r.anchor).then_some(p.new_anchor),..Default::default()},
    texts:[],
    inverse:|r|M::ChangeNodeAnchor(ChangeNodeAnchor{id:Text::default(),new_anchor:r.anchor}));
leaf!(change_node_kind,nodes,Puzzle2dNode,Puzzle2dNodePatch,ChangeNodeKind,7,msg:(NODE_MISSING,NOOP),
    invalid:|p|{None},
    patch:|p,r|Puzzle2dNodePatch::default(),
    texts:[(kind,0,new_node_kind,node_kind)],
    inverse:|r|M::ChangeNodeKind(ChangeNodeKind{id:Text::default(),new_node_kind:None}));
leaf!(change_node_icon,nodes,Puzzle2dNode,Puzzle2dNodePatch,ChangeNodeIcon,8,msg:(NODE_MISSING,NOOP),
    invalid:|p|{None},
    patch:|p,r|Puzzle2dNodePatch::default(),
    texts:[(icon,0,new_icon_kind,icon_kind)],
    inverse:|r|M::ChangeNodeIcon(ChangeNodeIcon{id:Text::default(),new_icon_kind:None}));
leaf!(edit_node_text,nodes,Puzzle2dNode,Puzzle2dNodePatch,EditNodeText,9,msg:(NODE_MISSING,NOOP),
    invalid:|p|{None},
    patch:|p,r|Puzzle2dNodePatch::default(),
    texts:[(text,0,new_text,text)],
    inverse:|r|M::EditNodeText(EditNodeText{id:Text::default(),new_text:None}));
leaf!(replace_node_geometry,nodes,Puzzle2dNode,Puzzle2dNodePatch,ReplaceNodeGeometry,10,msg:(NODE_MISSING,NOOP),
    invalid:|p|{if p.new_shape.as_ref().is_some_and(|s|!(s.eq_str("circle")||s.eq_str("rectangle"))){return Some("newShape must be circle or rectangle, not \"")}positive!("newRadius"=>p.new_radius,"newWidth"=>p.new_width,"newHeight"=>p.new_height);None},
    shape:|p|p.new_shape.as_ref().expect("invalid shape is present"),
    patch:|p,r|Puzzle2dNodePatch{radius:(p.new_radius!=r.radius).then_some(p.new_radius),width:(p.new_width!=r.width).then_some(p.new_width),height:(p.new_height!=r.height).then_some(p.new_height),..Default::default()},
    texts:[(shape,0,new_shape,shape)],
    inverse:|r|M::ReplaceNodeGeometry(ReplaceNodeGeometry{id:Text::default(),new_shape:None,new_radius:r.radius,new_width:r.width,new_height:r.height}));
leaf!(change_edge_kind,edges,Puzzle2dEdge,Puzzle2dEdgePatch,ChangeEdgeKind,11,msg:(EDGE_MISSING,NOOP),
    invalid:|p|{None},
    patch:|p,r|Puzzle2dEdgePatch::default(),
    texts:[(kind,0,new_edge_kind,edge_kind)],
    inverse:|r|M::ChangeEdgeKind(ChangeEdgeKind{id:Text::default(),new_edge_kind:None}));
leaf!(change_edge_tips,edges,Puzzle2dEdge,Puzzle2dEdgePatch,ChangeEdgeTips,12,msg:(EDGE_MISSING,NOOP),
    invalid:|p|{None},
    patch:|p,r|Puzzle2dEdgePatch::default(),
    texts:[(source_tip,0,new_source_tip,source_tip),(target_tip,1,new_target_tip,target_tip)],
    inverse:|r|M::ChangeEdgeTips(ChangeEdgeTips{id:Text::default(),new_source_tip:None,new_target_tip:None}));
leaf!(change_edge_visible,edges,Puzzle2dEdge,Puzzle2dEdgePatch,ChangeEdgeVisible,13,msg:(EDGE_MISSING,NOOP),
    invalid:|p|{None},
    patch:|p,r|Puzzle2dEdgePatch{visible:(p.new_visible!=r.visible).then_some(p.new_visible),..Default::default()},
    texts:[],
    inverse:|r|M::ChangeEdgeVisible(ChangeEdgeVisible{id:Text::default(),new_visible:r.visible}));
leaf!(change_edge_locked,edges,Puzzle2dEdge,Puzzle2dEdgePatch,ChangeEdgeLocked,14,msg:(EDGE_MISSING,NOOP),
    invalid:|p|{None},
    patch:|p,r|Puzzle2dEdgePatch{locked:(p.new_locked!=r.locked).then_some(p.new_locked),..Default::default()},
    texts:[],
    inverse:|r|M::ChangeEdgeLocked(ChangeEdgeLocked{id:Text::default(),new_locked:r.locked}));
leaf!(replace_edge_geometry,edges,Puzzle2dEdge,Puzzle2dEdgePatch,ReplaceEdgeGeometry,15,msg:(EDGE_MISSING,NOOP),
    invalid:|p|{finite!("newGap"=>p.new_gap,"newShift"=>p.new_shift,"newRise"=>p.new_rise,"newRotation"=>p.new_rotation,"newTurn"=>p.new_turn,"newTilt"=>p.new_tilt,"newX"=>p.new_x,"newY"=>p.new_y);None},
    patch:|p,r|Puzzle2dEdgePatch{gap:(p.new_gap!=r.gap).then_some(p.new_gap),shift:(p.new_shift!=r.shift).then_some(p.new_shift),rise:(p.new_rise!=r.rise).then_some(p.new_rise),rotation:(p.new_rotation!=r.rotation).then_some(p.new_rotation),turn:(p.new_turn!=r.turn).then_some(p.new_turn),tilt:(p.new_tilt!=r.tilt).then_some(p.new_tilt),x:(p.new_x!=r.x).then_some(p.new_x),y:(p.new_y!=r.y).then_some(p.new_y),..Default::default()},
    texts:[],
    inverse:|r|M::ReplaceEdgeGeometry(ReplaceEdgeGeometry{id:Text::default(),new_gap:r.gap,new_shift:r.shift,new_rise:r.rise,new_rotation:r.rotation,new_turn:r.turn,new_tilt:r.tilt,new_x:r.x,new_y:r.y}));
leaf!(move_target_region,regions,Puzzle2dTargetRegion,Puzzle2dTargetRegionPatch,MoveTargetRegion,16,msg:(REGION_MISSING,NOOP),
    invalid:|p|{finite!("newX"=>p.new_x,"newY"=>p.new_y);None},
    patch:|p,r|Puzzle2dTargetRegionPatch{x:(p.new_x!=r.x).then_some(p.new_x),y:(p.new_y!=r.y).then_some(p.new_y),..Default::default()},
    texts:[],
    inverse:|r|M::MoveTargetRegion(MoveTargetRegion{id:Text::default(),new_x:r.x,new_y:r.y}));
leaf!(resize_target_region,regions,Puzzle2dTargetRegion,Puzzle2dTargetRegionPatch,ResizeTargetRegion,17,msg:(REGION_MISSING,NOOP),
    invalid:|p|{finite!("newWidth"=>p.new_width,"newHeight"=>p.new_height);None},
    patch:|p,r|Puzzle2dTargetRegionPatch{width:(p.new_width!=r.width).then_some(p.new_width),height:(p.new_height!=r.height).then_some(p.new_height),..Default::default()},
    texts:[],
    inverse:|r|M::ResizeTargetRegion(ResizeTargetRegion{id:Text::default(),new_width:r.width,new_height:r.height}));
leaf!(edit_target_region_label,regions,Puzzle2dTargetRegion,Puzzle2dTargetRegionPatch,EditTargetRegionLabel,18,msg:(REGION_MISSING,NOOP),
    invalid:|p|{None},
    patch:|p,r|Puzzle2dTargetRegionPatch::default(),
    texts:[(label,0,new_label,label)],
    inverse:|r|M::EditTargetRegionLabel(EditTargetRegionLabel{id:Text::default(),new_label:None}));
leaf!(change_target_region_hidden,regions,Puzzle2dTargetRegion,Puzzle2dTargetRegionPatch,ChangeTargetRegionHidden,19,msg:(REGION_MISSING,NOOP),
    invalid:|p|{None},
    patch:|p,r|Puzzle2dTargetRegionPatch{hidden:(p.new_hidden!=r.hidden).then_some(p.new_hidden),..Default::default()},
    texts:[],
    inverse:|r|M::ChangeTargetRegionHidden(ChangeTargetRegionHidden{id:Text::default(),new_hidden:r.hidden}));
leaf!(change_target_region_locked,regions,Puzzle2dTargetRegion,Puzzle2dTargetRegionPatch,ChangeTargetRegionLocked,20,msg:(REGION_MISSING,NOOP),
    invalid:|p|{None},
    patch:|p,r|Puzzle2dTargetRegionPatch{locked:(p.new_locked!=r.locked).then_some(p.new_locked),..Default::default()},
    texts:[],
    inverse:|r|M::ChangeTargetRegionLocked(ChangeTargetRegionLocked{id:Text::default(),new_locked:r.locked}));

/// 🆔 Changes the manifest id: the command id and the base id are cloned stepwise.
pub mod change_manifest_id{
    use super::*;
    fn count(_:&Puzzle2dSnapshot)->usize{1}
    fn is_at(_:&Puzzle2dSnapshot,_:usize,_:&M)->bool{true}
    fn check(m:&M,s:&Puzzle2dSnapshot,_:usize)->Verdict{let M::ChangeManifestId(p)=m else{unreachable!("admitted leaf")};if p.new_manifest_id==s.meta.manifest_id{Verdict::Same}else{Verdict::Go}}
    fn open(_:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize)->Result<usize,TryReserveError>{Ok(0)}
    fn skeleton(_:&M,_:&Puzzle2dSnapshot,_:usize,rows:&mut Inverse){rows.push(M::ChangeManifestId(ChangeManifestId{new_manifest_id:None}))}
    fn source<'a>(m:Ref<'a,M>,_:Ref<'a,Puzzle2dSnapshot>,_:usize)->Ref<'a,OptText>{m.project(210,|m|match m{M::ChangeManifestId(p)=>&p.new_manifest_id,_=>unreachable!("admitted leaf")})}
    fn base<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle2dSnapshot>,_:usize)->Ref<'a,OptText>{s.project(4,|s|&s.meta).project(211,|m|&m.manifest_id)}
    fn put_diff(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){d.meta=Some(Puzzle2dMetaPatch{manifest_id:Some(v),..Default::default()})}
    fn put_inverse(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptText){if let Some(M::ChangeManifestId(p))=rows.first_mut(){p.new_manifest_id=v}}
    pub static SPEC:Spec=Spec{
        mode:Mode::Single,count,is_at,place:zero,invalid:never,missing:Msg::Fixed(""),nested_missing:Msg::Fixed(""),duplicate:Msg::Fixed(""),noop:Msg::Fixed("Manifest id is unchanged."),tg:TG_NONE,ta:None,tb:None,shape:None,check,open,open_bytes:0,row_bytes:size_of::<OptText>(),skeleton,ireserve:1,cascade:None,
        dfills:&[Fill::O(Step{n:0,source,put:put_diff,when:always})],
        ifills:&[Fill::O(Step{n:1,source:base,put:put_inverse,when:always})],
    };
}

/// 📚 Replaces the kind catalogs: the command catalogs and the base catalogs are cloned stepwise.
pub mod replace_kind_catalogs{
    use super::*;
    fn count(_:&Puzzle2dSnapshot)->usize{1}
    fn is_at(_:&Puzzle2dSnapshot,_:usize,_:&M)->bool{true}
    fn invalid(_:&M)->Option<&'static str>{None}
    fn check(m:&M,s:&Puzzle2dSnapshot,_:usize)->Verdict{let M::ReplaceKindCatalogs(p)=m else{unreachable!("admitted leaf")};if p.new_catalogs==s.meta.kind_catalogs{Verdict::Same}else{Verdict::Go}}
    fn open(_:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize)->Result<usize,TryReserveError>{Ok(0)}
    fn skeleton(_:&M,_:&Puzzle2dSnapshot,_:usize,rows:&mut Inverse){rows.push(M::ReplaceKindCatalogs(ReplaceKindCatalogs{new_catalogs:None}))}
    fn source<'a>(m:Ref<'a,M>,_:Ref<'a,Puzzle2dSnapshot>,_:usize)->Ref<'a,OptCat>{m.project(220,|m|match m{M::ReplaceKindCatalogs(p)=>&p.new_catalogs,_=>unreachable!("admitted leaf")})}
    fn base<'a>(_:Ref<'a,M>,s:Ref<'a,Puzzle2dSnapshot>,_:usize)->Ref<'a,OptCat>{s.project(4,|s|&s.meta).project(221,|m|&m.kind_catalogs)}
    fn put_diff(d:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptCat){d.meta=Some(Puzzle2dMetaPatch{kind_catalogs:Some(v),..Default::default()})}
    fn put_inverse(rows:&mut Inverse,_:&M,_:&Puzzle2dSnapshot,_:usize,v:OptCat){if let Some(M::ReplaceKindCatalogs(p))=rows.first_mut(){p.new_catalogs=v}}
    pub static SPEC:Spec=Spec{
        mode:Mode::Single,count,is_at,place:zero,invalid,missing:Msg::Fixed(""),nested_missing:Msg::Fixed(""),duplicate:Msg::Fixed(""),noop:Msg::Fixed("Kind catalogs are unchanged."),tg:TG_NONE,ta:None,tb:None,shape:None,check,open,open_bytes:0,row_bytes:size_of::<OptCat>(),skeleton,ireserve:1,cascade:None,
        dfills:&[Fill::C(Step{n:0,source,put:put_diff,when:always})],
        ifills:&[Fill::C(Step{n:1,source:base,put:put_inverse,when:always})],
    };
}

/// 🧭️ The funded row leaf of a mutation, absent for the leaves another shape module funds or the engine does not fund yet.
pub fn spec(m:&M)->Option<&'static Spec>{
    Some(match m{
        M::MoveNode(_)=>&move_node::SPEC,
        M::ScaleNode(_)=>&scale_node::SPEC,
        M::ChangeNodeVisible(_)=>&change_node_visible::SPEC,
        M::ChangeNodeLocked(_)=>&change_node_locked::SPEC,
        M::ChangeNodeRoot(_)=>&change_node_root::SPEC,
        M::ChangeNodeAnchor(_)=>&change_node_anchor::SPEC,
        M::ChangeNodeKind(_)=>&change_node_kind::SPEC,
        M::ChangeNodeIcon(_)=>&change_node_icon::SPEC,
        M::EditNodeText(_)=>&edit_node_text::SPEC,
        M::ReplaceNodeGeometry(_)=>&replace_node_geometry::SPEC,
        M::ChangeEdgeKind(_)=>&change_edge_kind::SPEC,
        M::ChangeEdgeTips(_)=>&change_edge_tips::SPEC,
        M::ChangeEdgeVisible(_)=>&change_edge_visible::SPEC,
        M::ChangeEdgeLocked(_)=>&change_edge_locked::SPEC,
        M::ReplaceEdgeGeometry(_)=>&replace_edge_geometry::SPEC,
        M::MoveTargetRegion(_)=>&move_target_region::SPEC,
        M::ResizeTargetRegion(_)=>&resize_target_region::SPEC,
        M::EditTargetRegionLabel(_)=>&edit_target_region_label::SPEC,
        M::ChangeTargetRegionHidden(_)=>&change_target_region_hidden::SPEC,
        M::ChangeTargetRegionLocked(_)=>&change_target_region_locked::SPEC,
        M::ChangeManifestId(_)=>&change_manifest_id::SPEC,
        M::ReplaceKindCatalogs(_)=>&replace_kind_catalogs::SPEC,
        _=>return None,
    })
}
