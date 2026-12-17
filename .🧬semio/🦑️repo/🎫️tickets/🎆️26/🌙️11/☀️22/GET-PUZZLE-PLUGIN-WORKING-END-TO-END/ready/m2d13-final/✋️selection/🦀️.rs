//! ✋️ Funded 2D selections: drag, rotate and scale classify their targets one (target, row) pair per turn into one class byte per target, count what every message and row needs, and then hand out their diff rows and inverse rows one item at a time over scratch that is reserved once.
use super::{Text,Inverse,Ref,Spec,Mode,Verdict,Msg,TG_NONE,rows};
use super::rows::{nodes,regions};
use crate::standards::v1::subsets::any::schema::diff::{Puzzle2dDiff,Puzzle2dNodesDelta,Puzzle2dNodeModification,Puzzle2dNodePatch,Puzzle2dHandlesDelta,Puzzle2dHandleModification,Puzzle2dHandlePatch,Puzzle2dTargetRegionsDelta,Puzzle2dTargetRegionModification,Puzzle2dTargetRegionPatch};
use crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation as M;
use crate::standards::v1::subsets::any::schema::mutations::{DragSelection,RotateSelection,ScaleSelection,MoveNode,MoveTargetRegion,ResizeTargetRegion,ReplaceNodeHandle};
use crate::standards::v1::subsets::any::schema::records::{Puzzle2dNode,Puzzle2dTargetRegion,Puzzle2dHandle};
use crate::Puzzle2dSnapshot;
use semio_framework_value_persistent::list::PagedList;
use std::collections::TryReserveError;
use std::mem::size_of;

pub(crate) const MISSING:u8=0;pub(crate) const LOCKED:u8=1;pub(crate) const FIXED:u8=2;pub(crate) const NODE:u8=3;pub(crate) const REGION:u8=4;

/// 🧭️ What one selection leaf contributes to the shared solver: its targets, its numbers, where it moves a node and a region and how far it turns a handle.
pub(crate) struct SelLeaf{
    pub targets:for<'a> fn(&'a M)->&'a PagedList<Text,{usize::MAX}>,
    pub regions_apply:bool,
    pub invalid:fn(&M)->Option<&'static str>,
    pub node_to:fn(&M,&Puzzle2dNode)->(f64,f64),
    pub region_to:fn(&M,&Puzzle2dTargetRegion)->(f64,f64,f64,f64),
    pub turn:fn(&M)->f64,
}

/// 🧾️ One row of the diff or of the inverse, named by what it is and where its base row lies.
#[derive(Clone,Copy,PartialEq,Debug)]
pub(crate) enum Item{Skip,NodeRow(usize),HandleRow(usize,usize),RegionRow(usize),MoveNode(usize),ReplaceHandle(usize,usize),MoveRegion(usize),ResizeRegion(usize)}

/// 🧮️ The scratch of one selection solve: reserved once, then only filled within its capacity. The sorted target index and the row cursors keep the work of every turn independent of how many rows are selected.
#[derive(Default)]
pub(crate) struct Sel{
    cls:Vec<u8>,
    order:Vec<usize>,
    aux:Vec<usize>,
    rowmark:Vec<bool>,
    nodes:Vec<usize>,
    regions:Vec<usize>,
    hcount:Vec<usize>,
    pub counts:[usize;5],
    pub dup:Option<usize>,
    pub rows:usize,
    pub irows:usize,
    pub done:usize,
    i:usize,
    j:usize,
    k:usize,
    w:usize,
    lo:usize,
    mid:usize,
    ph:usize,
    probing:bool,
    dk:usize,dh:usize,drem:usize,dnode:bool,dr:usize,
    ik:usize,ih:usize,irem:usize,imoved:bool,ir:usize,irs:bool,
}

pub(crate) const UNSET:u8=255;

fn moved(a:(f64,f64),b:(f64,f64))->bool{a.0!=b.0||a.1!=b.1}
fn handle_turned(l:&SelLeaf,m:&M,h:&Puzzle2dHandle)->bool{h.angle+(l.turn)(m)!=h.angle}

