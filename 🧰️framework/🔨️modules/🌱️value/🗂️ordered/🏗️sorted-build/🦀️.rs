//! 🏗️ Streaming median-shape bulk build: sorted entries become one balanced version with one node per entry and no displaced version to retire.
//! @see [`OrderedMap::begin_join_shared`] creates every node under the same metered update cursor.
use super::*;

/// 📏️ Inline levels shared by every nested build; one build reserves the bit length of its entry count.
pub const BUILD_LEVELS:usize=32;
/// 🧱️ Nested builds one stack keeps at once.
pub const BUILD_RECORDS:usize=32;

struct Level<V>{lo:u32,hi:u32,left:OrderedMap<V>,right:OrderedMap<V>,key:Option<SharedOwner<String>>,value:Option<SharedOwner<V>>}
impl<V> Level<V>{fn new(lo:usize,hi:usize)->Self{Self{lo:lo as u32,hi:hi as u32,left:OrderedMap::default(),right:OrderedMap::default(),key:None,value:None}}fn mid(&self)->usize{(self.lo as usize+self.hi as usize)/2}fn ready(&self)->bool{self.key.is_some()&&(self.mid()+1>=self.hi as usize||!self.right.is_empty())}}
#[derive(Clone,Copy)]struct Record{count:u32,fed:u32,base:u32,height:u32}
/// 🧩️ One owner a cancelled build still holds, handed to its caller's domain retirement.
pub enum BuildPiece<V>{Map(OrderedMap<V>),Key(SharedOwner<String>),Value(SharedOwner<V>)}

/// 🏗️ Builds nested sorted runs bottom-up: entries stream in ascending order, joins stream out one metered cursor at a time.
#[must_use = "sorted builds must finish or be drained before drop"]
pub struct SortedBuildStack<V>{levels:[Option<Level<V>>;BUILD_LEVELS],depth:usize,records:[Option<Record>;BUILD_RECORDS],count:usize,reserved:usize}
impl<V> Default for SortedBuildStack<V>{fn default()->Self{Self{levels:std::array::from_fn(|_|None),depth:0,records:[None;BUILD_RECORDS],count:0,reserved:0}}}
impl<V> SortedBuildStack<V>{
    pub fn new()->Self{Self::default()}
    fn height(count:usize)->usize{(usize::BITS-count.leading_zeros()) as usize}
    /// 🔎️ Quotes whether `count` more entries fit the remaining inline levels and records.
    pub fn can_begin(&self,count:usize)->bool{count>0&&count<=u32::MAX as usize&&self.count<BUILD_RECORDS&&self.reserved+Self::height(count)<=BUILD_LEVELS}
    /// ▶️ Opens one build of exactly `count` ascending entries above every build already open.
    pub fn begin(&mut self,count:usize){
        assert!(self.can_begin(count),"ordered sorted build exceeds its inline frontier");
        self.records[self.count]=Some(Record{count:count as u32,fed:0,base:self.depth as u32,height:Self::height(count) as u32});self.count+=1;self.reserved+=Self::height(count);
    }
    fn record(&mut self)->&mut Record{self.records[self.count-1].as_mut().expect("ordered sorted build is open")}
    /// 🔢️ Reports the entries the innermost open build still expects.
    pub fn remaining(&self)->usize{self.count.checked_sub(1).and_then(|index|self.records[index]).map_or(0,|record|(record.count-record.fed) as usize)}
    /// 📥️ Places the next ascending entry at its position in the fixed median shape.
    pub fn feed(&mut self,key:SharedOwner<String>,value:SharedOwner<V>){
        let record=*self.record();assert!(record.fed<record.count,"ordered sorted build received more entries than announced");
        let index=record.fed as usize;if self.depth==record.base as usize{self.levels[self.depth]=Some(Level::new(0,record.count as usize));self.depth+=1;}
        loop{
            let top=self.levels[self.depth-1].as_ref().expect("ordered sorted build level");let(lo,hi,mid)=(top.lo as usize,top.hi as usize,top.mid());
            if top.key.is_some(){self.levels[self.depth]=Some(Level::new(mid+1,hi));self.depth+=1;}
            else if index<mid{self.levels[self.depth]=Some(Level::new(lo,mid));self.depth+=1;}
            else{let top=self.levels[self.depth-1].as_mut().expect("ordered sorted build level");top.key=Some(key);top.value=Some(value);break}
        }
        self.record().fed+=1;
    }
    /// ⏭️ Starts the join of the innermost completed node, if one is ready; its result belongs to [`Self::accept`].
    pub fn next_join(&mut self)->Option<UpdateCursor<V>>{
        let record=self.count.checked_sub(1).and_then(|index|self.records[index])?;
        if self.depth==record.base as usize||!self.levels[self.depth-1].as_ref().is_some_and(Level::ready){return None}
        self.depth-=1;let level=self.levels[self.depth].take().expect("ordered sorted build level");
        Some(OrderedMap::begin_join_shared(level.key.expect("ready key"),level.value.expect("ready value"),level.left,level.right))
    }
    /// 📤️ Hands one finished join to its parent level, or returns the finished root when the build is complete.
    pub fn accept(&mut self,result:OrderedMap<V>)->Option<OrderedMap<V>>{
        let record=*self.record();
        if self.depth==record.base as usize{assert!(record.fed==record.count,"ordered sorted build finished before every entry arrived");self.reserved-=record.height as usize;self.count-=1;self.records[self.count]=None;return Some(result)}
        let top=self.levels[self.depth-1].as_mut().expect("ordered sorted build level");
        if top.key.is_some(){top.right=result}else{top.left=result}
        None
    }
    /// 🧹️ Yields every owner of an abandoned build, innermost first, until none remains.
    pub fn take_piece(&mut self)->Option<BuildPiece<V>>{
        while self.depth>0{
            let level=self.levels[self.depth-1].as_mut().expect("ordered sorted build level");
            if !level.left.is_empty(){return Some(BuildPiece::Map(std::mem::take(&mut level.left)))}
            if !level.right.is_empty(){return Some(BuildPiece::Map(std::mem::take(&mut level.right)))}
            if let Some(key)=level.key.take(){return Some(BuildPiece::Key(key))}
            if let Some(value)=level.value.take(){return Some(BuildPiece::Value(value))}
            self.levels[self.depth-1]=None;self.depth-=1;
        }
        self.records=[None;BUILD_RECORDS];self.count=0;self.reserved=0;None
    }
    pub fn terminal_is_empty(&self)->bool{self.depth==0&&self.count==0}
}
impl<V> Drop for SortedBuildStack<V>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"ordered sorted build must finish or drain before drop")}}
