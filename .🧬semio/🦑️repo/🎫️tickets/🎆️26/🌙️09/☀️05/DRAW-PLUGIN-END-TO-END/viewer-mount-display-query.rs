/// 👁️ Lends the exact displayed picture only to the current render operation.
pub fn with_display_query<R>(render:AppRenderOperationContext,query:impl FnOnce(MountedSceneQuery<'_>)->R)->Option<R>{
 let captured=identity(render);
 let shell=MOUNTED.with(|registry|{
  let registry=registry.borrow();
  let instance=registry.instances[captured.instance as usize%INSTANCES]?;
  if !instance.identity.matches(captured){return None}
  Some(registry.shells[instance.visual?].clone())
 })?;
 let owner=shell.try_borrow().ok()?;
 let state=owner.as_ref()?;
 if state.identity.instance!=captured.instance{return None}
 Some(query(MountedSceneQuery{scene:state.visual.as_ref()?,source:state.identity,build:state.job_id}))
}
