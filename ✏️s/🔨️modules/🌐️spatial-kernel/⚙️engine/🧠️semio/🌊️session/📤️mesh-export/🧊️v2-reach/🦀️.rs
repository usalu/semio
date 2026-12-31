//! 🧭️ Revision-pinned funded rank lookup for native v2 exchange pools.
use semio_framework_3d_brep_engine::Brep;
use semio_framework_3d_brep_engine_session_cursors::PreviewReach;
use semio_framework_3d_brep_representation::arena::ArenaId;
use semio_framework_3d_brep_representation::topology::EntityRef;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;

macro_rules! pool {
    ($scope:expr, $target:expr, $set:ident, $id:ident, $body:expr) => {
        match $target {
            EntityRef::Vertex($id) => { let $set = &$scope.vertices.0; $body }
            EntityRef::Edge($id) => { let $set = &$scope.edges.0; $body }
            EntityRef::Coedge($id) => { let $set = &$scope.coedges.0; $body }
            EntityRef::Loop($id) => { let $set = &$scope.loops.0; $body }
            EntityRef::Face($id) => { let $set = &$scope.faces.0; $body }
            EntityRef::Shell($id) => { let $set = &$scope.shells.0; $body }
            EntityRef::Solid($id) => { let $set = &$scope.solids.0; $body }
            EntityRef::Curve3($id) => { let $set = &$scope.curves3.0; $body }
            EntityRef::Curve2($id) => { let $set = &$scope.curves2.0; $body }
            EntityRef::Surface($id) => { let $set = &$scope.surfaces.0; $body }
        }
    };
}

/// 🧭️ Owns one selected source reach and resolves one entity rank per funded scan.
pub(super) struct V2Reach {
    owner:usize, source:usize, revision:u64, reach:PreviewReach, target:Option<EntityRef>, cursor:usize, answer:Option<usize>, complete:bool,
}
semio_framework_value::artifact_retire_struct!(V2Reach {owner,source,revision,reach,target,cursor,answer,complete});

