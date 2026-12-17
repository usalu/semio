//! 🌊️ Funded 3D cascades: the attractions that a deleted object or a removed vortex severs, found and cloned one attraction per turn into the removals and, in reverse order, into the reconnect rows.
use super::{Cascade,Text,Inverse,Ref};
use super::rows::{objects,attractions};
use super::super::{Puzzle3dMutation as M,Puzzle3dSnapshot,Puzzle3dDiff,ConnectVortices};
use semio_s_artifact_puzzle_3d_model::Puzzle3dAttraction;

fn id<'a>(s:Ref<'a,Puzzle3dSnapshot>,at:usize)->Ref<'a,Text>{attractions::base_row(s,at,1).project(80,|r|&r.id)}
fn row<'a>(s:Ref<'a,Puzzle3dSnapshot>,at:usize)->Ref<'a,Puzzle3dAttraction>{attractions::base_row(s,at,1)}
fn put_diff(d:&mut Puzzle3dDiff,at:usize,v:Text){attractions::put_rem(d,at,v)}
fn put_inverse(rows:&mut Inverse,a:Puzzle3dAttraction,at:usize){rows.push(M::ConnectVortices(ConnectVortices{id:a.id,attracting:a.attracting,attracted:a.attracted,gap:a.gap,shift:a.shift,rise:a.rise,rotation:a.rotation,turn:a.turn,tilt:a.tilt,x:a.x,y:a.y,index:Some(at)}))}
fn vortex_of<'a>(end:&'a str,object:&str)->Option<&'a str>{end.strip_prefix(object)?.strip_prefix(':')}

fn touches_object(m:&M,s:&Puzzle3dSnapshot,at:usize,a:&Puzzle3dAttraction)->bool{
    let M::DeleteObject(p)=m else{unreachable!("admitted leaf")};
    let vortices=&objects::row(s,at).vortices;
    let touch=|end:&str|vortex_of(end,&p.id).is_some_and(|v|vortices.iter().any(|x|x.id==v));
    touch(&a.attracting)||touch(&a.attracted)
}

fn touches_vortex(m:&M,_:&Puzzle3dSnapshot,_:usize,a:&Puzzle3dAttraction)->bool{
    let M::RemoveObjectVortex(p)=m else{unreachable!("admitted leaf")};
    let touch=|end:&str|vortex_of(end,&p.object_id)==Some(p.vortex_id.as_str());
    touch(&a.attracting)||touch(&a.attracted)
}

/// 🗑️ Deleting an object severs every attraction that ends in one of its vortices.
pub static DELETE_OBJECT:Cascade=Cascade{touches:touches_object,id,row,open:attractions::open_rem_n,removal_bytes:attractions::rem_bytes(),put_diff,put_inverse};

/// 🔌 Removing one vortex severs every attraction that ends in it.
pub static REMOVE_VORTEX:Cascade=Cascade{touches:touches_vortex,id,row,open:attractions::open_rem_n,removal_bytes:attractions::rem_bytes(),put_diff,put_inverse};
