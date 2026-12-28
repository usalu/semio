//! 📏️ The scaled export: composited bands pass through [`ScaledBands`] before the row encoder reads them.
use super::*;
use semio_framework_pixels_export_scale::{Feed,ScaleError,ScaleRequest,ScaledBands};

impl ImageExportWork{
 /// 🗂️ Work for an export to `format` at the size `request` names.
 pub fn scaled(format:ImageExportFormat,request:ScaleRequest)->Self{let mut work=Self::of(format);work.request=request;work}
 /// 📐️ Decides the destination once the first band names the canvas; `true` when the export is resampled.
 pub(super) fn plan_scale(&mut self)->Result<bool,ValueError>{
  let Some((width,height,..))=self.composite.as_ref().unwrap().band() else{return Err(fault("raster.export-phase"))};
  let Some(size)=self.request.resolve(width,height).map_err(|error|fault(match error{ScaleError::Invalid=>"raster.export.scale-invalid",ScaleError::TooLarge=>"raster.export.scale-too-large",ScaleError::TooSmall=>"raster.export.scale-too-small"}))? else{return Ok(false)};
  self.scale=Some(ScaledBands::new((width,height),size,self.request.filter()).map_err(|_|fault("raster.export-phase"))?);
  Ok(true)
 }
 pub(super) fn scale_buffer_bytes(&self)->usize{self.scale.as_ref().map_or(0,|scale|scale.held_capacity()+scale.output_capacity())}
 /// 🏛️ Reserves the held source rows and the destination window.
 pub(super) fn reserve_scale(&mut self)->Result<usize,ValueError>{
  let(Some(scale),Some(data))=(self.scale.as_ref(),self.data.as_mut()) else{return Err(fault("raster.export-phase"))};
  let refused=|_|fault("raster.export-page-allocation-refused");
  data.held.try_reserve_exact(scale.held_capacity()).map_err(refused)?;
  data.scaled.try_reserve_exact(scale.output_capacity()).map_err(refused)?;
  Ok(data.held.capacity()+data.scaled.capacity())
 }
 /// 👣️ Takes source rows or resamples one bounded part of the current destination window.
 pub(super) fn scale_turn(&mut self,units:usize)->Result<(),ValueError>{
  let(Some(scale),Some(data),Some(composite))=(self.scale.as_mut(),self.data.as_mut(),self.composite.as_mut()) else{return Err(fault("raster.export-phase"))};
  let Some((_,_,first,rows))=composite.band() else{return Err(fault("raster.export-phase"))};
  match scale.feed(first,rows,&mut data.held).map_err(|_|fault("raster.export-phase"))?{
   Feed::NextSourceBand=>{composite.next_band();self.phase=2;}
   Feed::Step=>if scale.step(&data.held,&mut data.scaled,units).map_err(|_|fault("raster.export-phase"))?{self.phase=3;}
  }
  Ok(())
 }
}