impl Sel{
    pub fn bytes(targets:usize,nodes:usize,regions:usize)->usize{targets*(size_of::<u8>()+2*size_of::<usize>())+(nodes+regions)*size_of::<bool>()+nodes*2*size_of::<usize>()+regions*size_of::<usize>()}
    pub fn alloc(&mut self,targets:usize,nodes:usize,regions:usize)->Result<usize,TryReserveError>{
        self.cls.try_reserve_exact(targets)?;self.order.try_reserve_exact(targets)?;self.aux.try_reserve_exact(targets)?;self.rowmark.try_reserve_exact(nodes+regions)?;
        self.nodes.try_reserve_exact(nodes)?;self.hcount.try_reserve_exact(nodes)?;self.regions.try_reserve_exact(regions)?;
        Ok(self.held())
    }
    pub fn held(&self)->usize{self.cls.capacity()+self.rowmark.capacity()+(self.order.capacity()+self.aux.capacity()+self.nodes.capacity()+self.hcount.capacity()+self.regions.capacity())*size_of::<usize>()}
    pub fn class(&self,at:usize)->u8{self.cls[at]}
    pub fn begin(&mut self){self.i=0;self.j=0;self.k=0;self.w=1;self.lo=0;self.done=0}

    /// 🏁️ One push per turn of every scratch vector that is filled to its final length.
    pub fn init(&mut self,targets:usize,rows:usize)->bool{
        let i=self.i;
        if i<targets{self.cls.push(UNSET);self.order.push(i);self.aux.push(0)}
        if i<rows{self.rowmark.push(false)}
        self.i+=1;
        self.i>=targets.max(rows)
    }

    /// 🔀️ One output element of a bottom-up merge sort of the target index per turn; equal ids keep their payload order.
    pub fn sort(&mut self,ids:&PagedList<Text,{usize::MAX}>)->bool{
        let n=self.order.len();
        if self.w>=n{return true}
        if self.lo>=n{std::mem::swap(&mut self.order,&mut self.aux);self.w*=2;self.lo=0;self.k=0;return self.w>=n}
        let mid=(self.lo+self.w).min(n);
        let hi=(self.lo+2*self.w).min(n);
        if self.k==self.lo{self.i=self.lo;self.j=mid}
        let left=self.i<mid&&(self.j>=hi||ids.get(self.order[self.i])<=ids.get(self.order[self.j]));
        let take=if left{let t=self.order[self.i];self.i+=1;t}else{let t=self.order[self.j];self.j+=1;t};
        self.aux[self.k]=take;
        self.k+=1;
        if self.k>=hi{self.lo=hi}
        false
    }

    /// 👯️ One adjacent pair of the sorted index per turn: the first payload position whose id repeats an earlier one.
    pub fn dups(&mut self,ids:&PagedList<Text,{usize::MAX}>)->bool{
        let p=self.i+1;
        if p>=self.order.len(){self.i=0;return true}
        if ids.get(self.order[p-1])==ids.get(self.order[p]){let at=self.order[p];self.dup=Some(self.dup.map_or(at,|d|d.min(at)))}
        self.i+=1;
        false
    }

    /// 🔎️ One key comparison per turn: a snapshot row is looked up in the sorted target index by one binary search step, and the first node or region that carries a target id decides its class.
    pub fn classify(&mut self,l:&SelLeaf,m:&M,b:&Puzzle2dSnapshot)->bool{
        let targets=(l.targets)(m);
        let (nn,nr)=(b.nodes.len(),b.target_regions.len());
        if self.i>=nn+nr{self.i=0;self.probing=false;return true}
        let (id,is_node,locked)=if self.i<nn{let n=&b.nodes[self.i];(&n.id,true,n.locked==Some(true))}else{let r=&b.target_regions[self.i-nn];(&r.id,false,r.locked)};
        if !self.probing{self.mid=0;self.ph=self.order.len();self.probing=true}
        if self.mid>=self.ph{self.probing=false;self.i+=1;return false}
        let at=self.mid+(self.ph-self.mid)/2;
        match targets.get(self.order[at]).cmp(&Some(id)){
            std::cmp::Ordering::Less=>self.mid=at+1,
            std::cmp::Ordering::Greater=>self.ph=at,
            std::cmp::Ordering::Equal=>{
                let t=self.order[at];
                if self.cls[t]==UNSET{
                    if is_node{self.cls[t]=if locked{LOCKED}else{NODE};self.rowmark[self.i]=!locked}
                    else{self.cls[t]=if locked{LOCKED}else if !l.regions_apply{FIXED}else{REGION};self.rowmark[self.i]=!locked&&l.regions_apply}
                }
                self.probing=false;self.i+=1;
            }
        }
        false
    }

