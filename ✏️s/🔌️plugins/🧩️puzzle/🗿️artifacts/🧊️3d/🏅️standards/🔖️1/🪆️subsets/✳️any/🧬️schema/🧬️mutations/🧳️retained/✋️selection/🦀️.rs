//! ✋️ Funded 3D selections: drag, rotate and scale solve their pose set and the attraction follow stepwise, one unit per turn, over scratch reserved exactly once, then emit their diff and inverse rows one id at a time.
use super::{Spec,Mode,Verdict,Inverse,Text,Ref,Msgs};
use protocol::RetainedDiagnosticSpec;
use semio_framework_diagnostic::Severity;
use super::rows::{objects,volumes,attractions,zero};
use super::index::{Sorter,Sorted,Probe};
use super::super::{Puzzle3dMutation as M,Puzzle3dSnapshot,Puzzle3dDiff,DragSelection,RotateSelection,ScaleSelection,MoveObject,RotateObject,ScaleObject,MoveTargetVolume,RotateTargetVolume,ScaleTargetVolume,ReplaceAttractionGeometry};
use semio_s_artifact_puzzle_3d_diff::{Puzzle3dObjectsDelta,Puzzle3dObjectModification,Puzzle3dObjectPatch,Puzzle3dTargetVolumesDelta,Puzzle3dTargetVolumeModification,Puzzle3dTargetVolumePatch,Puzzle3dAttractionsDelta,Puzzle3dAttractionModification,Puzzle3dAttractionPatch};
use semio_s_artifact_puzzle_3d_model::{Puzzle3dPose,Puzzle3dObject,Puzzle3dTargetVolume,PUZZLE3D_IDENTITY_QUATERNION,puzzle3d_attraction_child_pose,derive_attraction_params,quat_from_axis_angle,quat_mul,puzzle3d_scaled};
use semio_os_kernel::list_delta::RowPatch;
use std::collections::TryReserveError;
use std::mem::size_of;

pub(crate) const DIFF:u8=68;
pub(crate) const CLONE:u8=71;pub(crate) const TAKE:u8=72;pub(crate) const SETTLE:u8=73;
pub(crate) const IFIND:u8=80;pub(crate) const ICLONE:u8=81;pub(crate) const ITAKE:u8=82;pub(crate) const ISETTLE:u8=83;
pub(crate) const COLALLOC:u8=61;pub(crate) const SOLVE_FROM:u8=100;pub(crate) const SOLVE_TO:u8=119;
const INIT:u8=100;const SORTT:u8=101;const DUP:u8=102;const SORTO:u8=103;const SORTV:u8=104;const CLASSIFY:u8=105;const RESOLVE:u8=106;const COUNT:u8=107;const PREFIX:u8=108;const PLACE:u8=109;const BFS:u8=110;const REDERIVE:u8=111;const OMODS:u8=112;const VMODS:u8=113;const COLSCAN:u8=114;const COLFILL:u8=115;const COLSORT:u8=116;
const SURVIVOR:u8=0;pub(crate) const LOCKED:u8=1;pub(crate) const MISSING:u8=2;

/// 🧭️ What one selection leaf contributes to the shared solver: its targets, the pose it gives an object, the patch it gives a target volume and the setter that restores a volume.
pub(crate) struct SelLeaf{
    pub targets:fn(&M)->&[Text],
    pub identity:fn(&M)->bool,
    pub ok:fn(&M)->bool,
    pub bad:RetainedDiagnosticSpec,
    pub follow:bool,
    pub pose:fn(&M,&Puzzle3dObject)->Puzzle3dPose,
    pub volume:fn(&M,&Puzzle3dTargetVolume)->Puzzle3dTargetVolumePatch,
    pub volume_row:fn(Text,&Puzzle3dTargetVolume)->M,
}

