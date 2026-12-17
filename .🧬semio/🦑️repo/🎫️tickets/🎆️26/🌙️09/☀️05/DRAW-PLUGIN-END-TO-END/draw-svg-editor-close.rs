 fn begin_close(&mut self){self.closing=true;}
 fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
  use semio_framework_job::InteractiveJobCloseStep;
  if !self.closing{return Ok(InteractiveJobCloseStep::Blocked);}
  let Some(owner)=self.job.as_mut() else{return Ok(InteractiveJobCloseStep::Complete{progress:Default::default()});};
  if owner.terminal_is_empty(){return Ok(InteractiveJobCloseStep::Complete{progress:Default::default()});}
  let body=cx.retained_grant().maximum_copy_bytes;let demand=owner.next_demand(body)?;
  let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.step(body,effect))?;
  Ok(if owner.terminal_is_empty(){InteractiveJobCloseStep::Complete{progress:step.progress()}}else{step})
 }
 fn next_close_copy_byte_demand(&self)->Result<usize,semio_framework_value::ValueError>{self.job.as_ref().map_or(Ok(0),|owner|owner.next_copy_byte_demand())}
 fn next_close_capacity_byte_demand(&self,copy:usize)->Result<usize,semio_framework_value::ValueError>{self.job.as_ref().map_or(Ok(0),|owner|owner.next_capacity_byte_demand(copy))}
 fn next_close_release_byte_demand(&self)->Result<usize,semio_framework_value::ValueError>{self.job.as_ref().map_or(Ok(0),|owner|owner.next_release_byte_demand())}
 fn next_close_depth_demand(&self)->Result<usize,semio_framework_value::ValueError>{self.job.as_ref().map_or(Ok(0),|owner|owner.next_depth_demand())}
 fn terminal_frame_release_bytes(&self)->Option<usize>{(self.closing&&self.job.as_ref().is_none_or(|owner|owner.terminal_is_empty())).then_some(size_of::<Self>())}
 fn terminal_is_empty(&self)->bool {self.closing&&self.job.as_ref().is_none_or(|owner|owner.terminal_is_empty())}
