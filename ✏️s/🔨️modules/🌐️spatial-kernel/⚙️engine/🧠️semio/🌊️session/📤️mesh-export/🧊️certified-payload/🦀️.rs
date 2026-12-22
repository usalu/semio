//! 🧊️ Revision-pinned, funded JSON streaming from certified BRep edges.
use std::fmt::Write;
use semio_framework_3d_brep_curve::Curve3;
use semio_framework_3d_brep_engine::Brep;
use semio_framework_3d_brep_representation::arena::ArenaId;
use semio_framework_3d_brep_engine_session_cursors::PreviewReach;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;

const LIMIT: usize = 262_144;
#[derive(Clone, Copy)]
enum Phase { Header, Edge, Controls, Weights, Knots, End, Ready }
semio_framework_value::artifact_retire_leaf!(Phase);

/// 🧾️ Retains the exact solid reach and serializes one bounded token per turn.
#[derive(semio_framework_value::RetireOwned)]
pub struct CertifiedBrepPayload {
    owner: usize, source: usize, revision: u64, reach: PreviewReach, phase: Phase, edge: usize, item: usize,
    bytes: [u8; 512], len: usize, at: usize, emitted: usize,
}

struct Text<'a> { bytes: &'a mut [u8], len: usize }
impl Write for Text<'_> {
    fn write_str(&mut self, value: &str) -> std::fmt::Result {
        let end=self.len.checked_add(value.len()).ok_or(std::fmt::Error)?;
        self.bytes.get_mut(self.len..end).ok_or(std::fmt::Error)?.copy_from_slice(value.as_bytes()); self.len=end; Ok(())
    }
}

fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::UnsupportedOwner, "certified BRep payload exceeds limits or contains unsupported geometry") }

