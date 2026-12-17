//! 🧱️ The Puzzle5d variant table of the retained engine: the funded leaf specs and the few variant matches the shared engine may not know.
use super as mu;
use engine::{Cmd,Inv,Kind,Selecting,Dup,InsSpec as EInsSpec,InvB as EInvB,InvRow as EInvRow,KeySpec as EKeySpec,Leaf,Patch,Probe,Puzzle5dRetained,RowSpec as ERowSpec,Scope,Shape,Spec as ESpec,StrSpec as EStrSpec,Table,TextSpec as ETextSpec,Ref,Text,OptText,S};
use engine::standards::v1::subsets::any::schema::document_records::{Puzzle5dFastener,Puzzle5dGrip,Puzzle5dKindCatalogs,Puzzle5dPart};
use engine::standards::v1::subsets::any::schema::mutations::splice_scene_rows::SpliceSceneRows as Spl;
use engine::standards::v1::subsets::any::schema::mutations::splice_scene_row_batch::SpliceSceneRowBatch as Bat;
use mu::{Puzzle5dMutation as M};
use protocol::RetainedMutation;

pub type Spec=ESpec<M>;pub type KeySpec=EKeySpec<M>;pub type TextSpec=ETextSpec<M>;pub type StrSpec=EStrSpec<M>;pub type InvB=EInvB<M>;pub type InsSpec=EInsSpec<M>;
pub type RowSpec<R>=ERowSpec<M,R>;pub type InvRow<R>=EInvRow<M,R>;
pub type Puzzle5dMutationPreparation=engine::Puzzle5dMutationPreparation<M>;

#[path="🧱️leaves/🦀️.rs"]
mod leaves;

impl RetainedMutation<S> for M{type Preparation=Puzzle5dMutationPreparation;}

fn empty_grip()->Puzzle5dGrip{Puzzle5dGrip{id:Text::new(),grip_kind:None,grip_2d:Default::default(),grip_3d:Default::default()}}

