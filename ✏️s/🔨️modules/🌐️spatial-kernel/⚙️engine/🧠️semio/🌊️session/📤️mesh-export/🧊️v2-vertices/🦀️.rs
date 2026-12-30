//! 🧱️ Funded streaming of a private native v2 document pending semantic admission.
use std::fmt::Write;
use super::v2_reach::V2Reach;
use semio_framework_3d_brep_representation::topology::EntityRef;
use semio_framework_3d_brep_engine::Brep;
use semio_framework_mesh_engine::HistoryFoldSet;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;

#[derive(Clone,Copy)]
enum Phase { Labels, Header, Vertices, Curves, Trims, Surfaces, EdgeBegin, EdgeScan, EdgeRecord, LoopOpen, LoopBegin, LoopScan, LoopRecord, LoopClose, FaceBegin, FaceScan, FaceRecord, FaceInnerRecord, FaceEnd, ShellOpen, ShellBegin, ShellScan, ShellRecord, ShellEnd, SolidBegin, SolidScan, SolidRecord, SolidInnerRecord, SolidEnd, End, Ready }
semio_framework_value::artifact_retire_leaf!(Phase);

/// 🧱️ Retains one native source while streaming a bounded, unadmitted private document.
pub(super) struct V2Vertices {reach:V2Reach,phase:Phase,index:usize,bytes:[u8;512],len:usize,at:usize,emitted:usize,slot:usize,ranks:[usize;3],current:Option<EntityRef>,members:usize,total_members:usize,total_inners:usize,total_shell_faces:usize,total_solid_inners:usize,labels:HistoryFoldSet<u64>}
semio_framework_value::artifact_retire_struct!(V2Vertices {reach,phase,index,bytes,len,at,emitted,slot,ranks,current,members,total_members,total_inners,total_shell_faces,total_solid_inners,labels});

struct Text<'a> {bytes:&'a mut [u8],len:usize}
impl Write for Text<'_> {
    fn write_str(&mut self,s:&str)->std::fmt::Result {
        let end=self.len.checked_add(s.len()).ok_or(std::fmt::Error)?;
        self.bytes.get_mut(self.len..end).ok_or(std::fmt::Error)?.copy_from_slice(s.as_bytes()); self.len=end; Ok(())
    }
}
fn label_pair_valid(a:u64,b:u64,same:bool)->bool {a!=u64::MAX && b!=u64::MAX && (same || a!=b)}
fn invalid()->ValueError {ValueError::literal(ValueRefusalKind::UnsupportedOwner,"v2 prefix contains unsupported values or exceeds bounds")}