/// ➡️ Where the solver goes after one unit: on to a phase, to a refusal, or to the no-op decision.
pub(crate) enum Next{Go(u8),Refuse(&'static str),Same}

/// 🧮️ The scratch of one selection solve: every vector is reserved once, then only filled within its capacity.
#[derive(Default)]
pub(crate) struct Sel{
    poses:Vec<Option<Puzzle3dPose>>,
    vsel:Vec<bool>,
    ends:Vec<Option<[usize;4]>>,
    placing:Vec<bool>,
    queue:Vec<usize>,
    omods:Vec<usize>,
    vmods:Vec<usize>,
    amods:Vec<(usize,Puzzle3dAttractionPatch)>,
    po:Vec<usize>,
    pv:Vec<usize>,
    pt:Vec<usize>,
    buffer:Vec<usize>,
    pos:Vec<usize>,
    order:Vec<usize>,
    tclass:Vec<u8>,
    sorter:Sorter,
    probe:Probe,
    probing:bool,
    survivors:usize,
    pub missing:usize,
    pub locked:usize,
    pub dup_at:usize,
    stage:u8,
    i:usize,
    j:usize,
    e:usize,
    cand:usize,
    ncol:usize,
    rs:u8,
    cola:Option<[usize;2]>,
    pcl:Vec<[usize;2]>,
    pc:Vec<usize>,
    pcb:Vec<usize>,
    tmp:[usize;2],
    head:usize,
    sub:u8,
    pub irows:usize,
    pub done:usize,
    pub item:(u8,usize),
    pub followers:usize,
}

fn ports<'a>(b:&'a Puzzle3dSnapshot,ends:[usize;4])->(&'a semio_s_artifact_puzzle_3d_model::Puzzle3dVortex,&'a semio_s_artifact_puzzle_3d_model::Puzzle3dVortex){(&b.objects[ends[0]].vortices[ends[1]],&b.objects[ends[2]].vortices[ends[3]])}
fn direction(v:&semio_s_artifact_puzzle_3d_model::Puzzle3dVortex)->[f64;3]{v.direction.unwrap_or([0.0,0.0,-1.0])}

impl Sel{
    fn sizes(l:&SelLeaf,m:&M,b:&Puzzle3dSnapshot)->[usize;4]{[b.objects.len(),b.target_volumes.len(),if l.follow{b.attractions.len()}else{0},(l.targets)(m).len()]}
    pub fn bytes(l:&SelLeaf,m:&M,b:&Puzzle3dSnapshot)->usize{
        let [no,nv,na,nt]=Self::sizes(l,m,b);
        no*size_of::<Option<Puzzle3dPose>>()+nv+na*size_of::<Option<[usize;4]>>()+na+(3*no+2*nv+nt)*size_of::<usize>()+no.max(nv).max(nt)*size_of::<usize>()+nt
            +if l.follow{(no+1+na)*size_of::<usize>()}else{0}+na*size_of::<(usize,Puzzle3dAttractionPatch)>()
    }
    pub fn alloc(&mut self,l:&SelLeaf,m:&M,b:&Puzzle3dSnapshot)->Result<usize,TryReserveError>{
        let [no,nv,na,nt]=Self::sizes(l,m,b);
        self.poses.try_reserve_exact(no)?;self.vsel.try_reserve_exact(nv)?;self.ends.try_reserve_exact(na)?;self.placing.try_reserve_exact(na)?;
        self.queue.try_reserve_exact(no)?;self.omods.try_reserve_exact(no)?;self.vmods.try_reserve_exact(nv)?;self.amods.try_reserve_exact(na)?;
        self.po.try_reserve_exact(no)?;self.pv.try_reserve_exact(nv)?;self.pt.try_reserve_exact(nt)?;self.buffer.try_reserve_exact(no.max(nv).max(nt))?;self.tclass.try_reserve_exact(nt)?;
        if l.follow{self.pos.try_reserve_exact(no+1)?;self.order.try_reserve_exact(na)?}
        Ok(self.held())
    }
    pub fn held(&self)->usize{
        self.poses.capacity()*size_of::<Option<Puzzle3dPose>>()+self.vsel.capacity()+self.ends.capacity()*size_of::<Option<[usize;4]>>()+self.placing.capacity()+self.tclass.capacity()
        +(self.queue.capacity()+self.omods.capacity()+self.vmods.capacity()+self.po.capacity()+self.pv.capacity()+self.pt.capacity()+self.buffer.capacity()+self.pos.capacity()+self.order.capacity())*size_of::<usize>()
        +self.amods.capacity()*size_of::<(usize,Puzzle3dAttractionPatch)>()+self.pcl.capacity()*size_of::<[usize;2]>()+(self.pc.capacity()+self.pcb.capacity())*size_of::<usize>()
    }
    pub fn solve(&mut self,phase:u8,l:&SelLeaf,m:&M,b:&Puzzle3dSnapshot)->Next{
        match phase{
            INIT=>self.init(l,m,b),SORTT=>self.sort_targets(m,l),DUP=>self.duplicates(m,l),SORTO=>self.sort_objects(b),SORTV=>self.sort_volumes(b),CLASSIFY=>self.classify(l,m,b),
            COLSCAN=>self.col_scan(b),COLFILL=>self.col_fill(b),COLSORT=>self.col_sort(b),RESOLVE=>self.resolve(b),COUNT=>self.count(b),PREFIX=>self.prefix(b),PLACE=>self.place(),BFS=>self.bfs(b),REDERIVE=>self.rederive(b),OMODS=>self.omods(b),_=>self.vmods(l,m,b),
        }
    }
    fn init(&mut self,l:&SelLeaf,m:&M,b:&Puzzle3dSnapshot)->Next{
        let [no,nv,na,_]=Self::sizes(l,m,b);
        let i=self.i;
        if i<no{self.poses.push(None)}
        if i<nv{self.vsel.push(false)}
        if i<na{self.ends.push(None);self.placing.push(false);self.order.push(0)}
        if l.follow&&i<=no{self.pos.push(0)}
        self.i+=1;
        if self.i>(no+1).max(nv).max(na){self.i=0;self.sorter.start((l.targets)(m).len());Next::Go(SORTT)}else{Next::Go(INIT)}
    }
    fn sort_targets(&mut self,m:&M,l:&SelLeaf)->Next{
        let targets=(l.targets)(m);
        if self.sorter.step(&mut self.pt,&mut self.buffer,|i|targets[i].as_str())==Sorted::Done{self.i=0;self.dup_at=usize::MAX;Next::Go(DUP)}else{Next::Go(SORTT)}
    }
    fn duplicates(&mut self,m:&M,l:&SelLeaf)->Next{
        let targets=(l.targets)(m);
        if self.i+1<targets.len(){
            let (a,c)=(self.pt[self.i],self.pt[self.i+1]);
            if targets[a]==targets[c]{self.dup_at=self.dup_at.min(c.max(a))}
            self.i+=1;
        }
        if self.i+1<targets.len(){return Next::Go(DUP)}
        if self.dup_at!=usize::MAX{return Next::Refuse("mutation.invariant")}
        self.i=0;
        Next::Go(SORTO)
    }
    fn sort_objects(&mut self,b:&Puzzle3dSnapshot)->Next{
        if self.i==0{self.sorter.start(b.objects.len());self.i=1}
        if self.sorter.step(&mut self.po,&mut self.buffer,|r|b.objects[r].id.as_str())==Sorted::Done{self.i=0;self.sorter.start(b.target_volumes.len());Next::Go(SORTV)}else{Next::Go(SORTO)}
    }
    fn sort_volumes(&mut self,b:&Puzzle3dSnapshot)->Next{
        if self.sorter.step(&mut self.pv,&mut self.buffer,|r|b.target_volumes[r].id.as_str())==Sorted::Done{self.i=0;self.stage=0;self.probing=false;Next::Go(CLASSIFY)}else{Next::Go(SORTV)}
    }
    fn classify(&mut self,l:&SelLeaf,m:&M,b:&Puzzle3dSnapshot)->Next{
        let targets=(l.targets)(m);
        if let Some(id)=targets.get(self.i){
            let id=id.as_str();
            if !self.probing{self.probe.start(if self.stage==0{b.objects.len()}else{b.target_volumes.len()});self.probing=true}
            let found=if self.stage==0{self.probe.step(&self.po,|r|b.objects[r].id.as_str(),&id)}else{self.probe.step(&self.pv,|r|b.target_volumes[r].id.as_str(),&id)};
            if let Some(found)=found{
                self.probing=false;
                match (self.stage,found){
                    (0,Some(j))=>{
                        let o=&b.objects[j];
                        if o.locked{self.locked+=1;self.tclass.push(LOCKED)}
                        else{self.survivors+=1;self.tclass.push(SURVIVOR);if !(l.identity)(m){self.poses[j]=Some((l.pose)(m,o));self.queue.push(j)}}
                        self.i+=1;
                    },
                    (0,None)=>self.stage=1,
                    (_,Some(k))=>{
                        if b.target_volumes[k].locked{self.locked+=1;self.tclass.push(LOCKED)}else{self.survivors+=1;self.tclass.push(SURVIVOR);self.vsel[k]=true}
                        self.i+=1;self.stage=0;
                    },
                    (_,None)=>{self.missing+=1;self.tclass.push(MISSING);self.i+=1;self.stage=0},
                }
            }
        }
        if self.i<targets.len(){return Next::Go(CLASSIFY)}
        self.i=0;self.j=0;
        if self.survivors==0{Next::Refuse("mutation.target-missing")}
        else if (l.identity)(m){Next::Same}
        else if l.follow&&!b.attractions.is_empty(){self.i=0;self.j=0;self.ncol=0;Next::Go(COLSCAN)}
        else{Next::Go(OMODS)}
    }
    pub fn col_bytes(&self)->usize{self.ncol*(size_of::<[usize;2]>()+2*size_of::<usize>())}
    pub fn alloc_cols(&mut self,objects:usize)->Result<usize,TryReserveError>{
        let before=self.held();
        self.pcl.try_reserve_exact(self.ncol)?;self.pc.try_reserve_exact(self.ncol)?;self.pcb.try_reserve_exact(self.ncol)?;
        self.i=objects;self.j=usize::MAX;
        Ok(self.held()-before)
    }
    pub fn col_start(&self)->u8{COLFILL}
    fn col_scan(&mut self,b:&Puzzle3dSnapshot)->Next{
        if self.i>=b.objects.len(){return Next::Go(COLALLOC)}
        let vortices=&b.objects[self.i].vortices;
        if self.j<vortices.len(){if vortices[self.j].id.contains(':'){self.ncol+=1}self.j+=1}else{self.i+=1;self.j=0}
        Next::Go(COLSCAN)
    }
    fn col_fill(&mut self,b:&Puzzle3dSnapshot)->Next{
        if self.i==0{self.sorter.start(self.ncol);return Next::Go(COLSORT)}
        let object=self.i-1;
        let vortices=&b.objects[object].vortices;
        if self.j==usize::MAX{self.j=vortices.len()}
        if self.j==0{self.i-=1;self.j=usize::MAX}else{self.j-=1;if vortices[self.j].id.contains(':'){self.pcl.push([object,self.j])}}
        Next::Go(COLFILL)
    }
    fn col_sort(&mut self,b:&Puzzle3dSnapshot)->Next{
        if self.sorter.step(&mut self.pc,&mut self.pcb,|r|b.objects[self.pcl[r][0]].vortices[self.pcl[r][1]].id.as_str())==Sorted::Done{self.i=0;self.e=0;self.rs=0;Next::Go(RESOLVE)}else{Next::Go(COLSORT)}
    }
    fn resolve(&mut self,b:&Puzzle3dSnapshot)->Next{
        let a=&b.attractions[self.i];
        let end=if self.e==0{a.attracting.as_str()}else{a.attracted.as_str()};
        let mut hit:Option<Option<[usize;2]>>=None;
        match self.rs{
            0=>{self.probe.start(self.ncol);self.rs=1},
            1=>if let Some(found)=self.probe.step(&self.pc,|r|b.objects[self.pcl[r][0]].vortices[self.pcl[r][1]].id.as_str(),&end){self.cola=found.map(|r|self.pcl[r]);self.rs=2},
            2=>match end.rfind(':'){Some(at)=>{self.cand=at;self.probe.start(b.objects.len());self.rs=3},None=>hit=Some(self.cola)},
            _=>{
                let prefix=&end[..self.cand];
                if let Some(found)=self.probe.step(&self.po,|r|b.objects[r].id.as_str(),&prefix){
                    let named=found.and_then(|j|b.objects[j].vortices.iter().rposition(|v|v.id==end[self.cand+1..]).map(|port|[j,port]));
                    hit=Some(match(self.cola,named){(Some(x),Some(y))=>Some(x.max(y)),(x,y)=>x.or(y)});
                }
            },
        }
        if let Some(port)=hit{
            self.rs=0;
            match port{
                None=>{self.i+=1;self.e=0},
                Some(port)=>if self.e==0{self.tmp=port;self.e=1}else{self.ends[self.i]=(self.tmp[0]!=port[0]).then_some([self.tmp[0],self.tmp[1],port[0],port[1]]);self.i+=1;self.e=0},
            }
        }
        if self.i>=b.attractions.len(){self.i=0;Next::Go(COUNT)}else{Next::Go(RESOLVE)}
    }
    fn count(&mut self,b:&Puzzle3dSnapshot)->Next{
        if let Some(ends)=self.ends[self.i]{self.pos[ends[0]]+=1}
        self.i+=1;
        if self.i>=b.attractions.len(){self.i=1;Next::Go(PREFIX)}else{Next::Go(COUNT)}
    }
    fn prefix(&mut self,b:&Puzzle3dSnapshot)->Next{
        if self.i>b.objects.len(){self.i=b.attractions.len();return Next::Go(PLACE)}
        self.pos[self.i]+=self.pos[self.i-1];self.i+=1;
        Next::Go(PREFIX)
    }
    fn place(&mut self)->Next{
        if self.i==0{self.head=0;self.j=0;return Next::Go(BFS)}
        self.i-=1;
        if let Some(ends)=self.ends[self.i]{self.pos[ends[0]]-=1;self.order[self.pos[ends[0]]]=self.i}
        Next::Go(PLACE)
    }
    fn bfs(&mut self,b:&Puzzle3dSnapshot)->Next{
        if self.head>=self.queue.len(){self.i=0;return Next::Go(REDERIVE)}
        let parent=self.queue[self.head];
        let at=self.pos[parent]+self.j;
        if at>=self.pos[parent+1]{self.head+=1;self.j=0;return Next::Go(BFS)}
        let a=self.order[at];
        let ends=self.ends[a].expect("bucketed attractions have ends");
        let to=ends[2];
        if self.poses[to].is_none()&&!b.objects[to].locked{
            let attraction=&b.attractions[a];
            let (source,target)=ports(b,ends);
            let attracting=self.poses[parent].as_ref().expect("queued objects carry a pose");
            let (origin,orientation)=puzzle3d_attraction_child_pose(attracting.origin,attracting.orientation.unwrap_or(PUZZLE3D_IDENTITY_QUATERNION),source.position,direction(source),target.position,direction(target),attraction.gap,attraction.shift,attraction.rise,attraction.rotation,attraction.turn,attraction.tilt);
            self.poses[to]=Some(Puzzle3dPose{origin,orientation:Some(orientation),scale:b.objects[to].scale});
            self.followers+=1;self.placing[a]=true;self.queue.push(to);
        }
        self.j+=1;
        Next::Go(BFS)
    }
    pub fn rederive(&mut self,b:&Puzzle3dSnapshot)->Next{
        if self.i>=b.attractions.len(){self.i=0;return Next::Go(OMODS)}
        let a=self.i;self.i+=1;
        if let Some(ends)=self.ends[a]{
            if !(self.placing[a]||self.poses[ends[0]].is_none()&&self.poses[ends[2]].is_none()){
                let current=|at:usize|self.poses[at].clone().unwrap_or_else(||Puzzle3dPose{origin:b.objects[at].origin,orientation:b.objects[at].orientation,scale:b.objects[at].scale});
                let (attracting,attracted)=(current(ends[0]),current(ends[2]));
                let (source,target)=ports(b,ends);
                let attraction=&b.attractions[a];
                let (gap,shift,rise,rotation,turn,tilt)=derive_attraction_params(attracting.origin,attracting.orientation.unwrap_or(PUZZLE3D_IDENTITY_QUATERNION),source.position,direction(source),target.position,direction(target),attracted.origin,attracted.orientation.unwrap_or(PUZZLE3D_IDENTITY_QUATERNION));
                let patch=Puzzle3dAttractionPatch{gap:(gap!=attraction.gap).then_some(gap),shift:(shift!=attraction.shift).then_some(shift),rise:(rise!=attraction.rise).then_some(rise),rotation:(rotation!=attraction.rotation).then_some(rotation),turn:(turn!=attraction.turn).then_some(turn),tilt:(tilt!=attraction.tilt).then_some(tilt),..Default::default()};
                if patch!=Puzzle3dAttractionPatch::default(){self.amods.push((a,patch))}
            }
        }
        Next::Go(REDERIVE)
    }
    pub fn omods(&mut self,b:&Puzzle3dSnapshot)->Next{
        if self.i>=b.objects.len(){self.i=0;return Next::Go(VMODS)}
        let at=self.i;self.i+=1;
        if let Some(p)=&self.poses[at]{
            let o=&b.objects[at];
            let differs=[p.origin!=o.origin,p.orientation!=o.orientation,p.scale!=o.scale];
            if differs.contains(&true){self.omods.push(at);self.irows+=differs.iter().filter(|d|**d).count()}
        }
        Next::Go(OMODS)
    }
    pub fn vmods(&mut self,l:&SelLeaf,m:&M,b:&Puzzle3dSnapshot)->Next{
        if self.i>=b.target_volumes.len(){
            self.irows+=self.vmods.len()+self.amods.len();
            return if self.omods.is_empty()&&self.vmods.is_empty()&&self.amods.is_empty(){Next::Same}else{Next::Go(DIFF)};
        }
        let at=self.i;self.i+=1;
        if self.vsel[at]&&!(l.volume)(m,&b.target_volumes[at]).is_empty(){self.vmods.push(at)}
        Next::Go(VMODS)
    }
    pub fn diff_bytes(&self)->usize{self.omods.len()*size_of::<Puzzle3dObjectModification>()+self.vmods.len()*size_of::<Puzzle3dTargetVolumeModification>()+self.amods.len()*size_of::<Puzzle3dAttractionModification>()}
    pub fn open_diff(&self,d:&mut Puzzle3dDiff)->Result<usize,TryReserveError>{
        let mut bytes=0;
        if !self.omods.is_empty(){let mut delta=Puzzle3dObjectsDelta::default();delta.modified.try_reserve_exact(self.omods.len())?;bytes+=delta.modified.capacity()*size_of::<Puzzle3dObjectModification>();d.objects=Some(delta)}
        if !self.vmods.is_empty(){let mut delta=Puzzle3dTargetVolumesDelta::default();delta.modified.try_reserve_exact(self.vmods.len())?;bytes+=delta.modified.capacity()*size_of::<Puzzle3dTargetVolumeModification>();d.target_volumes=Some(delta)}
        if !self.amods.is_empty(){let mut delta=Puzzle3dAttractionsDelta::default();delta.modified.try_reserve_exact(self.amods.len())?;bytes+=delta.modified.capacity()*size_of::<Puzzle3dAttractionModification>();d.attractions=Some(delta)}
        Ok(bytes)
    }
    pub fn amod_count(&self)->usize{self.amods.len()}
    pub fn follower_at(&self,j:usize)->usize{self.queue[self.queue.len()-self.followers+j]}
    pub fn amod_at(&self,j:usize)->usize{self.amods[j].0}
    pub fn class_of(&self,i:usize)->u8{self.tclass[i]}
    pub fn total(&self)->usize{self.omods.len()+self.vmods.len()+self.amods.len()}
    pub fn diff_item(&self)->(u8,usize){
        let (o,v)=(self.omods.len(),self.vmods.len());
        if self.done<o{(0,self.omods[self.done])}else if self.done<o+v{(3,self.vmods[self.done-o])}else{(4,self.amods[self.done-o-v].0)}
    }
    pub fn diff_row_bytes(kind:u8)->usize{match kind{0|1|2=>size_of::<Puzzle3dObjectModification>(),3=>size_of::<Puzzle3dTargetVolumeModification>(),_=>size_of::<Puzzle3dAttractionModification>()}}
    pub fn put_diff(&mut self,d:&mut Puzzle3dDiff,l:&SelLeaf,m:&M,b:&Puzzle3dSnapshot,id:Text){
        let (kind,at)=self.diff_item();
        match kind{
            0=>{let (p,o)=(self.poses[at].as_ref().expect("modified objects carry a pose"),&b.objects[at]);let patch=Puzzle3dObjectPatch{origin:(p.origin!=o.origin).then_some(p.origin),orientation:(p.orientation!=o.orientation).then_some(p.orientation),scale:(p.scale!=o.scale).then_some(p.scale),..Default::default()};if let Some(delta)=d.objects.as_mut(){delta.modified.push(Puzzle3dObjectModification{id,patch})}},
            3=>{if let Some(delta)=d.target_volumes.as_mut(){delta.modified.push(Puzzle3dTargetVolumeModification{id,patch:(l.volume)(m,&b.target_volumes[at])})}},
            _=>{let patch=self.amods[self.done-self.omods.len()-self.vmods.len()].1.clone();if let Some(delta)=d.attractions.as_mut(){delta.modified.push(Puzzle3dAttractionModification{id,patch})}},
        }
        self.done+=1;
    }
    pub fn ifind(&mut self,b:&Puzzle3dSnapshot)->Option<bool>{
        let no=b.objects.len();
        Some(match self.stage{
            0=>{
                if self.i>=no{self.stage=1;self.i=0;return Some(false)}
                let (at,sub)=(self.i,self.sub);
                self.sub+=1;if self.sub>=3{self.sub=0;self.i+=1}
                let Some(p)=&self.poses[at] else{return Some(false)};
                let o=&b.objects[at];
                let differs=match sub{0=>p.origin!=o.origin,1=>p.orientation!=o.orientation,_=>p.scale!=o.scale};
                if differs{self.item=(sub,at)}
                differs
            },
            1=>{
                if self.i>=self.vmods.len(){self.stage=2;self.i=0;return Some(false)}
                self.item=(3,self.vmods[self.i]);self.i+=1;true
            },
            _=>{
                let (a,_)=self.amods.get(self.i)?;
                self.item=(4,*a);self.i+=1;true
            },
        })
    }
}

/// 🆔️ The id of the base row a selection row names: an object, a target volume or an attraction.
pub(crate) fn id_source<'a>(b:Ref<'a,Puzzle3dSnapshot>,kind:u8,at:usize)->Ref<'a,Text>{
    match kind{
        0|1|2=>objects::base_row(b,at,1).project(81,|r|&r.id),
        3=>volumes::base_row(b,at,1).project(82,|r|&r.id),
        _=>attractions::base_row(b,at,1).project(83,|r|&r.id),
    }
}