impl CertifiedBrepPayload {
    /// 🎟️ Pins a certified solid and its current native revision without cloning topology.
    pub fn plan(kernel: &Brep, handle: &str) -> Result<Self, ValueError> {
        if handle.len()!=64 || !kernel.original_validation_is_certified(handle)? { return Err(invalid()); }
        let revision=kernel.preview_validation_revision();
        Ok(Self { owner: std::ptr::from_ref(kernel) as usize, source: handle.as_ptr() as usize, revision, reach: PreviewReach::new(revision), phase: Phase::Header, edge: 0, item: 0, bytes: [0;512], len: 0, at: 0, emitted: 0 })
    }
    fn check(&self, kernel: &Brep, handle: &str) -> Result<(), ValueError> {
        if self.owner != std::ptr::from_ref(kernel) as usize || self.source != handle.as_ptr() as usize || handle.len()!=64 || self.revision != kernel.preview_validation_revision() || !kernel.original_validation_is_certified(handle)? { return Err(ValueError::invariant("certified BRep payload source changed")); }
        Ok(())
    }
    pub fn ready(&self) -> bool { matches!(self.phase, Phase::Ready) && self.at == self.len }
    /// 📏️ Quotes the next reachable-topology or bounded encoding event.
    pub fn demand(&self, kernel: &Brep, handle: &str, copy: usize) -> Result<RetirementDemand, ValueError> {
        self.check(kernel,handle)?;
        if !self.reach.done() { return self.reach.demand(kernel,handle,copy); }
        let mut depth=kernel.certified_solid_depth(handle)?.max(1);
        let edges=&self.reach.scope().edges.0;
        if self.edge < edges.len() {
            depth=depth.max(edges.next_rank_depth_demand(self.edge)?);
            let (id,())=edges.ranked(self.edge).ok_or_else(invalid)?; let body=kernel.tessellation_body();
            depth=depth.max(body.edges.next_slot_depth_demand(id.raw_index() as usize)?);
            let edge=body.edges.get(*id).ok_or_else(invalid)?;
            depth=depth.max(body.curves3.next_slot_depth_demand(edge.curve.raw_index() as usize)?);
        }
        Ok(RetirementDemand { copy_bytes: 512 + 5 * std::mem::size_of::<usize>(), depth, ..Default::default() })
    }
    /// 🪜️ Advances a single funded event and writes at most one byte.
    pub fn step(&mut self, kernel: &Brep, handle: &str, output: &mut [u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), ValueError> {
        let grant=effect.grant(); let quote=self.demand(kernel,handle,grant.maximum_copy_bytes)?;
        if grant.maximum_items==0 || !retained_clone_grant_admits(grant,quote) { return Ok((false,Default::default())); }
        if !self.reach.done() { let receipt=self.reach.step(kernel,handle,effect)?; return Ok((false,receipt)); }
        if self.ready() { return Ok((false,Default::default())); }
        if self.at<self.len {
            if output.is_empty() || !effect.performed(1)? { return Ok((false,Default::default())); }
            if self.emitted >= LIMIT { return Err(invalid()); }
            output[0]=self.bytes[self.at]; self.at+=1; self.emitted+=1;
            return Ok((true,RetainedCloneProgress { copied_items:1,copied_bytes:1 + 2 * std::mem::size_of::<usize>(),..Default::default() }));
        }
        if !effect.performed(1)? { return Ok((false,Default::default())); }
        self.len=0; self.at=0;
        let receipt=self.fill(kernel)?;
        Ok((false,receipt))
    }
    fn fill(&mut self, kernel: &Brep) -> Result<RetainedCloneProgress, ValueError> {
        let count=self.reach.scope().edges.0.len(); if count>4096 { return Err(invalid()); }
        let mut text=Text { bytes:&mut self.bytes, len:0 };
        match self.phase {
            Phase::Header => { write!(text,"{{\"version\":1,\"edges\":[").map_err(|_|invalid())?; self.phase=Phase::Edge; }
            Phase::Edge if self.edge == count => { write!(text,"]}}").map_err(|_|invalid())?; self.phase=Phase::Ready; }
            _ => {
                let (id,())=self.reach.scope().edges.0.ranked(self.edge).ok_or_else(invalid)?;
                let body=kernel.tessellation_body(); let edge=body.edges.get(*id).ok_or_else(invalid)?; let curve=body.curves3.get(edge.curve).ok_or_else(invalid)?;
                let (a,b)=edge.range; if !a.is_finite() || !b.is_finite() || a==b { return Err(invalid()); }
                let comma=if self.edge==0 {""} else {","};
                match (&self.phase,curve) {
                    (Phase::Edge,Curve3::Line { origin, dir }) => {
                        if ![origin.x,origin.y,origin.z,dir.x,dir.y,dir.z].iter().all(|v|v.is_finite()) || (dir.x==0.0 && dir.y==0.0 && dir.z==0.0) { return Err(invalid()); }
                        write!(text,"{comma}{{\"id\":\"{}\",\"curve\":{{\"kind\":\"line\",\"origin\":[{:e},{:e},{:e}],\"direction\":[{:e},{:e},{:e}],\"range\":[{:e},{:e}]}}}}",edge.label.0,origin.x,origin.y,origin.z,dir.x,dir.y,dir.z,a,b).map_err(|_|invalid())?; self.edge+=1;
                    }
                    (Phase::Edge,Curve3::Circle { frame, radius }) | (Phase::Edge,Curve3::Ellipse { frame, major_radius: radius, .. }) => {
                        let minor=match curve { Curve3::Circle { radius,.. }=>*radius,Curve3::Ellipse {minor_radius,..}=>*minor_radius,_=>unreachable!() };
                        let x=frame.x * *radius; let y=frame.y * minor; let c=frame.origin;
                        let cross=[x.y*y.z-x.z*y.y,x.z*y.x-x.x*y.z,x.x*y.y-x.y*y.x];
                        if ![c.x,c.y,c.z,x.x,x.y,x.z,y.x,y.y,y.z].iter().all(|v|v.is_finite()) || !cross.iter().any(|v|v.is_finite() && *v!=0.0) || *radius<=0.0 || minor<=0.0 { return Err(invalid()); }
                        write!(text,"{comma}{{\"id\":\"{}\",\"curve\":{{\"kind\":\"ellipse\",\"center\":[{:e},{:e},{:e}],\"majorAxis\":[{:e},{:e},{:e}],\"minorAxis\":[{:e},{:e},{:e}],\"range\":[{:e},{:e}]}}}}",edge.label.0,c.x,c.y,c.z,x.x,x.y,x.z,y.x,y.y,y.z,a,b).map_err(|_|invalid())?; self.edge+=1;
                    }
                    (Phase::Edge,Curve3::Nurbs { knots,controls,weights }) => {
                        let n=controls.len(); if n<2 || n>1024 || knots.degree==0 || knots.degree>16 || knots.degree>=n || weights.len()!=n || knots.knots.len()!=n+knots.degree+1 || knots.knots[knots.degree]>=knots.knots[n] { return Err(invalid()); }
                        if a.min(b)<knots.knots[knots.degree] || a.max(b)>knots.knots[n] { return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "certified BRep NURBS trim outside its knot domain is unsupported")); }
                        write!(text,"{comma}{{\"id\":\"{}\",\"curve\":{{\"kind\":\"nurbs\",\"degree\":{},\"range\":[{:e},{:e}],\"controlPoints\":[",edge.label.0,knots.degree,a,b).map_err(|_|invalid())?; self.item=0; self.phase=Phase::Controls;
                    }
                    (Phase::Controls,Curve3::Nurbs { controls,.. }) => {
                        if self.item==controls.len() { write!(text,"],\"weights\":[").map_err(|_|invalid())?; self.item=0; self.phase=Phase::Weights; }
                        else { let p=controls[self.item]; if ![p.x,p.y,p.z].iter().all(|v|v.is_finite()) { return Err(invalid()); } write!(text,"{}[{:e},{:e},{:e}]",if self.item==0 {""} else {","},p.x,p.y,p.z).map_err(|_|invalid())?; self.item+=1; }
                    }
                    (Phase::Weights,Curve3::Nurbs { weights,.. }) => {
                        if self.item==weights.len() { write!(text,"],\"knots\":[").map_err(|_|invalid())?; self.item=0; self.phase=Phase::Knots; }
                        else { let w=weights[self.item]; if !w.is_finite() || w<=0.0 { return Err(invalid()); } write!(text,"{}{:e}",if self.item==0 {""} else {","},w).map_err(|_|invalid())?; self.item+=1; }
                    }
                    (Phase::Knots,Curve3::Nurbs { knots,.. }) => {
                        if self.item==knots.knots.len() { self.phase=Phase::End; }
                        else { let k=knots.knots[self.item]; if !k.is_finite() || (self.item>0 && knots.knots[self.item-1]>k) { return Err(invalid()); } write!(text,"{}{:e}",if self.item==0 {""} else {","},k).map_err(|_|invalid())?; self.item+=1; }
                    }
                    (Phase::End,Curve3::Nurbs { .. }) => { write!(text,"]}}}}").map_err(|_|invalid())?; self.edge+=1; self.phase=Phase::Edge; }
                    _ => return Err(invalid()),
                }
            }
        }
        self.len=text.len;
        Ok(RetainedCloneProgress { copied_items:1,copied_bytes:self.len + 4 * std::mem::size_of::<usize>() + 1,..Default::default() })
    }
}

#[cfg(test)]
#[path = "../🧪️tests/🔬️certified-payload/🦀️.rs"]
mod tests;