    /// 🧮️ One target per turn: an unmatched target is missing, and every class is counted.
    pub fn finish(&mut self)->bool{
        let Some(c)=self.cls.get_mut(self.i) else{self.i=0;return true};
        if *c==UNSET{*c=MISSING}
        self.counts[*c as usize]+=1;
        self.i+=1;
        false
    }

    /// 📊️ One snapshot row per turn in document order: whether a selected node or region changes, and how many of its handles turn.
    pub fn mods(&mut self,l:&SelLeaf,m:&M,b:&Puzzle2dSnapshot)->bool{
        let (nn,nr)=(b.nodes.len(),b.target_regions.len());
        if self.i>=nn+nr{self.i=0;return true}
        let at=self.i;self.i+=1;
        if !self.rowmark[at]{return false}
        if at<nn{
            let n=&b.nodes[at];
            let turned=n.handles.iter().filter(|h|handle_turned(l,m,h)).count();
            let position=moved((n.x,n.y),(l.node_to)(m,n));
            if position||turned>0{self.nodes.push(at);self.hcount.push(turned);self.rows+=1+turned;self.irows+=usize::from(position)+turned}
        }else{
            let r=&b.target_regions[at-nn];
            let (x,y,w,h)=(l.region_to)(m,r);
            let (p,s)=(moved((r.x,r.y),(x,y)),moved((r.width,r.height),(w,h)));
            if p||s{self.regions.push(at-nn);self.rows+=1;self.irows+=usize::from(p)+usize::from(s)}
        }
        false
    }
    pub fn changed(&self)->bool{!self.nodes.is_empty()||!self.regions.is_empty()}

    /// 🗂️ The next diff row in cold order, read from the cursor: each changed node, its turned handles, then each changed region.
    pub fn diff_item(&self,l:&SelLeaf,m:&M,b:&Puzzle2dSnapshot)->Item{
        if let Some(&n)=self.nodes.get(self.dk){
            if !self.dnode{return Item::NodeRow(n)}
            return if b.nodes[n].handles.get(self.dh).is_some_and(|h|handle_turned(l,m,h)){Item::HandleRow(n,self.dh)}else{Item::Skip}
        }
        Item::RegionRow(self.regions[self.dr])
    }
    fn next_node(&mut self){self.dk+=1;self.dnode=false;self.dh=0;self.drem=0}
    pub fn diff_skip(&mut self){self.dh+=1}
    pub fn inverse_skip(&mut self){self.ih+=1}
    fn diff_advance(&mut self,item:Item){
        match item{
            Item::NodeRow(_)=>{self.dnode=true;self.drem=self.hcount[self.dk];if self.drem==0{self.next_node()}},
            Item::HandleRow(_,h)=>{self.dh=h+1;self.drem-=1;if self.drem==0{self.next_node()}},
            Item::RegionRow(_)=>self.dr+=1,
            _=>{}
        }
    }

