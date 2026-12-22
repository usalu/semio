//! 📖️ A funded bounded window lends JPEG parser bytes from the original page owner.
use super::*;
impl JpegDecodeJob{
 pub(super) fn pending_source_window(&self)->bool{if self.paged_source.is_none()||!matches!(self.phase,"markers"|"tables"|"entropy"){return false}let width=match self.phase{"markers"=>19,"tables"=>2,"entropy"=>10,_=>0};let need=self.source_len().saturating_sub(self.at).min(width);if need==0{return false}self.at<self.cache_start||self.at.saturating_add(need)>self.cache_start.saturating_add(self.cache_len)}
 pub(super) fn source_window_turn(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(),JpegDecodeError>{
  if self.cache_start!=self.at{self.cache_start=self.at;self.cache_len=0}let offset=self.cache_start+self.cache_len;let source=self.paged_source.as_ref().ok_or(JpegDecodeError::Incomplete)?;let path=source.retained_bytes().get_source_work_demand(offset).map_err(|_|invalid("JPEG source path refused"))?;Self::record(effect,path)?;self.work=self.work.saturating_add(path);let fragment=source.contiguous_at(offset).ok_or_else(||invalid("Truncated JPEG source"))?;let count=fragment.len().min(32-self.cache_len);Self::record(effect,count as u64)?;self.work=self.work.saturating_add(count as u64);self.cache[self.cache_len..self.cache_len+count].copy_from_slice(&fragment[..count]);self.cache_len+=count;self.last_items=1;self.last_copy=count;Ok(())
 }
}