impl Puzzle5dRetained for M{
    fn spec(m:&M)->Option<&'static Spec>{leaves::spec(m)}
    fn listed_leaf(m:&M)->Option<Leaf>{match m{M::AddPartGrip(_)=>Some(Leaf::Add),M::ReplacePartGrip(_)=>Some(Leaf::Replace),M::RemovePartGrip(_)=>Some(Leaf::Remove),M::DeletePart(_)=>Some(Leaf::Delete),M::ReplaceKindCatalogs(_)=>Some(Leaf::Catalogs),M::SpliceSceneRows(_)=>Some(Leaf::Splice),M::SpliceSceneRowBatch(_)=>Some(Leaf::Batch),M::DragSelection2d(_)|M::DragSelection3d(_)|M::RotateSelection3d(_)|M::ScaleSelection3d(_)=>Some(Leaf::Select),_=>None}}
    fn part_id<'a>(m:Ref<'a,M>)->Ref<'a,Text>{match m.get(){M::AddPartGrip(_)=>m.project(410,|m|match m{M::AddPartGrip(p)=>&p.part_id,_=>unreachable!("admitted leaf")}),M::ReplacePartGrip(_)=>m.project(411,|m|match m{M::ReplacePartGrip(p)=>&p.part_id,_=>unreachable!("admitted leaf")}),M::RemovePartGrip(_)=>m.project(412,|m|match m{M::RemovePartGrip(p)=>&p.part_id,_=>unreachable!("admitted leaf")}),_=>m.project(413,|m|match m{M::DeletePart(p)=>&p.id,_=>unreachable!("admitted leaf")})}}
    fn grip_id<'a>(m:Ref<'a,M>)->Ref<'a,Text>{match m.get(){M::AddPartGrip(_)=>m.project(420,|m|match m{M::AddPartGrip(p)=>&p.grip.id,_=>unreachable!("admitted leaf")}),M::ReplacePartGrip(_)=>m.project(421,|m|match m{M::ReplacePartGrip(p)=>&p.grip_id,_=>unreachable!("admitted leaf")}),_=>m.project(422,|m|match m{M::RemovePartGrip(p)=>&p.grip_id,_=>unreachable!("admitted leaf")})}}
    fn grip_row<'a>(m:Ref<'a,M>)->Ref<'a,Puzzle5dGrip>{match m.get(){M::AddPartGrip(_)=>m.project(430,|m|match m{M::AddPartGrip(p)=>&p.grip,_=>unreachable!("admitted leaf")}),_=>m.project(431,|m|match m{M::ReplacePartGrip(p)=>&p.new_grip,_=>unreachable!("admitted leaf")})}}
    fn new_kind<'a>(m:Ref<'a,M>)->Ref<'a,OptText>{m.project(440,|m|match m{M::ReplacePartGrip(p)=>&p.new_grip.grip_kind,_=>unreachable!("admitted leaf")})}
    fn new_2d_kind<'a>(m:Ref<'a,M>)->Ref<'a,OptText>{m.project(441,|m|match m{M::ReplacePartGrip(p)=>&p.new_grip.grip_2d.grip_kind,_=>unreachable!("admitted leaf")})}
    fn new_label<'a>(m:Ref<'a,M>)->Ref<'a,OptText>{m.project(442,|m|match m{M::ReplacePartGrip(p)=>&p.new_grip.grip_3d.label,_=>unreachable!("admitted leaf")})}
    fn new_catalogs<'a>(m:Ref<'a,M>)->Ref<'a,Option<Puzzle5dKindCatalogs>>{m.project(450,|m|match m{M::ReplaceKindCatalogs(p)=>&p.new_catalogs,_=>unreachable!("admitted leaf")})}
    fn connect(f:Puzzle5dFastener,tag:usize)->M{M::ConnectGrips(mu::connect_grips::ConnectGrips{id:f.id,source:f.source,target:f.target,fastener_kind:f.fastener_kind,gap:f.gap,shift:f.shift,rise:f.rise,rotation:f.rotation,turn:f.turn,tilt:f.tilt,x:f.x,y:f.y,index:Some(tag)})}
    fn removal_scope(m:&M)->Option<Scope<'_>>{match m{M::RemovePartGrip(p)=>Some(Scope::Grip{part:&p.part_id,grip:&p.grip_id}),M::DeletePart(p)=>Some(Scope::Part{id:&p.id}),_=>None}}
    fn inverse_skeleton(leaf:Leaf,at:Option<usize>,gat:Option<usize>)->M{
        match leaf{
            Leaf::Add=>M::RemovePartGrip(mu::remove_part_grip::RemovePartGrip{part_id:Text::new(),grip_id:Text::new()}),
            Leaf::Replace=>M::ReplacePartGrip(mu::replace_part_grip::ReplacePartGrip{part_id:Text::new(),grip_id:Text::new(),new_grip:empty_grip()}),
            Leaf::Remove=>M::AddPartGrip(mu::add_part_grip::AddPartGrip{part_id:Text::new(),grip:empty_grip(),index:gat}),
            Leaf::Delete=>M::CreatePart(mu::create_part::CreatePart{part:Puzzle5dPart::default(),index:at}),
            Leaf::Catalogs|Leaf::Splice|Leaf::Batch|Leaf::Select=>M::ReplaceKindCatalogs(mu::replace_kind_catalogs::ReplaceKindCatalogs{new_catalogs:None}),
        }
    }
    fn grip_id_changed(m:&M)->bool{matches!(m,M::ReplacePartGrip(r) if r.new_grip.id!=r.grip_id)}
    fn grip_key(m:&M)->Option<&str>{match m{M::AddPartGrip(r)=>Some(&r.grip.id),M::ReplacePartGrip(r)=>Some(&r.grip_id),M::RemovePartGrip(r)=>Some(&r.grip_id),_=>None}}
    fn part_key(m:&M)->Option<&str>{match m{M::AddPartGrip(r)=>Some(&r.part_id),M::ReplacePartGrip(r)=>Some(&r.part_id),M::RemovePartGrip(r)=>Some(&r.part_id),M::DeletePart(r)=>Some(&r.id),_=>None}}
    fn shape(m:&M)->Option<Shape<'_>>{match m{M::AddPartGrip(p)=>Some(Shape::Add{index:p.index}),M::ReplacePartGrip(p)=>Some(Shape::Replace{new_grip:&p.new_grip}),M::RemovePartGrip(_)=>Some(Shape::Remove),M::DeletePart(_)=>Some(Shape::Delete),_=>None}}
    fn catalogs_row(new_catalogs:Option<Puzzle5dKindCatalogs>)->M{M::ReplaceKindCatalogs(mu::replace_kind_catalogs::ReplaceKindCatalogs{new_catalogs})}
    fn put_tail_part_id(row:&mut M,v:Text)->bool{match row{M::RemovePartGrip(p)=>{p.part_id=v;true},M::ReplacePartGrip(p)=>{p.part_id=v;true},M::AddPartGrip(p)=>{p.part_id=v;true},_=>false}}
    fn put_tail_grip_id(row:&mut M,v:Text)->bool{match row{M::RemovePartGrip(p)=>{p.grip_id=v;true},M::ReplacePartGrip(p)=>{p.grip_id=v;true},_=>false}}
    fn put_tail_grip(row:&mut M,v:Puzzle5dGrip)->bool{match row{M::ReplacePartGrip(p)=>{p.new_grip=v;true},M::AddPartGrip(p)=>{p.grip=v;true},_=>false}}
    fn put_tail_part(row:&mut M,v:Puzzle5dPart)->bool{if let M::CreatePart(p)=row{p.part=v;true}else{false}}
    fn splice_single(m:&M)->bool{matches!(m,M::SpliceSceneRows(_))}
    fn splice_count(m:&M)->usize{match m{M::SpliceSceneRows(_)=>1,M::SpliceSceneRowBatch(p)=>p.edits.len(),_=>0}}
    fn splice_edit(m:&M,e:usize)->Option<&Spl>{match m{M::SpliceSceneRows(p)=>(e==0).then_some(p),M::SpliceSceneRowBatch(p)=>p.edits.get(e),_=>None}}
    fn splice_ref<'a>(m:Ref<'a,M>,e:usize)->Ref<'a,Spl>{
        if matches!(m.get(),M::SpliceSceneRows(_)){m.project(350,|m|match m{M::SpliceSceneRows(p)=>p,_=>unreachable!("admitted leaf")})}
        else{m.project(351,|m|match m{M::SpliceSceneRowBatch(p)=>&p.edits,_=>unreachable!("admitted leaf")}).project(300_000+e,move|v|v.get(e).expect("admitted edit"))}
    }
    fn splice_out(row:&mut M,n:usize,e:usize)->Option<&mut Spl>{match row{M::SpliceSceneRows(p)=>Some(p),M::SpliceSceneRowBatch(p)=>p.edits.get_mut(n-1-e),_=>None}}
    fn splice_row(single:bool)->M{if single{M::SpliceSceneRows(Spl::default())}else{M::SpliceSceneRowBatch(Bat{edits:Vec::new()})}}
    fn batch_edits(row:&mut M)->Option<&mut Vec<Spl>>{match row{M::SpliceSceneRowBatch(p)=>Some(&mut p.edits),_=>None}}
}

