//! 🪡️ Paid paged element selection joins one scalar header with one scoped lookup.
use semio_framework_value::{RetainedAllocationEffect,RetainedWorkOutcome,ValueError};
use semio_framework_value::retained_clone::RetainedCloneStep;
use semio_framework_value_persistent::list::PagedList;
use super::{header::PagedPairHeader,pair::paged_pair};

/// 🧳️ The parent retains both immutable original source loans until the header closes.
pub struct PagedPairFrontier{header:PagedPairHeader}
impl PagedPairFrontier{
 pub const fn new()->Self{Self{header:PagedPairHeader::new()}}
 pub fn open<T,const N:usize>(&mut self,left:&PagedList<T,N>,right:&PagedList<T,N>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep,ValueError>{self.header.open(left,right,effect)}
 pub fn advance<T,R,const N:usize>(&mut self,left:&PagedList<T,N>,right:&PagedList<T,N>,index:usize,effect:&mut RetainedAllocationEffect<'_>,receive:impl for<'a> FnOnce(&'a T,&'a T,&mut RetainedAllocationEffect<'_>)->Result<R,ValueError>)->RetainedWorkOutcome<Option<R>,ValueError>{
  if let Err(error)=self.header.verify(left,right,effect){return RetainedWorkOutcome{result:Err(error),work:0}}
  paged_pair(left,right,index,effect,receive)
 }
 pub fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep,ValueError>{self.header.close(effect)}
 pub fn terminal_is_empty(&self)->bool{self.header.terminal_is_empty()}
}