impl V2Reach {
    pub(super) fn plan(kernel:&Brep, handle:&str)->Result<Self,ValueError> {
        if handle.len()!=64 || !kernel.original_validation_is_certified(handle)? {return Err(ValueError::invariant("v2 reach requires a certified source"));}
        let revision=kernel.preview_validation_revision();
        Ok(Self {owner:std::ptr::from_ref(kernel) as usize,source:handle.as_ptr() as usize,revision,reach:PreviewReach::new(revision),target:None,cursor:0,answer:None,complete:false})
    }
    fn check(&self,kernel:&Brep,handle:&str)->Result<(),ValueError> {
        if self.owner!=std::ptr::from_ref(kernel) as usize || self.source!=handle.as_ptr() as usize || handle.len()!=64 || self.revision!=kernel.preview_validation_revision() || !kernel.original_validation_is_certified(handle)? {return Err(ValueError::invariant("v2 reach source changed"));}
        Ok(())
    }
    pub(super) fn reached(&self)->bool {self.reach.done()}
    pub(super) fn vertex_count(&self,kernel:&Brep,handle:&str)->Result<usize,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        Ok(self.reach.scope().vertices.0.len())
    }
    pub(super) fn vertex_demand(&self,kernel:&Brep,handle:&str,index:usize)->Result<usize,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        let vertices=&self.reach.scope().vertices.0;
        let (id,())=vertices.ranked(index).ok_or_else(||ValueError::invariant("v2 vertex is absent"))?;
        Ok(kernel.certified_solid_depth(handle)?.max(vertices.next_rank_depth_demand(index)?).max(kernel.tessellation_body().vertices.next_slot_depth_demand(id.raw_index() as usize)?))
    }
    pub(super) fn vertex(&self,kernel:&Brep,handle:&str,index:usize)->Result<([f64;3],f64,u64),ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        let (id,())=self.reach.scope().vertices.0.ranked(index).ok_or_else(||ValueError::invariant("v2 vertex is absent"))?;
        let v=kernel.tessellation_body().vertices.get(*id).ok_or_else(||ValueError::invariant("v2 vertex is absent"))?;
        Ok(([v.position.x,v.position.y,v.position.z],v.tol.0,v.label.0))
    }
    pub(super) fn curve3_count(&self,kernel:&Brep,handle:&str)->Result<usize,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        Ok(self.reach.scope().curves3.0.len())
    }
    pub(super) fn curve3_demand(&self,kernel:&Brep,handle:&str,index:usize)->Result<usize,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        let curves=&self.reach.scope().curves3.0;
        let (id,())=curves.ranked(index).ok_or_else(||ValueError::invariant("v2 curve is absent"))?;
        Ok(kernel.certified_solid_depth(handle)?.max(curves.next_rank_depth_demand(index)?).max(kernel.tessellation_body().curves3.next_slot_depth_demand(id.raw_index() as usize)?))
    }
    pub(super) fn curve3<'a>(&self,kernel:&'a Brep,handle:&str,index:usize)->Result<&'a semio_framework_3d_brep_representation::curve::Curve3,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        let (id,())=self.reach.scope().curves3.0.ranked(index).ok_or_else(||ValueError::invariant("v2 curve is absent"))?;
        kernel.tessellation_body().curves3.get(*id).ok_or_else(||ValueError::invariant("v2 curve is absent"))
    }
    pub(super) fn ring_count(&self,kernel:&Brep,handle:&str)->Result<usize,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        Ok(self.reach.scope().loops.0.len())
    }
    pub(super) fn ring_demand(&self,kernel:&Brep,handle:&str,index:usize,current:Option<EntityRef>)->Result<usize,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        let loops=&self.reach.scope().loops.0;
        let (id,())=loops.ranked(index).ok_or_else(||ValueError::invariant("v2 loop is absent"))?;
        let body=kernel.tessellation_body(); let mut depth=kernel.certified_solid_depth(handle)?.max(loops.next_rank_depth_demand(index)?).max(body.loops.next_slot_depth_demand(id.raw_index() as usize)?);
        if let Some(EntityRef::Coedge(id))=current {depth=depth.max(body.coedges.next_slot_depth_demand(id.raw_index() as usize)?)}
        Ok(depth)
    }
    pub(super) fn ring<'a>(&self,kernel:&'a Brep,handle:&str,index:usize)->Result<(semio_framework_3d_brep_representation::arena::LoopId,&'a semio_framework_3d_brep_representation::topology::Loop),ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        let (id,())=self.reach.scope().loops.0.ranked(index).ok_or_else(||ValueError::invariant("v2 loop is absent"))?;
        Ok((*id,kernel.tessellation_body().loops.get(*id).ok_or_else(||ValueError::invariant("v2 loop is absent"))?))
    }
    pub(super) fn coedge<'a>(&self,kernel:&'a Brep,handle:&str,current:EntityRef)->Result<&'a semio_framework_3d_brep_representation::topology::Coedge,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        let EntityRef::Coedge(id)=current else {return Err(ValueError::invariant("v2 coedge is absent"))};
        kernel.tessellation_body().coedges.get(id).ok_or_else(||ValueError::invariant("v2 coedge is absent"))
    }
    pub(super) fn face_count(&self,kernel:&Brep,handle:&str)->Result<usize,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        Ok(self.reach.scope().faces.0.len())
    }
    pub(super) fn face_demand(&self,kernel:&Brep,handle:&str,index:usize)->Result<usize,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        let faces=&self.reach.scope().faces.0;
        let (id,())=faces.ranked(index).ok_or_else(||ValueError::invariant("v2 face is absent"))?;
        Ok(kernel.certified_solid_depth(handle)?.max(faces.next_rank_depth_demand(index)?).max(kernel.tessellation_body().faces.next_slot_depth_demand(id.raw_index() as usize)?))
    }
    pub(super) fn face<'a>(&self,kernel:&'a Brep,handle:&str,index:usize)->Result<&'a semio_framework_3d_brep_representation::topology::Face,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        let (id,())=self.reach.scope().faces.0.ranked(index).ok_or_else(||ValueError::invariant("v2 face is absent"))?;
        kernel.tessellation_body().faces.get(*id).ok_or_else(||ValueError::invariant("v2 face is absent"))
    }
    pub(super) fn shell_count(&self,kernel:&Brep,handle:&str)->Result<usize,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        Ok(self.reach.scope().shells.0.len())
    }
    pub(super) fn shell_demand(&self,kernel:&Brep,handle:&str,index:usize)->Result<usize,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        let shells=&self.reach.scope().shells.0;
        let (id,())=shells.ranked(index).ok_or_else(||ValueError::invariant("v2 shell is absent"))?;
        Ok(kernel.certified_solid_depth(handle)?.max(shells.next_rank_depth_demand(index)?).max(kernel.tessellation_body().shells.next_slot_depth_demand(id.raw_index() as usize)?))
    }
    pub(super) fn shell<'a>(&self,kernel:&'a Brep,handle:&str,index:usize)->Result<(semio_framework_3d_brep_representation::arena::ShellId,&'a semio_framework_3d_brep_representation::topology::Shell),ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        let (id,())=self.reach.scope().shells.0.ranked(index).ok_or_else(||ValueError::invariant("v2 shell is absent"))?;
        Ok((*id,kernel.tessellation_body().shells.get(*id).ok_or_else(||ValueError::invariant("v2 shell is absent"))?))
    }
    pub(super) fn solid_count(&self,kernel:&Brep,handle:&str)->Result<usize,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        Ok(self.reach.scope().solids.0.len())
    }
    pub(super) fn solid_demand(&self,kernel:&Brep,handle:&str,index:usize)->Result<usize,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        let solids=&self.reach.scope().solids.0;
        let (id,())=solids.ranked(index).ok_or_else(||ValueError::invariant("v2 solid is absent"))?;
        Ok(kernel.certified_solid_depth(handle)?.max(solids.next_rank_depth_demand(index)?).max(kernel.tessellation_body().solids.next_slot_depth_demand(id.raw_index() as usize)?))
    }
    pub(super) fn solid<'a>(&self,kernel:&'a Brep,handle:&str,index:usize)->Result<&'a semio_framework_3d_brep_representation::topology::Solid,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        let (id,())=self.reach.scope().solids.0.ranked(index).ok_or_else(||ValueError::invariant("v2 solid is absent"))?;
        kernel.tessellation_body().solids.get(*id).ok_or_else(||ValueError::invariant("v2 solid is absent"))
    }
    fn label_pool(&self,kernel:&Brep,handle:&str,index:usize)->Result<(usize,usize),ValueError> {
        let counts=[self.vertex_count(kernel,handle)?,self.edge_count(kernel,handle)?,self.face_count(kernel,handle)?,self.shell_count(kernel,handle)?,self.solid_count(kernel,handle)?];
        let mut rank=index;
        for (pool,count) in counts.into_iter().enumerate() {if rank<count {return Ok((pool,rank))} rank-=count;}
        Err(ValueError::invariant("v2 label is absent"))
    }
    pub(super) fn label_count(&self,kernel:&Brep,handle:&str)->Result<usize,ValueError> {
        Ok(self.vertex_count(kernel,handle)?+self.edge_count(kernel,handle)?+self.face_count(kernel,handle)?+self.shell_count(kernel,handle)?+self.solid_count(kernel,handle)?)
    }
    pub(super) fn label_demand(&self,kernel:&Brep,handle:&str,index:usize)->Result<usize,ValueError> {
        let (pool,rank)=self.label_pool(kernel,handle,index)?;
        match pool {0=>self.vertex_demand(kernel,handle,rank),1=>self.edge_demand(kernel,handle,rank),2=>self.face_demand(kernel,handle,rank),3=>self.shell_demand(kernel,handle,rank),_=>self.solid_demand(kernel,handle,rank)}
    }
    pub(super) fn label(&self,kernel:&Brep,handle:&str,index:usize)->Result<u64,ValueError> {
        let (pool,rank)=self.label_pool(kernel,handle,index)?;
        Ok(match pool {0=>self.vertex(kernel,handle,rank)?.2,1=>self.edge(kernel,handle,rank)?.label.0,2=>self.face(kernel,handle,rank)?.label.0,3=>self.shell(kernel,handle,rank)?.1.label.0,_=>self.solid(kernel,handle,rank)?.label.0})
    }
    pub(super) fn edge_count(&self,kernel:&Brep,handle:&str)->Result<usize,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        Ok(self.reach.scope().edges.0.len())
    }
    pub(super) fn sphere_shape(&self,kernel:&Brep,handle:&str)->Result<bool,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        let s=self.reach.scope();
        Ok(self.reach.done() && [s.vertices.0.len(),s.curves3.0.len(),s.curves2.0.len(),s.surfaces.0.len(),s.edges.0.len(),s.coedges.0.len(),s.loops.0.len(),s.faces.0.len(),s.shells.0.len(),s.solids.0.len()]==[2,3,4,1,3,4,1,1,1,1])
    }
    pub(super) fn edge_demand(&self,kernel:&Brep,handle:&str,index:usize)->Result<usize,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        let edges=&self.reach.scope().edges.0;
        let (id,())=edges.ranked(index).ok_or_else(||ValueError::invariant("v2 edge is absent"))?;
        let body=kernel.tessellation_body();
        let edge=body.edges.get(*id).ok_or_else(||ValueError::invariant("v2 edge is absent"))?;
        Ok(kernel.certified_solid_depth(handle)?.max(edges.next_rank_depth_demand(index)?).max(body.edges.next_slot_depth_demand(id.raw_index() as usize)?).max(body.curves3.next_slot_depth_demand(edge.curve.raw_index() as usize)?).max(body.vertices.next_slot_depth_demand(edge.v0.raw_index() as usize)?))
    }
    pub(super) fn edge<'a>(&self,kernel:&'a Brep,handle:&str,index:usize)->Result<&'a semio_framework_3d_brep_representation::topology::Edge,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        let (id,())=self.reach.scope().edges.0.ranked(index).ok_or_else(||ValueError::invariant("v2 edge is absent"))?;
        kernel.tessellation_body().edges.get(*id).ok_or_else(||ValueError::invariant("v2 edge is absent"))
    }
    pub(super) fn surface_count(&self,kernel:&Brep,handle:&str)->Result<usize,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        Ok(self.reach.scope().surfaces.0.len())
    }
    pub(super) fn surface_demand(&self,kernel:&Brep,handle:&str,index:usize)->Result<usize,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        let curves=&self.reach.scope().surfaces.0;
        let (id,())=curves.ranked(index).ok_or_else(||ValueError::invariant("v2 surface is absent"))?;
        Ok(kernel.certified_solid_depth(handle)?.max(curves.next_rank_depth_demand(index)?).max(kernel.tessellation_body().surfaces.next_slot_depth_demand(id.raw_index() as usize)?))
    }
    pub(super) fn surface<'a>(&self,kernel:&'a Brep,handle:&str,index:usize)->Result<&'a semio_framework_3d_brep_representation::surface::Surface,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        let (id,())=self.reach.scope().surfaces.0.ranked(index).ok_or_else(||ValueError::invariant("v2 surface is absent"))?;
        kernel.tessellation_body().surfaces.get(*id).ok_or_else(||ValueError::invariant("v2 surface is absent"))
    }
    pub(super) fn curve2_count(&self,kernel:&Brep,handle:&str)->Result<usize,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        Ok(self.reach.scope().curves2.0.len())
    }
    pub(super) fn curve2_demand(&self,kernel:&Brep,handle:&str,index:usize)->Result<usize,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        let curves=&self.reach.scope().curves2.0;
        let (id,())=curves.ranked(index).ok_or_else(||ValueError::invariant("v2 curve is absent"))?;
        Ok(kernel.certified_solid_depth(handle)?.max(curves.next_rank_depth_demand(index)?).max(kernel.tessellation_body().curves2.next_slot_depth_demand(id.raw_index() as usize)?))
    }
    pub(super) fn curve2<'a>(&self,kernel:&'a Brep,handle:&str,index:usize)->Result<&'a semio_framework_3d_brep_representation::curve::Curve2,ValueError> {
        self.check(kernel,handle)?; self.admitted()?;
        if !self.reach.done() {return Err(ValueError::invariant("v2 reach is incomplete"))}
        let (id,())=self.reach.scope().curves2.0.ranked(index).ok_or_else(||ValueError::invariant("v2 curve is absent"))?;
        kernel.tessellation_body().curves2.get(*id).ok_or_else(||ValueError::invariant("v2 curve is absent"))
    }
    pub(super) fn begin_demand(&self,kernel:&Brep,handle:&str)->Result<RetirementDemand,ValueError> {
        self.check(kernel,handle)?;
        if !self.reach.done() || (self.target.is_some() && !self.complete) {return Err(ValueError::invariant("v2 reach is busy"));}
        self.admitted()?;
        Ok(RetirementDemand {copy_bytes:std::mem::size_of::<EntityRef>()+3*std::mem::size_of::<usize>(),depth:kernel.certified_solid_depth(handle)?.max(1),..Default::default()})
    }
    pub(super) fn begin(&mut self,kernel:&Brep,handle:&str,target:EntityRef,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError> {
        self.check(kernel,handle)?;
        if !self.reach.done() || (self.target.is_some() && !self.complete) {return Err(ValueError::invariant("v2 reach is busy"));}
        let grant=effect.grant(); let demand=self.begin_demand(kernel,handle)?;
        if grant.maximum_items==0 || !retained_clone_grant_admits(grant,demand) || !effect.performed(1)? {return Ok(Default::default())}
        self.target=Some(target); self.cursor=0; self.answer=None; self.complete=false;
        Ok(RetainedCloneProgress {copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
    }
    fn admitted(&self)->Result<(),ValueError> {
        let s=self.reach.scope();
        let counts=[s.vertices.0.len(),s.curves3.0.len(),s.curves2.0.len(),s.surfaces.0.len(),s.edges.0.len(),s.coedges.0.len(),s.loops.0.len(),s.faces.0.len(),s.shells.0.len(),s.solids.0.len()];
        if counts.iter().any(|&count|count>4096 || (self.reach.done() && count==0)) {return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"v2 reachable pools exceed exchange bounds"));}
        Ok(())
    }
    pub(super) fn answer(&self,kernel:&Brep,handle:&str)->Result<Option<Option<usize>>,ValueError> {self.check(kernel,handle)?; Ok(self.complete.then_some(self.answer))}
    pub(super) fn demand(&self,kernel:&Brep,handle:&str,copy:usize)->Result<RetirementDemand,ValueError> {
        self.check(kernel,handle)?;
        self.admitted()?;
        if !self.reach.done() {return self.reach.demand(kernel,handle,copy)}
        let mut depth=kernel.certified_solid_depth(handle)?.max(1);
        if let Some(target)=self.target {if !self.complete {depth=depth.max(pool!(self.reach.scope(),target,set,_id,if self.cursor<set.len(){set.next_rank_depth_demand(self.cursor)?}else{1}));}}
        Ok(RetirementDemand {copy_bytes:4*std::mem::size_of::<usize>(),depth,..Default::default()})
    }
    pub(super) fn step(&mut self,kernel:&Brep,handle:&str,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError> {
        let grant=effect.grant(); let demand=self.demand(kernel,handle,grant.maximum_copy_bytes)?;
        if grant.maximum_items==0 || !retained_clone_grant_admits(grant,demand) {return Ok(Default::default())}
        if !self.reach.done() {return self.reach.step(kernel,handle,effect)}
        let Some(target)=self.target else {return Ok(Default::default())};
        if self.complete || !effect.performed(1)? {return Ok(Default::default())}
        let result=pool!(self.reach.scope(),target,set,id,set.ranked(self.cursor).map(|(found,())|*found==id));
        match result {Some(true)=>{self.answer=Some(self.cursor);self.complete=true},Some(false)=>self.cursor+=1,None=>self.complete=true}
        Ok(RetainedCloneProgress {copied_items:1,copied_bytes:4*std::mem::size_of::<usize>(),..Default::default()})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::OriginalRetirementPump;
    use semio_framework_value::RetainedCloneGrant;

    #[test]
    fn funded_native_box_reach_resolves_every_edge_rank_and_rejects_changed_source() {
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🧫️certified-box/🔣️.json")).unwrap();
        let dims:[f64;3]=std::array::from_fn(|i|fixture["dimensions"][i].as_f64().unwrap());
        let oracle=parry3d::shape::Cuboid::new(parry3d::math::Vector::new(dims[0] as f32/2.0,dims[1] as f32/2.0,dims[2] as f32/2.0));
        assert_eq!(f64::from(oracle.half_extents[0])*2.0,dims[0]);
        let mut kernel=Brep::new(); let handle=kernel.box_prim_sync(dims[0],dims[1],dims[2]).unwrap();
        let mut job=V2Reach::plan(&kernel,handle.as_str()).unwrap();
        let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256};
        for _ in 0..100_000 {
            if job.reach.done() {break}
            let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|job.step(&kernel,handle.as_str(),effect)).unwrap().unwrap();
            assert!(result.unwrap().fits(grant));
        }
        assert!(job.reach.done());
        assert_eq!(job.reach.scope().edges.0.len(),fixture["expectedEdges"].as_u64().unwrap() as usize);
        for rank in 0..job.reach.scope().edges.0.len() {
            let id=*job.reach.scope().edges.0.ranked(rank).unwrap().0;
            let body=kernel.tessellation_body(); let edge=body.edges.get(id).unwrap();
            for vertex in [edge.v0,edge.v1] {
                let p=body.vertices.get(vertex).unwrap().position;
                for (i,value) in [p.x,p.y,p.z].into_iter().enumerate() {
                    assert!(((value-dims[i]/2.0).abs()-f64::from(oracle.half_extents[i])).abs()<1e-8);
                }
            }
            let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|job.begin(&kernel,handle.as_str(),EntityRef::Edge(id),effect)).unwrap().unwrap();
            assert!(result.unwrap().fits(grant));
            while job.answer(&kernel,handle.as_str()).unwrap().is_none() {
                let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|job.step(&kernel,handle.as_str(),effect)).unwrap().unwrap();
                assert!(result.unwrap().fits(grant));
            }
            assert_eq!(job.answer(&kernel,handle.as_str()).unwrap(),Some(Some(rank)));
        }
        let _other=kernel.box_prim_sync(1.0,1.0,1.0).unwrap();
        assert!(job.demand(&kernel,handle.as_str(),grant.maximum_copy_bytes).is_err());
        assert!(job.answer(&kernel,handle.as_str()).is_err());
    }
}