impl Sel{
    pub fn inverse_row(&self,l:&SelLeaf,b:&Puzzle3dSnapshot,id:Text)->M{
        let (kind,at)=self.item;
        match kind{
            0=>M::MoveObject(MoveObject{id,new_origin:b.objects[at].origin}),
            1=>M::RotateObject(RotateObject{id,new_orientation:b.objects[at].orientation}),
            2=>M::ScaleObject(ScaleObject{id,new_scale:b.objects[at].scale}),
            3=>(l.volume_row)(id,&b.target_volumes[at]),
            _=>{let a=&b.attractions[at];M::ReplaceAttractionGeometry(ReplaceAttractionGeometry{id,new_gap:a.gap,new_shift:a.shift,new_rise:a.rise,new_rotation:a.rotation,new_turn:a.turn,new_tilt:a.tilt,new_x:a.x,new_y:a.y})},
        }
    }
    pub fn put_inverse(&mut self,rows:&mut Inverse,l:&SelLeaf,b:&Puzzle3dSnapshot,id:Text)->bool{
        rows.push(self.inverse_row(l,b,id));
        self.done+=1;
        if self.done>=self.irows{rows.reverse();true}else{false}
    }
    pub fn begin_inverse(&mut self){self.done=0;self.i=0;self.sub=0;self.stage=0}
}