impl Selecting for M{
    fn selection(&self)->Option<Cmd<'_>>{
        Some(match self{
            M::DragSelection2d(r)=>Cmd{kind:Kind::Drag2d,targets:&r.targets,v:[r.dx,r.dy,0.0],angle:0.0},
            M::DragSelection3d(r)=>Cmd{kind:Kind::Drag3d,targets:&r.targets,v:r.offset,angle:0.0},
            M::RotateSelection3d(r)=>Cmd{kind:Kind::Rotate3d,targets:&r.targets,v:r.axis,angle:r.angle},
            M::ScaleSelection3d(r)=>Cmd{kind:Kind::Scale3d,targets:&r.targets,v:r.factors,angle:0.0},
            _=>return None,
        })
    }
    fn selection_row(id:Text,row:Inv)->Self{
        match row{
            Inv::Move2d(x,y)=>mu::move_part_2d(id,x,y),Inv::Move3d(o)=>mu::move_part_3d(id,o),Inv::MoveVolume(o)=>mu::move_target_volume(id,o),
            Inv::Rotate3d(q)=>mu::rotate_part_3d(id,q),Inv::RotateVolume(q)=>mu::rotate_target_volume(id,q),
            Inv::Scale3d(c)=>mu::scale_part_3d(id,c),Inv::ScaleVolume(c)=>mu::scale_target_volume(id,c),
        }
    }
}
