 pub fn advance_prefix<W:?Sized>(&mut self,work:&W,target:&mut[MaybeUninit<u8>],read:fn(&W,usize)->Option<u8>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,continue_work:&mut dyn FnMut()->bool)->Result<RetainedCloneStep,ValueError>{
  if self.original!=Some(Self::binding(work,target))||self.complete||self.written>=48{return Err(Self::invalid())}
  let grant=effect.grant();if grant.maximum_items==0||grant.maximum_copy_bytes==0||grant.maximum_depth==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
  if self.written>=target.len(){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"checkpoint capture exceeds its original fixed target extent"))}
  let maximum=(48-self.written).min(target.len()-self.written).min(grant.maximum_items).min(grant.maximum_copy_bytes).min(effect.remaining_work_units()? as usize);
  let mut count=0;while count<maximum&&continue_work(){let performed=effect.performed(1).map_err(|error|error.with_retained_progress(RetainedCloneProgress{copied_items:count,copied_bytes:count,..Default::default()}))?;if !performed{break}let byte=self.byte(work,read).ok_or_else(||Self::invalid().with_retained_progress(RetainedCloneProgress{copied_items:count,copied_bytes:count,..Default::default()}))?;target[self.written].write(byte);self.written+=1;count+=1;}
  Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:count,copied_bytes:count,..Default::default()}))
 }