fn bad_targets(targets:&[Text])->bool{targets.is_empty()}
fn finite3(v:&[f64;3])->bool{v.iter().all(|x|x.is_finite())}

fn drag(m:&M)->&DragSelection{match m{M::DragSelection(p)=>p,_=>unreachable!("admitted leaf")}}
fn drag_ok(m:&M)->bool{finite3(&drag(m).offset)}
fn drag_invalid(m:&M)->bool{!drag_ok(m)||bad_targets(&drag(m).targets)}
fn drag_moved(m:&M,origin:[f64;3])->[f64;3]{let [dx,dy,dz]=drag(m).offset;[origin[0]+dx,origin[1]+dy,origin[2]+dz]}
static DRAG:SelLeaf=SelLeaf{
    targets:|m|&drag(m).targets,
    identity:|m|drag(m).offset==[0.0;3],
    ok:drag_ok,
    bad:RetainedDiagnosticSpec::fixed(Severity::Fatal,"mutation.invariant","a drag offset must be finite"),
    follow:true,
    pose:|m,o|Puzzle3dPose{origin:drag_moved(m,o.origin),orientation:o.orientation,scale:o.scale},
    volume:|m,v|Puzzle3dTargetVolumePatch{origin:Some(drag_moved(m,v.origin)).filter(|origin|*origin!=v.origin),..Default::default()},
    volume_row:|id,v|M::MoveTargetVolume(MoveTargetVolume{id,new_origin:v.origin}),
};