    /// 🗂️ The next inverse row in natural order, read from the cursor; the rows are reversed in place when the last one is in.
    pub fn inverse_item(&self,l:&SelLeaf,m:&M,b:&Puzzle2dSnapshot)->Item{
        if let Some(&n)=self.nodes.get(self.ik){
            let node=&b.nodes[n];
            if !self.imoved&&moved((node.x,node.y),(l.node_to)(m,node)){return Item::MoveNode(n)}
            return if node.handles.get(self.ih).is_some_and(|h|handle_turned(l,m,h)){Item::ReplaceHandle(n,self.ih)}else{Item::Skip}
        }
        let r=self.regions[self.ir];
        let region=&b.target_regions[r];
        let (x,y,_,_)=(l.region_to)(m,region);
        if !self.irs&&moved((region.x,region.y),(x,y)){Item::MoveRegion(r)}else{Item::ResizeRegion(r)}
    }
    fn next_inode(&mut self){self.ik+=1;self.ih=0;self.imoved=false;self.irem=self.hcount.get(self.ik).copied().unwrap_or(0)}
    fn inverse_advance(&mut self,item:Item,l:&SelLeaf,m:&M,b:&Puzzle2dSnapshot){
        match item{
            Item::MoveNode(_)=>{self.imoved=true;if self.irem==0{self.next_inode()}},
            Item::ReplaceHandle(_,h)=>{self.ih=h+1;self.irem-=1;self.imoved=true;if self.irem==0{self.next_inode()}},
            Item::MoveRegion(r)=>{let region=&b.target_regions[r];let (_,_,w,h)=(l.region_to)(m,region);self.irs=true;if !moved((region.width,region.height),(w,h)){self.next_region()}},
            Item::ResizeRegion(_)=>self.next_region(),
            _=>{}
        }
    }
    fn next_region(&mut self){self.ir+=1;self.irs=false}
    pub fn begin_inverse(&mut self){self.done=0;self.ik=0;self.ih=0;self.imoved=false;self.ir=0;self.irs=false;self.irem=self.hcount.first().copied().unwrap_or(0)}
    pub fn open_diff(&self,d:&mut Puzzle2dDiff)->Result<usize,TryReserveError>{
        let mut bytes=0;
        if !self.nodes.is_empty(){let mut delta=Puzzle2dNodesDelta::default();delta.modified.try_reserve_exact(self.nodes.len())?;bytes+=delta.modified.capacity()*size_of::<Puzzle2dNodeModification>();d.nodes=Some(delta)}
        if !self.regions.is_empty(){let mut delta=Puzzle2dTargetRegionsDelta::default();delta.modified.try_reserve_exact(self.regions.len())?;bytes+=delta.modified.capacity()*size_of::<Puzzle2dTargetRegionModification>();d.target_regions=Some(delta)}
        Ok(bytes)
    }
    pub fn diff_open_bytes(&self)->usize{self.nodes.len()*size_of::<Puzzle2dNodeModification>()+self.regions.len()*size_of::<Puzzle2dTargetRegionModification>()}
    pub fn diff_extra_bytes(&self,item:Item)->usize{if let Item::NodeRow(_)=item{self.hcount.get(self.dk).copied().unwrap_or(0)*size_of::<Puzzle2dHandleModification>()}else{0}}
    pub fn diff_row_bytes(item:Item)->usize{match item{Item::NodeRow(_)=>size_of::<Puzzle2dNodeModification>(),Item::HandleRow(..)=>size_of::<Puzzle2dHandleModification>(),_=>size_of::<Puzzle2dTargetRegionModification>()}}
    pub fn clones(item:Item)->u8{if let Item::ReplaceHandle(..)=item{3}else{1}}

    /// 🧱️ Writes one diff row from its cloned id and returns the bytes of the nested handle rows it reserved.
    pub fn put_diff(&mut self,d:&mut Puzzle2dDiff,l:&SelLeaf,m:&M,b:&Puzzle2dSnapshot,item:Item,id:Text)->Result<usize,TryReserveError>{
        let mut extra=0;
        match item{
            Item::NodeRow(n)=>{
                let node=&b.nodes[n];
                let (x,y)=(l.node_to)(m,node);
                let turned=self.hcount[self.dk];
                let handles=if turned>0{let mut h=Puzzle2dHandlesDelta::default();h.modified.try_reserve_exact(turned)?;extra=h.modified.capacity()*size_of::<Puzzle2dHandleModification>();Some(h)}else{None};
                let patch=Puzzle2dNodePatch{x:Some(x).filter(|x|*x!=node.x),y:Some(y).filter(|y|*y!=node.y),handles,..Default::default()};
                if let Some(delta)=d.nodes.as_mut(){delta.modified.push(Puzzle2dNodeModification{id,patch})}
            },
            Item::HandleRow(n,h)=>{
                let handle=&b.nodes[n].handles[h];
                let angle=handle.angle+(l.turn)(m);
                if let Some(delta)=d.nodes.as_mut().and_then(|d|d.modified.last_mut()).and_then(|r|r.patch.handles.as_mut()){delta.modified.push(Puzzle2dHandleModification{id,patch:Puzzle2dHandlePatch{angle:Some(angle),..Default::default()}})}
            },
            Item::RegionRow(r)=>{
                let region=&b.target_regions[r];
                let (x,y,w,h)=(l.region_to)(m,region);
                let patch=Puzzle2dTargetRegionPatch{x:Some(x).filter(|x|*x!=region.x),y:Some(y).filter(|y|*y!=region.y),width:Some(w).filter(|w|*w!=region.width),height:Some(h).filter(|h|*h!=region.height),..Default::default()};
                if let Some(delta)=d.target_regions.as_mut(){delta.modified.push(Puzzle2dTargetRegionModification{id,patch})}
            },
            _=>{}
        }
        self.diff_advance(item);
        self.done+=1;
        Ok(extra)
    }
    pub fn put_move_node(rows:&mut Inverse,id:Text,n:&Puzzle2dNode){rows.push(M::MoveNode(MoveNode{id,new_x:n.x,new_y:n.y}))}
    pub fn put_move_region(rows:&mut Inverse,id:Text,r:&Puzzle2dTargetRegion){rows.push(M::MoveTargetRegion(MoveTargetRegion{id,new_x:r.x,new_y:r.y}))}
    pub fn put_resize_region(rows:&mut Inverse,id:Text,r:&Puzzle2dTargetRegion){rows.push(M::ResizeTargetRegion(ResizeTargetRegion{id,new_width:r.width,new_height:r.height}))}
    pub fn put_replace_handle(rows:&mut Inverse,node_id:Text,handle_id:Text,handle:Puzzle2dHandle){rows.push(M::ReplaceNodeHandle(ReplaceNodeHandle{node_id,handle_id,new_handle:handle}))}
}

