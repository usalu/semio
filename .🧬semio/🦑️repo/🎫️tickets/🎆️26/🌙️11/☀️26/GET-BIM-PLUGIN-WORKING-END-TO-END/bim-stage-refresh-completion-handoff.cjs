const fs=require("fs"),assert=require("assert/strict");const p=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/",g=p+"🗑️generated/",sha=x=>Bun.SHA256.hash(x,"hex"),a=g+"bim-refresh-registry-identity-stage/",b=g+"bim-refresh-owner-key-1625-stage/",ar=fs.readFileSync(a+"review.json"),br=fs.readFileSync(b+"review.json");assert.equal(sha(ar),"1ba14c1cb08e45a2a100d4460f3c223f770fa99511f64d228a61d339d78c3434");assert.equal(sha(br),"863a73d10ba26846b8d32d97ce6aa8b98f5528ed465ca05a8f048d2357ba553f");const [nr,rr]=JSON.parse(ar).changes,mr=JSON.parse(br).changes[0];let n=fs.readFileSync(a+nr.after,"utf8"),r=fs.readFileSync(a+rr.after,"utf8"),m=fs.readFileSync(b+mr.after,"utf8");function sub(s,x,y){assert.equal(s.split(x).length,2,x);return s.replace(x,y)}
n=sub(n,"struct GlobalRefreshCompletion { registry:u64, version:u64, source:usize, installed:bool, returned:bool }","struct GlobalRefreshCompletion { registry:u64, version:u64, source:usize, installed:bool, returned:bool }\n/// 🧷️ A one-shot receipt whose validity requires its still-owned originating refresh.\n#[doc(hidden)]\npub struct OriginalSurfaceCompletion { owner:u64,proof:GlobalRefreshCompletion }");
let start=n.indexOf(" fn completed_global_source("),end=n.indexOf(" fn close_projection_cursor(",start);assert(start>=0&&end>start);
n=sub(n,"pub struct OriginalSurfaceRefresh{identity:","pub struct OriginalSurfaceRefresh{completion_owner:u64,identity:");
n=sub(n,"Self{identity:ManuallyDrop::new(None),","Self{completion_owner:0,identity:ManuallyDrop::new(None),");
start=n.indexOf(" fn completed_global_source(");end=n.indexOf(" fn close_projection_cursor(",start);
n=n.slice(0,start)+` fn matches_global_source(&self,proof:GlobalRefreshCompletion,registry:&SurfaceContexts,source:&Arc<ViewModel>,cx:&StepContext<'_>)->bool{
  GLOBAL_REFRESH_COMPLETION_ENABLED && !cx.is_cancelled() && self.ready() && self.scope.is_none() && !registry.leases_exhausted && proof.installed && proof.returned && registry.refresh_identity!=0 && proof.registry==registry.refresh_identity && proof.version==registry.version && proof.source==Arc::as_ptr(source) as usize && self.strong.as_ref().is_some_and(|parent|Arc::ptr_eq(&parent.0,source)) && self.identity.is_some()
 }
 /// 🧾️ Moves one funded completion only while its exact source and registry remain owned.
 pub fn take_global_completion(&mut self,registry:&SurfaceContexts,source:&Arc<ViewModel>,cx:&mut StepContext<'_>)->Result<Option<OriginalSurfaceCompletion>,OriginalTurnFailure>{
  self.validate(cx)?;let Some(proof)=self.completion else{return Ok(None)};
  if !self.matches_global_source(proof,registry,source,cx)||!paid(cx,demand::<(OriginalSurfaceCompletion,u64)>())?{return Ok(None)}
  let Some(owner)=super::next_refresh_identity()else{return Ok(None)};self.completion_owner=owner;
  Ok(self.completion.take().map(|proof|OriginalSurfaceCompletion{owner,proof}))
 }
 /// 🔎️ Revalidates a receipt against its original still-live refresh owner.
 pub fn validate_global_completion(&self,receipt:&OriginalSurfaceCompletion,registry:&SurfaceContexts,source:&Arc<ViewModel>,cx:&StepContext<'_>)->bool{
  self.validate(cx).is_ok() && receipt.owner!=0 && receipt.owner==self.completion_owner && self.matches_global_source(receipt.proof,registry,source,cx)
 }
`+n.slice(end);
r=sub(r,"pub use native::{OriginalSurfaceRefresh,OriginalSurfaceViewCapture,OriginalSurfaceViewRead};","pub use native::{OriginalSurfaceCompletion,OriginalSurfaceRefresh,OriginalSurfaceViewCapture,OriginalSurfaceViewRead};");
m=sub(m,"use semio_plugin_plugin_program::surface_context::OriginalSurfaceRefresh;","use semio_plugin_plugin_program::surface_context::{OriginalSurfaceCompletion,OriginalSurfaceRefresh};");
m=sub(m," refresh_key:Option<RefreshOwnerKey>,"," refresh_key:Option<RefreshOwnerKey>,refresh_completion:Option<OriginalSurfaceCompletion>,");
m=sub(m,"Ok(Some(Self{refresh_key:None,charged:0,","Ok(Some(Self{refresh_key:None,refresh_completion:None,charged:0,");
m=sub(m,"  if let Some(refresh)=self.refresh.as_mut(){if !refresh.close_step(cx)?","  if self.refresh_completion.is_some(){if !paid(cx,size_of::<Option<OriginalSurfaceCompletion>>())?{return Ok(false)}self.refresh_completion.take();return Ok(false)}\n  if let Some(refresh)=self.refresh.as_mut(){if !refresh.close_step(cx)?");
m=sub(m,"        if self.refresh_ready {\n            return Ok(true);\n        }","        if self.refresh_ready && !GLOBAL_REFRESH_OWNER_BINDING_ENABLED {\n            return Ok(true);\n        }");
m=sub(m,"        let expected=self.refresh_key;\n        self.refresh_ready = with_instances_turn_mut","        let expected=self.refresh_key;\n        let completion=&mut self.refresh_completion;\n        self.refresh_ready = with_instances_turn_mut");
let old=`            step_slice(cx, |cx| {
                if GLOBAL_REFRESH_OWNER_BINDING_ENABLED && Some(runtime.live_instance_key(instance_id)?)!=expected{return Err(refusal("original refresh owner changed before step"))}
                let advanced=refresh.advance(&mut instance.surface_contexts, &mut meta.view_state, cx)?;
                if GLOBAL_REFRESH_OWNER_BINDING_ENABLED && Some(runtime.live_instance_key(instance_id)?)!=expected{return Err(refusal("original refresh owner changed after step"))}
                Ok(advanced)
            })`;