fn rotate(m:&M)->&RotateSelection{match m{M::RotateSelection(p)=>p,_=>unreachable!("admitted leaf")}}
fn rotate_ok(m:&M)->bool{let p=rotate(m);finite3(&p.axis)&&p.angle.is_finite()}
fn rotate_invalid(m:&M)->bool{!rotate_ok(m)||bad_targets(&rotate(m).targets)}
fn rotate_turn(m:&M)->[f64;4]{let p=rotate(m);quat_from_axis_angle(p.axis[0],p.axis[1],p.axis[2],p.angle)}
fn rotate_turned(m:&M,orientation:Option<[f64;4]>)->Option<[f64;4]>{Some(quat_mul(rotate_turn(m),orientation.unwrap_or(PUZZLE3D_IDENTITY_QUATERNION)))}
static ROTATE:SelLeaf=SelLeaf{
    targets:|m|&rotate(m).targets,
    identity:|m|rotate(m).angle==0.0||rotate_turn(m)==PUZZLE3D_IDENTITY_QUATERNION,
    ok:rotate_ok,
    bad:RetainedDiagnosticSpec::fixed(Severity::Fatal,"mutation.invariant","a rotation axis and angle must be finite"),
    follow:true,
    pose:|m,o|Puzzle3dPose{origin:o.origin,orientation:rotate_turned(m,o.orientation),scale:o.scale},
    volume:|m,v|Puzzle3dTargetVolumePatch{orientation:Some(rotate_turned(m,v.orientation)).filter(|orientation|*orientation!=v.orientation),..Default::default()},
    volume_row:|id,v|M::RotateTargetVolume(RotateTargetVolume{id,new_orientation:v.orientation}),
};