fn drag(m:&M)->&DragSelection{match m{M::DragSelection(p)=>p,_=>unreachable!("admitted leaf")}}
fn rotate(m:&M)->&RotateSelection{match m{M::RotateSelection(p)=>p,_=>unreachable!("admitted leaf")}}
fn scale(m:&M)->&ScaleSelection{match m{M::ScaleSelection(p)=>p,_=>unreachable!("admitted leaf")}}

use crate::standards::v1::subsets::any::schema::mutations::selection::{puzzle2d_rotated,puzzle2d_scaled};

pub(crate) static DRAG:SelLeaf=SelLeaf{
    targets:|m|&drag(m).targets,
    regions_apply:true,
    invalid:|m|{let p=drag(m);if p.dx.is_finite()&&p.dy.is_finite(){None}else{Some("a drag offset must be finite")}},
    node_to:|m,n|(n.x+drag(m).dx,n.y+drag(m).dy),
    region_to:|m,r|(r.x+drag(m).dx,r.y+drag(m).dy,r.width,r.height),
    turn:|_|0.0,
};
pub(crate) static ROTATE:SelLeaf=SelLeaf{
    targets:|m|&rotate(m).targets,
    regions_apply:false,
    invalid:|m|{let p=rotate(m);if p.pivot_x.is_finite()&&p.pivot_y.is_finite()&&p.angle.is_finite(){None}else{Some("a rotation pivot and angle must be finite")}},
    node_to:|m,n|{let p=rotate(m);let (sin,cos)=p.angle.sin_cos();puzzle2d_rotated((n.x,n.y),(p.pivot_x,p.pivot_y),sin,cos)},
    region_to:|_,r|(r.x,r.y,r.width,r.height),
    turn:|m|rotate(m).angle,
};
pub(crate) static SCALE:SelLeaf=SelLeaf{
    targets:|m|&scale(m).targets,
    regions_apply:true,
    invalid:|m|{let p=scale(m);if p.pivot_x.is_finite()&&p.pivot_y.is_finite()&&p.factor.is_finite()&&p.factor>0.0{None}else{Some("a scale pivot must be finite and its factor finite and positive")}},
    node_to:|m,n|{let p=scale(m);(puzzle2d_scaled(p.pivot_x,n.x,p.factor),puzzle2d_scaled(p.pivot_y,n.y,p.factor))},
    region_to:|m,r|{let p=scale(m);(puzzle2d_scaled(p.pivot_x,r.x,p.factor),puzzle2d_scaled(p.pivot_y,r.y,p.factor),r.width*p.factor,r.height*p.factor)},
    turn:|_|0.0,
};

/// 🆔️ The id a diff row names: a node, one of its handles or a target region.
pub(crate) fn diff_src<'a>(b:Ref<'a,Puzzle2dSnapshot>,item:Item)->Ref<'a,Text>{
    match item{
        Item::NodeRow(n)=>nodes::base_row(b,n).project(710,|r|&r.id),
        Item::HandleRow(n,h)=>nodes::base_row(b,n).project(711,|r|&r.handles).project(h,move|v|v.get(h).expect("admitted original handle")).project(712,|x|&x.id),
        Item::RegionRow(r)=>regions::base_row(b,r).project(713,|r|&r.id),
        _=>unreachable!("diff item"),
    }
}

