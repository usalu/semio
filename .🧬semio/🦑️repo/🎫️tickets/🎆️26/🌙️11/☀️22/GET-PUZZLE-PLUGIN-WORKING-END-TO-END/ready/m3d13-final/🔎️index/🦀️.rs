//! 🔎️ Type-neutral bounded-turn index: a stable bottom-up merge sort that moves one element per call and a lower-bound binary search that compares once per call, over caller-reserved vectors, so no call allocates and the work of a call never depends on the number of rows.
use std::cmp::Ordering;

/// 🧮️ The state of one merge sort: it fills the identity permutation, then merges runs of doubling width into the shared buffer and copies each pass back, one element per call.
#[derive(Default)]
pub struct Sorter{n:usize,width:usize,lo:usize,i:usize,j:usize,mid:usize,hi:usize,at:usize,phase:u8}

/// 🏁️ Whether the sorter needs more calls.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum Sorted{More,Done}

impl Sorter{
    /// 🚀️ Starts a sort of `n` rows; `perm` and `buffer` must be empty and reserved for `n` entries.
    pub fn start(&mut self,n:usize){*self=Self{n,..Default::default()}}
    /// 👣️ Moves one element: the result orders row numbers by `key`, ties by row number.
    pub fn step<K:Ord>(&mut self,perm:&mut Vec<usize>,buffer:&mut Vec<usize>,key:impl Fn(usize)->K)->Sorted{
        match self.phase{
            0=>{
                if self.n<2{perm.extend(0..self.n);return Sorted::Done}
                perm.push(self.at);self.at+=1;
                if self.at==self.n{self.width=1;self.begin_pass(buffer);self.phase=1}
            },
            1=>{
                let take_left=self.i<self.mid&&(self.j>=self.hi||key(perm[self.i])<=key(perm[self.j]));
                let from=if take_left{let at=self.i;self.i+=1;at}else{let at=self.j;self.j+=1;at};
                buffer.push(perm[from]);
                if self.i>=self.mid&&self.j>=self.hi{
                    self.lo=self.hi;
                    if self.lo>=self.n{self.at=0;self.phase=2}else{self.begin_block()}
                }
            },
            _=>{
                perm[self.at]=buffer[self.at];self.at+=1;
                if self.at==self.n{
                    self.width*=2;
                    if self.width>=self.n{return Sorted::Done}
                    self.begin_pass(buffer);self.phase=1;
                }
            },
        }
        Sorted::More
    }
    fn begin_pass(&mut self,buffer:&mut Vec<usize>){buffer.clear();self.lo=0;self.begin_block()}
    fn begin_block(&mut self){self.i=self.lo;self.mid=(self.lo+self.width).min(self.n);self.j=self.mid;self.hi=(self.lo+2*self.width).min(self.n)}
}

/// 🎯️ The state of one lower-bound binary search: one comparison per call.
#[derive(Default)]
pub struct Probe{lo:usize,hi:usize}

impl Probe{
    /// 🚀️ Starts a search over `n` sorted rows.
    pub fn start(&mut self,n:usize){self.lo=0;self.hi=n}
    /// 👣️ Compares once; `Some(Some(row))` is the first row whose key equals the needle, `Some(None)` means there is none, `None` means call again.
    pub fn step<K:Ord>(&mut self,perm:&[usize],key:impl Fn(usize)->K,needle:&K)->Option<Option<usize>>{
        if self.lo<self.hi{
            let mid=self.lo+(self.hi-self.lo)/2;
            if key(perm[mid]).cmp(needle)==Ordering::Less{self.lo=mid+1}else{self.hi=mid}
            return None;
        }
        Some(perm.get(self.lo).copied().filter(|row|key(*row).cmp(needle)==Ordering::Equal))
    }
}