fn scale(m:&M)->&ScaleSelection{match m{M::ScaleSelection(p)=>p,_=>unreachable!("admitted leaf")}}
fn scale_ok(m:&M)->bool{scale(m).factors.iter().all(|x|x.is_finite()&&*x>0.0)}
fn scale_invalid(m:&M)->bool{!scale_ok(m)||bad_targets(&scale(m).targets)}
static SCALE:SelLeaf=SelLeaf{
    targets:|m|&scale(m).targets,
    identity:|m|scale(m).factors==[1.0;3],
    ok:scale_ok,
    bad:RetainedDiagnosticSpec::fixed(Severity::Fatal,"mutation.invariant","every scale factor must be a finite number greater than 0"),
    follow:false,
    pose:|m,o|Puzzle3dPose{origin:o.origin,orientation:o.orientation,scale:Some(puzzle3d_scaled(o.scale,scale(m).factors))},
    volume:|m,v|Puzzle3dTargetVolumePatch{scale:Some(Some(puzzle3d_scaled(v.scale,scale(m).factors))).filter(|s|*s!=v.scale),..Default::default()},
    volume_row:|id,v|M::ScaleTargetVolume(ScaleTargetVolume{id,new_scale:v.scale}),
};

fn count(_:&Puzzle3dSnapshot)->usize{0}
fn is_at(_:&Puzzle3dSnapshot,_:usize,_:&M)->bool{false}
fn check(_:&M,_:&Puzzle3dSnapshot,_:usize)->Verdict{Verdict::Go}
fn open(_:&mut Puzzle3dDiff,_:&M,_:&Puzzle3dSnapshot,_:usize)->Result<usize,TryReserveError>{Ok(0)}
fn skeleton(_:&M,_:&Puzzle3dSnapshot,_:usize,_:&mut Inverse){}
macro_rules! selection_spec{($leaf:expr,$invalid:expr)=>{Spec{mode:Mode::Selection(&$leaf),count,is_at,place:zero,invalid:$invalid,check,open,open_bytes:0,row_bytes:0,skeleton,ireserve:0,cascade:None,msgs:Msgs::none(),dfills:&[],ifills:&[]}}}
static DRAG_SPEC:Spec=selection_spec!(DRAG,drag_invalid);
static ROTATE_SPEC:Spec=selection_spec!(ROTATE,rotate_invalid);
static SCALE_SPEC:Spec=selection_spec!(SCALE,scale_invalid);

/// 🧭️ The funded selection leaf of a mutation, absent for every other kind.
pub fn spec(m:&M)->Option<&'static Spec>{
    Some(match m{
        M::DragSelection(_)=>&DRAG_SPEC,
        M::RotateSelection(_)=>&ROTATE_SPEC,
        M::ScaleSelection(_)=>&SCALE_SPEC,
        _=>return None,
    })
}