impl V2Vertices {
    pub(super) fn plan(kernel:&Brep,handle:&str)->Result<Self,ValueError> {
        Ok(Self {reach:V2Reach::plan(kernel,handle)?,phase:Phase::Labels,index:0,bytes:[0;512],len:0,at:0,emitted:0,slot:0,ranks:[0;3],current:None,members:0,total_members:0,total_inners:0,total_shell_faces:0,total_solid_inners:0,labels:HistoryFoldSet::new()})
    }
    pub(super) fn ready(&self)->bool {matches!(self.phase,Phase::Ready) && self.at==self.len}
    pub(super) fn demand(&self,kernel:&Brep,handle:&str,copy:usize)->Result<RetirementDemand,ValueError> {
        if !self.reach.reached() {return self.reach.demand(kernel,handle,copy)}
        let count=self.reach.vertex_count(kernel,handle)?;
        let mut depth=kernel.certified_solid_depth(handle)?.max(1);
        if self.at==self.len && matches!(self.phase,Phase::Vertices) && self.index<count {depth=depth.max(self.reach.vertex_demand(kernel,handle,self.index)?);}
        if self.at==self.len && matches!(self.phase,Phase::Curves) && self.index<self.reach.curve3_count(kernel,handle)? {depth=depth.max(self.reach.curve3_demand(kernel,handle,self.index)?);}
        if self.at==self.len && matches!(self.phase,Phase::Trims) && self.index<self.reach.curve2_count(kernel,handle)? {depth=depth.max(self.reach.curve2_demand(kernel,handle,self.index)?);}
        if self.at==self.len && matches!(self.phase,Phase::Surfaces) && self.index<self.reach.surface_count(kernel,handle)? {depth=depth.max(self.reach.surface_demand(kernel,handle,self.index)?);}
        if self.at==self.len && matches!(self.phase,Phase::EdgeBegin | Phase::EdgeRecord) && self.index<self.reach.edge_count(kernel,handle)? {depth=depth.max(self.reach.edge_demand(kernel,handle,self.index)?);}
        if self.at==self.len && matches!(self.phase,Phase::EdgeScan) {depth=depth.max(self.reach.demand(kernel,handle,copy)?.depth);}
        if self.at==self.len && matches!(self.phase,Phase::LoopOpen | Phase::LoopBegin | Phase::LoopRecord | Phase::LoopClose) && self.index<self.reach.ring_count(kernel,handle)? {depth=depth.max(self.reach.ring_demand(kernel,handle,self.index,self.current)?);}
        if self.at==self.len && matches!(self.phase,Phase::FaceBegin | Phase::FaceRecord | Phase::FaceInnerRecord | Phase::FaceEnd) && self.index<self.reach.face_count(kernel,handle)? {depth=depth.max(self.reach.face_demand(kernel,handle,self.index)?);}
        if self.at==self.len && matches!(self.phase,Phase::LoopScan | Phase::FaceScan) {depth=depth.max(self.reach.demand(kernel,handle,copy)?.depth);}
        if self.at==self.len && matches!(self.phase,Phase::ShellOpen | Phase::ShellBegin | Phase::ShellRecord | Phase::ShellEnd) && self.index<self.reach.shell_count(kernel,handle)? {depth=depth.max(self.reach.shell_demand(kernel,handle,self.index)?);}
        if self.at==self.len && matches!(self.phase,Phase::SolidBegin | Phase::SolidRecord | Phase::SolidInnerRecord | Phase::SolidEnd) && self.index<self.reach.solid_count(kernel,handle)? {depth=depth.max(self.reach.solid_demand(kernel,handle,self.index)?);}
        if self.at==self.len && matches!(self.phase,Phase::ShellScan | Phase::SolidScan) {depth=depth.max(self.reach.demand(kernel,handle,copy)?.depth);}
        let mut quote=RetirementDemand {copy_bytes:512+12*std::mem::size_of::<usize>()+std::mem::size_of::<EntityRef>(),depth,..Default::default()};
        if self.at==self.len && matches!(self.phase,Phase::Labels) && self.index<self.reach.label_count(kernel,handle)? {
            let label=self.reach.label(kernel,handle,self.index)?;
            quote.depth=quote.depth.max(self.reach.label_demand(kernel,handle,self.index)?).max(self.labels.next_contains_depth_demand(&label)?);
            if label!=u64::MAX && !self.labels.contains(&label) {
                quote.depth=quote.depth.max(self.labels.next_insert_depth_demand(&label)?);
                quote.copy_bytes=quote.copy_bytes.max(self.labels.next_insert_copy_byte_demand(&label)?.saturating_add(std::mem::size_of::<usize>()));
                quote.capacity_bytes=self.labels.next_insert_capacity_byte_demand(&label,copy)?;
                quote.release_bytes=self.labels.next_insert_release_byte_demand(&label)?;
            }
        }
        Ok(quote)
    }
    pub(super) fn step(&mut self,kernel:&Brep,handle:&str,output:&mut [u8],effect:&mut RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),ValueError> {
        let grant=effect.grant(); let demand=self.demand(kernel,handle,grant.maximum_copy_bytes)?;
        if grant.maximum_items==0 || !retained_clone_grant_admits(grant,demand) {return Ok((false,Default::default()))}
        if !self.reach.reached() {return self.reach.step(kernel,handle,effect).map(|p|(false,p))}
        if self.ready() {return Ok((false,Default::default()))}
        if matches!(self.phase,Phase::Labels) {
            let count=self.reach.label_count(kernel,handle)?;
            if self.index==count {
                if !effect.performed(1)? {return Ok((false,Default::default()))}
                self.index=0; self.slot=0; self.phase=Phase::Header;
                return Ok((false,RetainedCloneProgress {copied_items:1,copied_bytes:2*std::mem::size_of::<usize>()+1,..Default::default()}))
            }
            let label=self.reach.label(kernel,handle,self.index)?;
            if !label_pair_valid(label,label,true) || self.labels.contains(&label) {return Err(invalid())}
            if !effect.performed(1)? {return Ok((false,Default::default()))}
            if self.labels.next_insert_capacity_byte_demand(&label,grant.maximum_copy_bytes)?!=0 {
                let receipt=self.labels.reserve_insert_step(&label,grant).map_err(|(error,progress)|error.with_retained_progress(progress))?;
                return Ok((false,receipt))
            }
            let (inserted,mut receipt)=self.labels.insert_reserved(label,grant).map_err(|(error,_)|error)?;
            if !inserted {return Err(invalid().with_retained_progress(receipt))}
            self.index+=1; receipt.copied_bytes+=std::mem::size_of::<usize>();
            return Ok((false,receipt))
        }
        if self.at==self.len && matches!(self.phase,Phase::EdgeBegin) && self.index<self.reach.edge_count(kernel,handle)? {
            use semio_framework_3d_brep_representation::topology::EntityRef;
            let edge=self.reach.edge(kernel,handle,self.index)?;
            let target=match self.slot {0=>EntityRef::Curve3(edge.curve),1=>EntityRef::Vertex(edge.v0),2=>EntityRef::Vertex(edge.v1),_=>return Err(invalid())};
            let mut receipt=self.reach.begin(kernel,handle,target,effect)?;
            if receipt.copied_items>0 {self.phase=Phase::EdgeScan; receipt.copied_bytes+=1;}
            return Ok((false,receipt))
        }
        if self.at==self.len && matches!(self.phase,Phase::EdgeScan) {
            if let Some(answer)=self.reach.answer(kernel,handle)? {
                let rank=answer.ok_or_else(invalid)?;
                if !effect.performed(1)? {return Ok((false,Default::default()))}
                self.ranks[self.slot]=rank; self.slot+=1; self.phase=if self.slot==3 {Phase::EdgeRecord}else{Phase::EdgeBegin};
                return Ok((false,RetainedCloneProgress {copied_items:1,copied_bytes:2*std::mem::size_of::<usize>()+1,..Default::default()}))
            }
            return self.reach.step(kernel,handle,effect).map(|p|(false,p))
        }
        if self.at==self.len && matches!(self.phase,Phase::LoopBegin) {
            let current=self.current.ok_or_else(invalid)?; let co=self.reach.coedge(kernel,handle,current)?;
            let (ring,_)=self.reach.ring(kernel,handle,self.index)?;
            if co.loop_id!=ring {return Err(invalid())}
            let target=match self.slot {0=>EntityRef::Edge(co.edge),1=>EntityRef::Curve2(co.pcurve.ok_or_else(invalid)?),_=>return Err(invalid())};
            let mut receipt=self.reach.begin(kernel,handle,target,effect)?;
            if receipt.copied_items>0 {self.phase=Phase::LoopScan; receipt.copied_bytes+=1;}
            return Ok((false,receipt))
        }
        if self.at==self.len && matches!(self.phase,Phase::FaceBegin) && self.index<self.reach.face_count(kernel,handle)? {
            let face=self.reach.face(kernel,handle,self.index)?;
            if self.slot==0 && (face.inners.len()>4096 || self.total_inners.checked_add(face.inners.len()).filter(|n|*n<=4096).is_none()) {return Err(invalid())}
            let target=match self.slot {0=>EntityRef::Surface(face.surface),1=>EntityRef::Loop(face.outer.ok_or_else(invalid)?),n if n-2<face.inners.len()=>EntityRef::Loop(face.inners[n-2]),_=>{if !effect.performed(1)? {return Ok((false,Default::default()))} self.phase=Phase::FaceEnd; return Ok((false,RetainedCloneProgress {copied_items:1,copied_bytes:1,..Default::default()}))}};
            let mut receipt=self.reach.begin(kernel,handle,target,effect)?;
            if receipt.copied_items>0 {self.phase=Phase::FaceScan; receipt.copied_bytes+=1;}
            return Ok((false,receipt))
        }
        if self.at==self.len && matches!(self.phase,Phase::LoopScan | Phase::FaceScan) {
            if let Some(answer)=self.reach.answer(kernel,handle)? {
                let rank=answer.ok_or_else(invalid)?;
                if !effect.performed(1)? {return Ok((false,Default::default()))}
                let is_loop=matches!(self.phase,Phase::LoopScan);
                self.ranks[self.slot.min(2)]=rank; self.slot+=1;
                self.phase=if is_loop {if self.slot==2 {Phase::LoopRecord}else{Phase::LoopBegin}} else if self.slot==2 {Phase::FaceRecord} else if self.slot>2 {Phase::FaceInnerRecord} else {Phase::FaceBegin};
                return Ok((false,RetainedCloneProgress {copied_items:1,copied_bytes:2*std::mem::size_of::<usize>()+1,..Default::default()}))
            }
            return self.reach.step(kernel,handle,effect).map(|p|(false,p))
        }
        if self.at==self.len && matches!(self.phase,Phase::ShellBegin) {
            let (_,shell)=self.reach.shell(kernel,handle,self.index)?;
            if self.slot>=shell.faces.len() {
                if !effect.performed(1)? {return Ok((false,Default::default()))}
                self.phase=Phase::ShellEnd; return Ok((false,RetainedCloneProgress {copied_items:1,copied_bytes:1,..Default::default()}))
            }
            let mut receipt=self.reach.begin(kernel,handle,EntityRef::Face(shell.faces[self.slot]),effect)?;
            if receipt.copied_items>0 {self.phase=Phase::ShellScan; receipt.copied_bytes+=1;}
            return Ok((false,receipt))
        }
        if self.at==self.len && matches!(self.phase,Phase::SolidBegin) && self.index<self.reach.solid_count(kernel,handle)? {
            let solid=self.reach.solid(kernel,handle,self.index)?;
            if self.slot==0 && (solid.inners.len()>4096 || self.total_solid_inners.checked_add(solid.inners.len()).filter(|n|*n<=4096).is_none()) {return Err(invalid())}
            let target=if self.slot==0 {EntityRef::Shell(solid.outer)} else if self.slot-1<solid.inners.len() {EntityRef::Shell(solid.inners[self.slot-1])} else {
                if !effect.performed(1)? {return Ok((false,Default::default()))}
                self.phase=Phase::SolidEnd; return Ok((false,RetainedCloneProgress {copied_items:1,copied_bytes:1,..Default::default()}))
            };
            let mut receipt=self.reach.begin(kernel,handle,target,effect)?;
            if receipt.copied_items>0 {self.phase=Phase::SolidScan; receipt.copied_bytes+=1;}
            return Ok((false,receipt))
        }
        if self.at==self.len && matches!(self.phase,Phase::ShellScan | Phase::SolidScan) {
            if let Some(answer)=self.reach.answer(kernel,handle)? {
                let rank=answer.ok_or_else(invalid)?;
                if !effect.performed(1)? {return Ok((false,Default::default()))}
                let shell=matches!(self.phase,Phase::ShellScan);
                self.ranks[if shell || self.slot==0 {0}else{1}]=rank; self.slot+=1;
                self.phase=if shell {Phase::ShellRecord}else if self.slot==1 {Phase::SolidRecord}else{Phase::SolidInnerRecord};
                return Ok((false,RetainedCloneProgress {copied_items:1,copied_bytes:2*std::mem::size_of::<usize>()+1,..Default::default()}))
            }
            return self.reach.step(kernel,handle,effect).map(|p|(false,p))
        }
        if self.at<self.len {
            if output.is_empty() || !effect.performed(1)? {return Ok((false,Default::default()))}
            if self.emitted>=262144 {return Err(invalid())}
            output[0]=self.bytes[self.at]; self.at+=1; self.emitted+=1;
            return Ok((true,RetainedCloneProgress {copied_items:1,copied_bytes:1+2*std::mem::size_of::<usize>(),..Default::default()}))
        }
        if !effect.performed(1)? {return Ok((false,Default::default()))}
        let count=self.reach.vertex_count(kernel,handle)?;
        let mut text=Text {bytes:&mut self.bytes,len:0};
        match self.phase {
            Phase::Labels=>return Err(invalid()),
            Phase::Header=>{write!(text,"{{\"format\":\"SEMIO_brep\",\"version\":2,\"vertices\":[").map_err(|_|invalid())?; self.phase=Phase::Vertices;}
            Phase::Vertices if self.index<count=>{
                let (p,tol,label)=self.reach.vertex(kernel,handle,self.index)?;
                if !p.iter().all(|v|v.is_finite()) || !tol.is_finite() || tol<0.0 {return Err(invalid())}
                write!(text,"{}{{\"position\":[{:e},{:e},{:e}],\"tolerance\":{:e},\"label\":\"{}\"}}",if self.index==0 {""}else{","},p[0],p[1],p[2],tol,label).map_err(|_|invalid())?;
                self.index+=1;
            }
            Phase::Vertices=>{write!(text,"],\"curves3\":[").map_err(|_|invalid())?; self.index=0; self.phase=Phase::Curves;}
            Phase::Curves if self.index<self.reach.curve3_count(kernel,handle)?=>{
                use semio_framework_3d_brep_representation::curve::Curve3;
                let comma=if self.index==0 {""}else{","};
                match self.reach.curve3(kernel,handle,self.index)? {
                    Curve3::Line {origin,dir}=>{
                        let values=[origin.x,origin.y,origin.z,dir.x,dir.y,dir.z];
                        if !values.iter().all(|v|v.is_finite()) {return Err(invalid())}
                        write!(text,"{}{{\"kind\":\"line\",\"origin\":[{:e},{:e},{:e}],\"direction\":[{:e},{:e},{:e}]}}",comma,values[0],values[1],values[2],values[3],values[4],values[5]).map_err(|_|invalid())?;
                    }
                    Curve3::Circle {frame,radius}=>{
                        let values=[frame.origin.x,frame.origin.y,frame.origin.z,frame.x.x,frame.x.y,frame.x.z,frame.y.x,frame.y.y,frame.y.z,frame.z.x,frame.z.y,frame.z.z,*radius];
                        if !values.iter().all(|v|v.is_finite()) || *radius<=0.0 {return Err(invalid())}
                        write!(text,"{}{{\"kind\":\"circle\",\"frame\":{{\"origin\":[{:e},{:e},{:e}],\"x\":[{:e},{:e},{:e}],\"y\":[{:e},{:e},{:e}],\"z\":[{:e},{:e},{:e}]}},\"radius\":{:e}}}",comma,values[0],values[1],values[2],values[3],values[4],values[5],values[6],values[7],values[8],values[9],values[10],values[11],values[12]).map_err(|_|invalid())?;
                    }
                    _=>return Err(invalid()),
                }
                self.index+=1;
            }
            Phase::Curves=>{write!(text,"],\"curves2\":[").map_err(|_|invalid())?; self.index=0; self.phase=Phase::Trims;}
            Phase::Trims if self.index<self.reach.curve2_count(kernel,handle)?=>{
                use semio_framework_3d_brep_representation::curve::Curve2;
                let comma=if self.index==0 {""}else{","};
                match self.reach.curve2(kernel,handle,self.index)? {
                    Curve2::Line {origin,dir}=>{
                        let values=[origin.x,origin.y,dir.x,dir.y];
                        if !values.iter().all(|v|v.is_finite()) {return Err(invalid())}
                        write!(text,"{}{{\"kind\":\"line\",\"origin\":[{:e},{:e}],\"direction\":[{:e},{:e}]}}",comma,values[0],values[1],values[2],values[3]).map_err(|_|invalid())?;
                    }
                    Curve2::Circle {center,radius}=>{
                        let values=[center.x,center.y,*radius];
                        if !values.iter().all(|v|v.is_finite()) || *radius<=0.0 {return Err(invalid())}
                        write!(text,"{}{{\"kind\":\"circle\",\"center\":[{:e},{:e}],\"radius\":{:e}}}",comma,values[0],values[1],values[2]).map_err(|_|invalid())?;
                    }
                    _=>return Err(invalid()),
                }
                self.index+=1;
            }
            Phase::Trims=>{write!(text,"],\"surfaces\":[").map_err(|_|invalid())?; self.index=0; self.phase=Phase::Surfaces;}
            Phase::Surfaces if self.index<self.reach.surface_count(kernel,handle)?=>{
                use semio_framework_3d_brep_representation::surface::Surface;
                let surface=self.reach.surface(kernel,handle,self.index)?;
                let (kind,frame)=match surface {
                    Surface::Plane {frame}=>("plane",frame),
                    Surface::Cylinder {frame,..}=>("cylinder",frame),
                    Surface::Cone {frame,..}=>("cone",frame),
                    Surface::Sphere {frame,..}=>("sphere",frame),
                    Surface::Torus {frame,..}=>("torus",frame),
                    _=>return Err(invalid()),
                };
                let v=[frame.origin.x,frame.origin.y,frame.origin.z,frame.x.x,frame.x.y,frame.x.z,frame.y.x,frame.y.y,frame.y.z,frame.z.x,frame.z.y,frame.z.z];
                if !v.iter().all(|n|n.is_finite()) {return Err(invalid())}
                let dot=|a:usize,b:usize| v[a]*v[b]+v[a+1]*v[b+1]+v[a+2]*v[b+2];
                let cross=[v[4]*v[8]-v[5]*v[7],v[5]*v[6]-v[3]*v[8],v[3]*v[7]-v[4]*v[6]];
                if [dot(3,3)-1.0,dot(6,6)-1.0,dot(9,9)-1.0,dot(3,6),dot(3,9),dot(6,9),cross[0]*v[9]+cross[1]*v[10]+cross[2]*v[11]-1.0].iter().any(|n|!n.is_finite() || n.abs()>1e-10) {return Err(invalid())}
                write!(text,"{}{{\"kind\":\"{}\",\"frame\":{{\"origin\":[{:e},{:e},{:e}],\"x\":[{:e},{:e},{:e}],\"y\":[{:e},{:e},{:e}],\"z\":[{:e},{:e},{:e}]}}",if self.index==0 {""}else{","},kind,v[0],v[1],v[2],v[3],v[4],v[5],v[6],v[7],v[8],v[9],v[10],v[11]).map_err(|_|invalid())?;
                match surface {
                    Surface::Plane {..}=>(),
                    Surface::Cylinder {radius,..} | Surface::Sphere {radius,..}=>{
                        if !radius.is_finite() || *radius<=0.0 {return Err(invalid())}
                        write!(text,",\"radius\":{:e}",radius).map_err(|_|invalid())?;
                    }
                    Surface::Cone {half_angle,..}=>{
                        if !half_angle.is_finite() || *half_angle<=0.0 || *half_angle>=std::f64::consts::FRAC_PI_2 {return Err(invalid())}
                        write!(text,",\"halfAngle\":{:e}",half_angle).map_err(|_|invalid())?;
                    }
                    Surface::Torus {major_radius,minor_radius,..}=>{
                        if !major_radius.is_finite() || !minor_radius.is_finite() || *minor_radius<=0.0 || major_radius<=minor_radius {return Err(invalid())}
                        write!(text,",\"majorRadius\":{:e},\"minorRadius\":{:e}",major_radius,minor_radius).map_err(|_|invalid())?;
                    }
                    _=>return Err(invalid()),
                }
                write!(text,"}}").map_err(|_|invalid())?; self.index+=1;
            }
            Phase::Surfaces=>{write!(text,"],\"edges\":[").map_err(|_|invalid())?; self.index=0; self.slot=0; self.phase=Phase::EdgeBegin;}
            Phase::EdgeBegin=>{write!(text,"],\"loops\":[").map_err(|_|invalid())?; self.index=0; self.current=None; self.phase=Phase::LoopOpen;}
            Phase::EdgeRecord=>{
                use semio_framework_3d_brep_representation::curve::Curve3;
                let edge=self.reach.edge(kernel,handle,self.index)?;
                if !edge.range.0.is_finite() || !edge.range.1.is_finite() || edge.range.0==edge.range.1 || !edge.tol.0.is_finite() || edge.tol.0<0.0 {return Err(invalid())}
                let body=kernel.tessellation_body(); let curve=body.curves3.get(edge.curve).ok_or_else(invalid)?;
                let collapsed=match curve {
                    Curve3::Line {dir,..} if dir.x==0.0 && dir.y==0.0 && dir.z==0.0=>{
                        let primitive=kernel.live_solid_primitive(handle).ok_or_else(invalid)?;
                        if !matches!(primitive,semio_framework_3d_brep_engine::SolidPrimitive::Sphere {..}) || !self.reach.sphere_shape(kernel,handle)? || edge.v0!=edge.v1 {return Err(invalid())}
                        let vertex=body.vertices.get(edge.v0).ok_or_else(invalid)?;
                        if !(1..=2).any(|i| {let recipe=primitive.edge(i); recipe.curve==*curve && recipe.range==edge.range && primitive.vertex(i-1)==vertex.position}) {return Err(invalid())}
                        true
                    }
                    Curve3::Line {..} | Curve3::Circle {..}=>false,
                    _=>return Err(invalid()),
                };
                write!(text,"{}{{{}\"curve\":{},\"range\":[{:e},{:e}],\"start\":{},\"end\":{},\"tolerance\":{:e},\"label\":\"{}\"}}",if self.index==0 {""}else{","},if collapsed {"\"kind\":\"collapsed\","}else{""},self.ranks[0],edge.range.0,edge.range.1,self.ranks[1],self.ranks[2],edge.tol.0,edge.label.0).map_err(|_|invalid())?;
                self.index+=1; self.slot=0; self.phase=Phase::EdgeBegin;
            }
            Phase::LoopOpen if self.index<self.reach.ring_count(kernel,handle)?=>{
                let (_,ring)=self.reach.ring(kernel,handle,self.index)?;
                write!(text,"{}{{\"coedges\":[",if self.index==0 {""}else{","}).map_err(|_|invalid())?;
                self.current=Some(EntityRef::Coedge(ring.first)); self.members=0; self.slot=0; self.phase=Phase::LoopBegin;
            }
            Phase::LoopOpen=>{write!(text,"],\"faces\":[").map_err(|_|invalid())?; self.index=0; self.slot=0; self.current=None; self.phase=Phase::FaceBegin;}
            Phase::LoopRecord=>{
                let current=self.current.ok_or_else(invalid)?; let co=self.reach.coedge(kernel,handle,current)?; let (id,ring)=self.reach.ring(kernel,handle,self.index)?;
                if co.loop_id!=id || !co.prange.0.is_finite() || !co.prange.1.is_finite() || co.prange.0==co.prange.1 || self.total_members>=4096 {return Err(invalid())}
                write!(text,"{}{{\"edge\":{},\"forward\":{},\"pcurve\":{},\"range\":[{:e},{:e}]}}",if self.members==0 {""}else{","},self.ranks[0],co.forward,self.ranks[1],co.prange.0,co.prange.1).map_err(|_|invalid())?;
                self.members+=1; self.total_members+=1; self.slot=0;
                self.phase=if co.next==ring.first {Phase::LoopClose}else{Phase::LoopBegin}; self.current=Some(EntityRef::Coedge(co.next));
            }
            Phase::LoopClose=>{write!(text,"]}}").map_err(|_|invalid())?; self.current=None; self.index+=1; self.phase=Phase::LoopOpen;}
            Phase::FaceBegin=>{write!(text,"],\"shells\":[").map_err(|_|invalid())?; self.index=0; self.slot=0; self.phase=Phase::ShellOpen;}
            Phase::FaceRecord=>{
                let face=self.reach.face(kernel,handle,self.index)?;
                if !face.tol.0.is_finite() || face.tol.0<0.0 {return Err(invalid())}
                self.total_inners+=face.inners.len();
                write!(text,"{}{{\"surface\":{},\"outer\":{},\"inners\":[",if self.index==0 {""}else{","},self.ranks[0],self.ranks[1]).map_err(|_|invalid())?; self.phase=Phase::FaceBegin;
            }
            Phase::FaceInnerRecord=>{write!(text,"{}{}",if self.slot==3 {""}else{","},self.ranks[2]).map_err(|_|invalid())?; self.phase=Phase::FaceBegin;}
            Phase::FaceEnd=>{
                let face=self.reach.face(kernel,handle,self.index)?;
                write!(text,"],\"flipped\":{},\"tolerance\":{:e},\"label\":\"{}\"}}",face.flipped,face.tol.0,face.label.0).map_err(|_|invalid())?;
                self.index+=1; self.slot=0; self.phase=Phase::FaceBegin;
            }
            Phase::ShellOpen if self.index<self.reach.shell_count(kernel,handle)?=>{
                let (_,shell)=self.reach.shell(kernel,handle,self.index)?;
                if shell.faces.is_empty() || shell.faces.len()>4096 || self.total_shell_faces.checked_add(shell.faces.len()).filter(|n|*n<=4096).is_none() {return Err(invalid())}
                self.total_shell_faces+=shell.faces.len();
                write!(text,"{}{{\"faces\":[",if self.index==0 {""}else{","}).map_err(|_|invalid())?; self.slot=0; self.phase=Phase::ShellBegin;
            }
            Phase::ShellOpen=>{write!(text,"],\"solids\":[").map_err(|_|invalid())?; self.index=0; self.slot=0; self.phase=Phase::SolidBegin;}
            Phase::ShellRecord=>{write!(text,"{}{}",if self.slot==1 {""}else{","},self.ranks[0]).map_err(|_|invalid())?; self.phase=Phase::ShellBegin;}
            Phase::ShellEnd=>{
                let (_,shell)=self.reach.shell(kernel,handle,self.index)?;
                write!(text,"],\"label\":\"{}\"}}",shell.label.0).map_err(|_|invalid())?; self.index+=1; self.phase=Phase::ShellOpen;
            }
            Phase::SolidBegin=>{self.phase=Phase::End;}
            Phase::SolidRecord=>{
                let solid=self.reach.solid(kernel,handle,self.index)?; self.total_solid_inners+=solid.inners.len();
                write!(text,"{}{{\"outer\":{},\"inners\":[",if self.index==0 {""}else{","},self.ranks[0]).map_err(|_|invalid())?; self.phase=Phase::SolidBegin;
            }
            Phase::SolidInnerRecord=>{write!(text,"{}{}",if self.slot==2 {""}else{","},self.ranks[1]).map_err(|_|invalid())?; self.phase=Phase::SolidBegin;}
            Phase::SolidEnd=>{
                let solid=self.reach.solid(kernel,handle,self.index)?;
                write!(text,"],\"label\":\"{}\"}}",solid.label.0).map_err(|_|invalid())?; self.index+=1; self.slot=0; self.phase=Phase::SolidBegin;
            }
            Phase::EdgeScan | Phase::LoopBegin | Phase::LoopScan | Phase::FaceScan | Phase::ShellBegin | Phase::ShellScan | Phase::SolidScan=>return Err(invalid()),
            Phase::End=>{write!(text,"]}}").map_err(|_|invalid())?; self.phase=Phase::Ready;}
            Phase::Ready=>return Ok((false,Default::default())),
        }
        self.len=text.len; self.at=0;
        Ok((false,RetainedCloneProgress {copied_items:1,copied_bytes:self.len+8*std::mem::size_of::<usize>()+std::mem::size_of::<EntityRef>()+1,..Default::default()}))
    }
}

#[cfg(test)]
#[path="tests.rs"]
mod tests;