/// 🆔️ The id the k-th clone of an inverse row reads: the node or region id first, the handle id second.
pub(crate) fn inverse_src<'a>(b:Ref<'a,Puzzle2dSnapshot>,item:Item,ck:u8)->Ref<'a,Text>{
    match item{
        Item::MoveNode(n)=>nodes::base_row(b,n).project(710,|r|&r.id),
        Item::ReplaceHandle(n,h)=>if ck==0{nodes::base_row(b,n).project(710,|r|&r.id)}else{nodes::base_row(b,n).project(711,|r|&r.handles).project(h,move|v|v.get(h).expect("admitted original handle")).project(712,|x|&x.id)},
        Item::MoveRegion(r)|Item::ResizeRegion(r)=>regions::base_row(b,r).project(713,|r|&r.id),
        _=>unreachable!("inverse item"),
    }
}

/// 🔌️ The whole handle an inverse replace restores.
pub(crate) fn handle_src<'a>(b:Ref<'a,Puzzle2dSnapshot>,n:usize,h:usize)->Ref<'a,Puzzle2dHandle>{
    nodes::base_row(b,n).project(711,|r|&r.handles).project(h,move|v|v.get(h).expect("admitted original handle"))
}

impl Sel{
    /// 🔁️ Writes the inverse row of an item once all its clones are in.
    pub fn put_inverse(&mut self,rows:&mut Inverse,l:&SelLeaf,m:&M,b:&Puzzle2dSnapshot,item:Item,first:Option<Text>,second:Option<Text>,handle:Option<Puzzle2dHandle>){
        match item{
            Item::MoveNode(n)=>if let Some(id)=first{Self::put_move_node(rows,id,&b.nodes[n])},
            Item::MoveRegion(r)=>if let Some(id)=first{Self::put_move_region(rows,id,&b.target_regions[r])},
            Item::ResizeRegion(r)=>if let Some(id)=first{Self::put_resize_region(rows,id,&b.target_regions[r])},
            Item::ReplaceHandle(..)=>if let (Some(n),Some(h),Some(w))=(first,second,handle){Self::put_replace_handle(rows,n,h,w)},
            _=>{}
        }
        self.inverse_advance(item,l,m,b);
        self.done+=1;
        if self.done>=self.irows{rows.reverse()}
    }
}

fn no_count(_:&Puzzle2dSnapshot)->usize{0}
fn no_at(_:&Puzzle2dSnapshot,_:usize,_:&M)->bool{false}
fn go(_:&M,_:&Puzzle2dSnapshot,_:usize)->Verdict{Verdict::Go}
fn no_open(_:&mut Puzzle2dDiff,_:&M,_:&Puzzle2dSnapshot,_:usize)->Result<usize,TryReserveError>{Ok(0)}
fn no_skeleton(_:&M,_:&Puzzle2dSnapshot,_:usize,_:&mut Inverse){}
macro_rules! selection_spec{($leaf:expr)=>{Spec{mode:Mode::Selection(&$leaf),count:no_count,is_at:no_at,place:rows::zero,invalid:rows::never,missing:Msg::Fixed(""),nested_missing:Msg::Fixed(""),duplicate:Msg::Fixed(""),noop:Msg::Fixed(""),tg:TG_NONE,ta:None,tb:None,shape:None,check:go,open:no_open,open_bytes:0,row_bytes:0,skeleton:no_skeleton,ireserve:0,cascade:None,dfills:&[],ifills:&[]}}}
static DRAG_SPEC:Spec=selection_spec!(DRAG);
static ROTATE_SPEC:Spec=selection_spec!(ROTATE);
static SCALE_SPEC:Spec=selection_spec!(SCALE);

/// 🧭️ The funded selection leaf of a mutation, absent for every other kind.
pub fn spec(m:&M)->Option<&'static Spec>{
    Some(match m{
        M::DragSelection(_)=>&DRAG_SPEC,
        M::RotateSelection(_)=>&ROTATE_SPEC,
        M::ScaleSelection(_)=>&SCALE_SPEC,
        _=>return None,
    })
}
