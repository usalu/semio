use std::ops::{Index,IndexMut};
use std::sync::atomic::{AtomicUsize,Ordering};
static ALLOCATED:AtomicUsize=AtomicUsize::new(0);
static RELEASED:AtomicUsize=AtomicUsize::new(0);
static LARGEST:AtomicUsize=AtomicUsize::new(0);
const PAGE:usize=4096;
const BACKING_CEILING:usize=1_048_576;
struct ComponentPages<T:Copy>{pages:Vec<Vec<T>>,length:usize,capacity:usize,table_bytes:usize}
impl<T:Copy> ComponentPages<T>{
 fn new()->Self{Self{pages:Vec::new(),length:0,capacity:0,table_bytes:0}}
 fn page_items()->usize{(PAGE/std::mem::size_of::<T>()).max(1)}
 fn page_count(target:usize)->usize{target.div_ceil(Self::page_items())}
 fn next_allocation(&self,target:usize)->usize{
  let count=Self::page_count(target);
  if self.pages.capacity()<count {return count*std::mem::size_of::<Vec<T>>()}
  if self.capacity<target {(target-self.capacity).min(Self::page_items())*std::mem::size_of::<T>()}else{0}
 }
 fn account(bytes:usize){assert!(bytes<=BACKING_CEILING);ALLOCATED.fetch_add(bytes,Ordering::Relaxed);LARGEST.fetch_max(bytes,Ordering::Relaxed);}
 fn reserve_one(&mut self,target:usize)->Result<bool,()> {
  let count=Self::page_count(target);
  if self.pages.capacity()<count {
   let expected=count*std::mem::size_of::<Vec<T>>();if expected>BACKING_CEILING{return Err(())}
   self.pages.try_reserve_exact(count-self.pages.len()).map_err(|_|())?;
   assert_eq!(self.pages.capacity(),count);self.table_bytes=self.pages.capacity()*std::mem::size_of::<Vec<T>>();Self::account(self.table_bytes);return Ok(false)
  }
  if self.capacity<target {
   let count=(target-self.capacity).min(Self::page_items());let mut page=Vec::new();page.try_reserve_exact(count).map_err(|_|())?;
   assert_eq!(page.capacity(),count);let bytes=page.capacity()*std::mem::size_of::<T>();Self::account(bytes);self.capacity+=page.capacity();self.pages.push(page);return Ok(false)
  }
  Ok(true)
 }
 fn len(&self)->usize{self.length}
 fn capacity(&self)->usize{self.capacity}
 fn allocated_bytes(&self)->usize{self.table_bytes+self.capacity*std::mem::size_of::<T>()}
 fn push(&mut self,value:T){assert!(self.length<self.capacity);let i=self.length/Self::page_items();self.pages[i].push(value);self.length+=1;}
 fn resize(&mut self,target:usize,value:T){assert!(target>=self.length&&target<=self.capacity);while self.length<target{self.push(value)}}
 fn close_one(&mut self,maximum:usize)->Option<usize>{
  if let Some(page)=self.pages.last(){let bytes=page.capacity()*std::mem::size_of::<T>();if bytes>maximum{return None}let page=self.pages.pop().unwrap();self.length=self.length.saturating_sub(page.len());self.capacity-=page.capacity();drop(page);RELEASED.fetch_add(bytes,Ordering::Relaxed);return Some(bytes)}
  if self.table_bytes>0{let bytes=self.table_bytes;if bytes>maximum{return None}self.pages=Vec::new();self.table_bytes=0;RELEASED.fetch_add(bytes,Ordering::Relaxed);return Some(bytes)}
  Some(0)
 }
}
impl<T:Copy> Index<usize> for ComponentPages<T>{type Output=T;fn index(&self,index:usize)->&T{assert!(index<self.length);&self.pages[index/Self::page_items()][index%Self::page_items()]}}
impl<T:Copy> IndexMut<usize> for ComponentPages<T>{fn index_mut(&mut self,index:usize)->&mut T{assert!(index<self.length);&mut self.pages[index/Self::page_items()][index%Self::page_items()]}}
impl<T:Copy> Drop for ComponentPages<T>{fn drop(&mut self){assert!(std::thread::panicking()||self.pages.is_empty()&&self.table_bytes==0,"pages require measured incremental close")}}