let next=`            if GLOBAL_REFRESH_OWNER_BINDING_ENABLED {
                if let Some(receipt)=completion.as_ref(){
                    let source=meta.view_state.as_ref().ok_or_else(||refusal("original refresh completion source is absent"))?;
                    if !refresh.validate_global_completion(receipt,&instance.surface_contexts,source,cx){return Err(refusal("original refresh completion became stale"))}
                    return Ok(true)
                }
            }
            let advanced=step_slice(cx, |cx| {
                if GLOBAL_REFRESH_OWNER_BINDING_ENABLED && Some(runtime.live_instance_key(instance_id)?)!=expected{return Err(refusal("original refresh owner changed before step"))}
                let advanced=refresh.advance(&mut instance.surface_contexts, &mut meta.view_state, cx)?;
                if GLOBAL_REFRESH_OWNER_BINDING_ENABLED && Some(runtime.live_instance_key(instance_id)?)!=expected{return Err(refusal("original refresh owner changed after step"))}
                Ok(advanced)
            })?;
            if !GLOBAL_REFRESH_OWNER_BINDING_ENABLED || !advanced{return Ok(advanced)}
            let Some(source)=meta.view_state.as_ref()else{return Ok(false)};
            let receipt=refresh.take_global_completion(&instance.surface_contexts,source,cx)?;
            if Some(runtime.live_instance_key(instance_id)?)!=expected{return Err(refusal("original refresh owner changed at completion"))}
            if let Some(receipt)=receipt{*completion=Some(receipt);return Ok(true)}
            Ok(false)`;
m=sub(m,old,next);
const out=g+"bim-refresh-completion-handoff-stage/";fs.mkdirSync(out,{recursive:true});let changes=[];for(let [row,text] of [[nr,n],[rr,r],[mr,m]]){let after=sha(text);fs.writeFileSync(out+after,text);changes.push({path:row.path,before:row.after,after,source:"object",stage:"host"})}let result=JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes,nativePin:"94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01"},null,2)+"\n";fs.writeFileSync(out+"review.json",result);console.log(JSON.stringify({pin:sha(result),changes:changes.map(x=>x.after)}));