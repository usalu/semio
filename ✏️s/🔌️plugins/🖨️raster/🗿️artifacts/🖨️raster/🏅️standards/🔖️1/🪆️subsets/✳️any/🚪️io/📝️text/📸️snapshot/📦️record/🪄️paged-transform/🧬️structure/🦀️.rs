//! 🌲 Retained construction of the Raster layer forest.
#[path = "🔣️values/🦀️.rs"]
mod values;

use super::{fixed, funded, paid, progress};
use super::super::{index, RasterNativeLayer, RasterNativeValue, RasterNativeItem, RasterNativeMember, RasterNativeParameter};
use crate::{RasterLayerNode, RasterOwnedMap};
use semio_framework_value::{DslValue, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_dsl_record::receiving::owned::allocate_empty_vec;
use std::mem::size_of;
use values::RasterPagedValues;

#[derive(semio_framework_value::RetireOwned)]
pub(super) struct RasterPagedStructure {
 values: RasterPagedValues,
 intrinsic: Vec<Option<DslValue>>,
 rows: Vec<RasterNativeLayer>,
 counts: Vec<usize>,
 children: Vec<Vec<RasterLayerNode>>,
 roots: Vec<RasterLayerNode>,
 current: Option<RasterNativeLayer>,
 params: RasterOwnedMap<DslValue>,
 count: usize,
 root_count: usize,
 cursor: usize,
 phase: u8,
 parameter_ordered: bool,
}

impl RasterPagedStructure {
 pub(super) fn new(rows:Vec<RasterNativeLayer>, values:Vec<RasterNativeValue>, items:Vec<RasterNativeItem>, members:Vec<RasterNativeMember>) -> Self {
  let count=rows.len();
  Self { values:RasterPagedValues::new(values,items,members), intrinsic:Vec::new(), rows, counts:Vec::new(), children:Vec::new(), roots:Vec::new(), current:None, params:RasterOwnedMap::new(), count, root_count:0, cursor:0, phase:0, parameter_ordered:false }
 }
 pub(super) fn is_ready(&self)->bool { self.phase==15 }
 pub(super) fn take_ready(&mut self)->Vec<RasterLayerNode> { if self.is_ready() { std::mem::take(&mut self.roots) } else { Vec::new() } }
 fn parameter_comparison(&self) -> Option<(&str, &str)> {
  if self.phase != 10 || self.parameter_ordered { return None; }
  let previous = self.params.entry_at(self.params.len().saturating_sub(1))?.0;
  let next = &self.current.as_ref()?.parameters.last()?.key;
  Some((previous, next))
 }
 pub(super) fn select_work(&self,available:u64)->Result<u64,ValueError> {
  if self.phase==0 && !self.values.is_ready() { return self.values.select_work(available); }
  if let Some((previous, next)) = self.parameter_comparison() {
   return Ok((previous.len().min(next.len()).saturating_sub(self.cursor).clamp(1, 32768) as u64).min(available.max(1)));
  }
  Ok(if self.parameter_ordered && self.phase == 10 { crate::RASTER_OWNED_MAP_CAPACITY as u64 } else { u64::from(!self.is_ready()) })
 }
 fn metadata_bytes() -> usize {
  size_of::<Self>() + 2 * size_of::<RasterNativeLayer>() + 2 * size_of::<RasterLayerNode>()
 }
 pub(super) fn demand(&self,body:usize)->Result<RetirementDemand,ValueError> {
  if self.phase==0 && !self.values.is_ready() { return self.values.demand(body); }
  let capacity_bytes=match self.phase {
   1=>self.count.checked_mul(size_of::<usize>()),
   4=>self.count.checked_mul(size_of::<Vec<RasterLayerNode>>()),
   5 if self.cursor<self.count=>self.counts[self.cursor].checked_mul(size_of::<RasterLayerNode>()),
   6=>self.root_count.checked_mul(size_of::<RasterLayerNode>()),
   10 if self.parameter_ordered && self.current.as_ref().is_some_and(|row| !row.parameters.is_empty()) && self.params.append_page_required()=>Some(RasterOwnedMap::<DslValue>::conservative_page_credit_bytes()),
   _=>Some(0),
  }.ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"Raster layer capacity overflow"))?;
  let metadata = Self::metadata_bytes();
  let copy = self.parameter_comparison().map_or(0, |(previous, next)| {
   previous.len().min(next.len()).saturating_sub(self.cursor).min(body.saturating_sub(metadata)).min(32768)
  });
  let release_bytes = if self.phase == 11 {
   let row = self.current.as_ref().expect("Raster layer row is resident");
   row.kind.capacity() + row.parameters.capacity() * size_of::<RasterNativeParameter>()
  } else { 0 };
  Ok(RetirementDemand{capacity_bytes, release_bytes, ..fixed(metadata + copy)})
 }
 pub(super) fn step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError> {
  if self.phase==0 && !self.values.is_ready() { return self.values.step(effect); }
  if self.is_ready() { return Ok(Default::default()); }
  let demand=self.demand(effect.grant().maximum_copy_bytes)?;
  if !funded(effect,demand,1)? { return Ok(Default::default()); }
  if let Some((previous, next)) = self.parameter_comparison() {
   let copy = (demand.copy_bytes - Self::metadata_bytes()).min(usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX));
   let end = self.cursor + copy;
   let at_end = end == previous.len().min(next.len());
   if copy == 0 && !at_end { return Ok(Default::default()); }
   paid(effect, copy.max(1) as u64)?;
   let observed = progress(fixed(Self::metadata_bytes() + copy));
   match previous.as_bytes()[self.cursor..end].cmp(&next.as_bytes()[self.cursor..end]) {
    std::cmp::Ordering::Less => self.parameter_ordered = true,
    std::cmp::Ordering::Greater => return Err(invalid("Raster parameter native key order").with_retained_progress(observed)),
    std::cmp::Ordering::Equal if at_end && previous.len() < next.len() => self.parameter_ordered = true,
    std::cmp::Ordering::Equal if at_end => return Err(invalid("Raster parameter native key order").with_retained_progress(observed)),
    std::cmp::Ordering::Equal => self.cursor = end,
   }
   if self.parameter_ordered { self.cursor = 0; }
   return Ok(observed);
  }
  let work = self.select_work(effect.remaining_work_units()?)?;
  if !funded(effect, demand, work)? { return Ok(Default::default()); }
  paid(effect, work)?;
  let mut result=progress(demand);
  result.retained_capacity_bytes = 0;
  result.released_bytes = 0;
  let action=(||->Result<(),ValueError>{
   match self.phase {
    0=>{self.intrinsic=self.values.take_ready().ok_or_else(||ValueError::invariant("Raster values are not ready"))?;self.phase=1;}
    1=>{self.counts=allocate_empty_vec(self.count,effect.actual())?;result.retained_capacity_bytes=self.counts.capacity()*size_of::<usize>();self.phase=2;}
    2 if self.cursor<self.count=>{self.counts.push(0);self.cursor+=1;}
    2=>{self.cursor=0;self.phase=3;}
    3 if self.cursor<self.count=>{
     let row=&self.rows[self.cursor];
     let count=if let Some(parent)=row.parent {
      let parent=index(parent,self.count)?;
      if parent>=self.cursor || self.rows[parent].kind!="group" {return Err(invalid("Raster layer parent ownership"))}
      &mut self.counts[parent]
     } else {&mut self.root_count};
     if usize::try_from(row.ordinal).map_err(|_|invalid("Raster native ordinal exceeds the platform word"))?!=*count {return Err(invalid("Raster layer forest order"))}
     *count=count.checked_add(1).ok_or_else(||invalid("Raster layer count overflow"))?;
     self.cursor+=1;
    }
    3=>{self.cursor=0;self.phase=4;}
    4=>{self.children=allocate_empty_vec(self.count,effect.actual())?;result.retained_capacity_bytes=self.children.capacity()*size_of::<Vec<RasterLayerNode>>();self.phase=5;}
    5 if self.cursor<self.count=>{let v=allocate_empty_vec(self.counts[self.cursor],effect.actual())?;result.retained_capacity_bytes=v.capacity()*size_of::<RasterLayerNode>();self.children.push(v);self.cursor+=1;}
    5=>{self.cursor=0;self.phase=6;}
    6=>{self.roots=allocate_empty_vec(self.root_count,effect.actual())?;result.retained_capacity_bytes=self.roots.capacity()*size_of::<RasterLayerNode>();self.phase=7;}
    7=>{
     self.current=self.rows.pop();
     self.cursor=0;
     self.phase=if self.current.is_some(){8}else{12};
    }
    8=>{
     let row=self.current.as_ref().unwrap();
     let i=self.rows.len();
     if self.cursor<self.children[i].len()/2 {
      let n=self.children[i].len();self.children[i].swap(self.cursor,n-self.cursor-1);self.cursor+=1;
     } else {self.cursor=0;self.phase=9;}
     if row.kind!="group" && !self.children[i].is_empty(){return Err(invalid("Raster non-group children"))}
    }
    9=>{
     let row=self.current.as_mut().unwrap();
     if self.cursor<row.parameters.len()/2 {let n=row.parameters.len();row.parameters.swap(self.cursor,n-self.cursor-1);self.cursor+=1;}
     else {self.cursor=0;self.phase=10;}
    }
    10=>{
     let row=self.current.as_mut().unwrap();
     if row.kind!="adjustment" && !row.parameters.is_empty(){return Err(invalid("Raster layer variant fields"))}
     if row.parameters.len()+self.params.len()>crate::RASTER_OWNED_MAP_CAPACITY{return Err(invalid("Raster parameter capacity"))}
     if row.parameters.is_empty(){self.phase=11;}
     else if !self.parameter_ordered { self.parameter_ordered = true; }
     else if self.params.append_page_required(){
      if effect.actual().is_some(){return Err(ValueError::invariant("Raster allocation marker occupied"))}
      *effect.actual()=Some(0);
      self.params.admit_one_page().map_err(invalid)?;
      *effect.actual()=Some(demand.capacity_bytes);
      result.retained_capacity_bytes = demand.capacity_bytes;
     } else {
      let parameter=row.parameters.last().unwrap();
      let value_index=index(parameter.root,self.intrinsic.len())?;
      if self.intrinsic[value_index].is_none(){return Err(invalid("Raster multiply owned parameter"))}
      let RasterNativeParameter { key, root } = row.parameters.pop().expect("Raster parameter is resident");
      let value = self.intrinsic[value_index].take().expect("Raster parameter value is resident");
      if let Err(rejected) = self.params.append_prechecked(key, value) {
       row.parameters.push(RasterNativeParameter { key: rejected.key, root });
       self.intrinsic[value_index] = Some(rejected.value);
       return Err(invalid(rejected.reason));
      }
      self.parameter_ordered = false;
     }
    }
    11=>{
     let row=self.current.as_ref().unwrap();
     match row.kind.as_str() {
      "pixel" if row.adjustment.is_none() && row.parameters.is_empty()=>{},
      "group" if row.width.is_none() && row.height.is_none() && row.image.is_none() && row.content.is_none() && row.adjustment.is_none() && row.parameters.is_empty()=>{},
      "adjustment" if row.width.is_none() && row.height.is_none() && row.image.is_none() && row.content.is_none() && row.style.is_none() && row.mask.is_none() && row.adjustment.is_some()=>{},
      "pixel"|"group"|"adjustment"=>return Err(invalid("Raster layer variant fields")),
      _=>return Err(invalid("Raster layer native variant")),
     }
     let parent = row.parent.map(|parent| index(parent, self.count)).transpose()?;
     let blend_mode:crate::RasterBlendMode=row.blend.parse().map_err(invalid)?;
     let row=self.current.take().unwrap();
     let node=match row.kind.as_str(){
      "pixel"=>{
       RasterLayerNode::Pixel{id:row.id,name:row.name,visible:row.visible,locked:row.locked,clipping:row.clipping, alpha_locked: row.alpha_locked,opacity:row.opacity,blend_mode,transform:row.transform,mask:row.mask,width:row.width,height:row.height,image_key:row.image, content:row.content, style:row.style}
      }
      "group"=>{
       RasterLayerNode::Group{id:row.id,name:row.name,visible:row.visible,locked:row.locked,clipping:row.clipping,opacity:row.opacity,blend_mode,transform:row.transform,mask:row.mask,children:std::mem::take(&mut self.children[self.rows.len()]),style:row.style}
      }
      "adjustment"=>{
       RasterLayerNode::Adjustment{id:row.id,name:row.name,visible:row.visible,locked:row.locked,clipping:row.clipping,opacity:row.opacity,blend_mode,transform:row.transform,adjustment_kind:row.adjustment.expect("Raster adjustment kind is validated"),params:std::mem::take(&mut self.params)}
      }
      _=>unreachable!("Raster layer variant was validated"),
     };
     if let Some(parent)=parent {self.children[parent].push(node)} else {self.roots.push(node)}
     result.released_bytes = demand.release_bytes;
     self.phase=7;
    }
    12 if self.cursor<self.roots.len()/2=>{let n=self.roots.len();self.roots.swap(self.cursor,n-self.cursor-1);self.cursor+=1;}
    12=>{self.cursor=0;self.phase=13;}
    13 if self.cursor<self.intrinsic.len()=>{if self.intrinsic[self.cursor].is_some(){return Err(invalid("Raster orphan intrinsic value"))}self.cursor+=1;}
    13=>{self.phase=15;}
    _=>return Err(ValueError::invariant("Raster structure phase")),
   }
   Ok(())
  })();
  action.map_err(|error|error.with_retained_progress(result))?;
  Ok(result)
 }
}

fn invalid(message: &'static str) -> ValueError {
 ValueError::literal(ValueRefusalKind::InvalidValue, message)
}
