const fs=require("fs"),assert=require("assert/strict");const p=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/",g=p+"🗑️generated/",parent=g+"bim-pane-disabled-boundary-source-early-successor/",older=g+"bim-pane-poll-app-scheduler-stage/",root="/Users/ueli/.l/1924/c/50f9495726ce/",sha=x=>Bun.SHA256.hash(x,"hex"),pr=fs.readFileSync(parent+"review.json"),or=fs.readFileSync(older+"review.json");assert.equal(sha(pr),"bbe4ba8dcbe6ca66e41ac9a080b0dce5151bd6bc4788ff2adae13afc1b72e668");let pc=JSON.parse(pr).changes,oc=JSON.parse(or).changes;const suffixes=["🪟️window/🫧️transient/🦀️.rs","⚛️reactor/🔌️app/🦀️.rs","🧵️instance/🔌️plugin-app-impl/🦀️.rs","🧾️typed-operations/🦀️.rs"];let rows=suffixes.map(q=>{let old=oc.find(r=>r.path.endsWith(q));assert(old,q);let current=pc.find(r=>r.path===old.path),src=current?fs.readFileSync(parent+current.after,"utf8"):fs.readFileSync(root+old.path,"utf8");if(current)assert.equal(sha(src),current.after);return {path:old.path,before:sha(src),src,old:fs.readFileSync(older+old.after,"utf8")}});function sub(s,a,b){assert.equal(s.split(a).length,2,a);return s.replace(a,b)}function slice(s,a,b){let i=s.indexOf(a),j=s.indexOf(b,i);assert(i>=0&&j>i,a);return s.slice(i,j)}
let t=rows[0].src,o=rows[0].old;
t=sub(t,"    fn mount_pane(&mut self, window_id: &str, epoch: NonZeroU64) -> bool;","    fn mount_pane(&mut self, window_id: &str, epoch: NonZeroU64) -> bool;\n    fn mount_existing_pane(&mut self, window_id: &str, epoch: NonZeroU64) -> bool;\n    fn pane_lookup_work(&self) -> u64;");
let ins=slice(o,"    fn pane_lookup_work(&self) -> u64 {","    fn retire_pane(&mut self, window_id: &str, epoch: NonZeroU64) -> bool {");t=sub(t,"    fn retire_pane(&mut self, window_id: &str, epoch: NonZeroU64) -> bool {",ins+"    fn retire_pane(&mut self, window_id: &str, epoch: NonZeroU64) -> bool {");
let enums=slice(o,"/// 🚦️ Internal lifecycle fence action", "/// 🗂️ Runtime registry of heterogeneous window-owned transient schemas.");if(!enums.includes("PanePollFenceAction"))throw Error("bad enum");t=sub(t,"/// 🗂️ Runtime registry of heterogeneous window-owned transient schemas.",enums+"/// 🗂️ Runtime registry of heterogeneous window-owned transient schemas.");
let fence=slice(o,"    /// 🧱️ Applies an already authenticated, exact-scoped fact", "    /// 🌱️ Binds an existing pane partition");t=sub(t,"    /// 🌱️ Binds an existing pane partition",fence+"    /// 🌱️ Binds an existing pane partition");rows[0].src=t;
let app=rows[1].src,ao=rows[1].old,types=slice(ao,"/// 🪟️ A bounded pane fence operation","#[dyn_enum(delegate)]");app=sub(app,"#[dyn_enum(delegate)]",types+"#[dyn_enum(delegate)]");app=sub(app,"pub trait PluginApp: Send + 'static {","pub trait PluginApp: Send + 'static {\n    /// 🧱️ Advances one authenticated pane fence; unknown apps fail closed.\n    fn pane_poll_fence(&mut self, _request: &PanePollRequest<'_>, _cx: &mut StepContext<'_>) -> Result<PanePollOutcome, OriginalTurnFailure> { Ok(PanePollOutcome::Rejected) }");rows[1].src=app;
let impl=rows[2].src,io=rows[2].old,fn=slice(io,"    fn pane_poll_fence(&mut self, request:", "    fn document_query(");impl=sub(impl,"    fn document_query(",fn+"    fn document_query(");rows[2].src=impl;
let typed=rows[3].src;
const helper=`/// 🔒️ The dispatcher keeps the Worker ingress disabled until exact scope and settlement are owned.
const PANE_POLL_OWNER_SEAM_ENABLED:bool=false;
/// 🧱️ Borrows the exact already-held native key before one bounded existing-pane fence.
pub fn try_owned_pane_poll_fence<PA:PluginApp>(
 runtime:&PluginRuntime<PA>,owner:semio_plugin_reactor_lifecycle::instance_lifetime::NativeCloseKey,
 request:&semio_plugin_reactor_app::PanePollRequest<'_>,cx:&mut semio_framework_job::StepContext<'_>,
)->Result<semio_plugin_reactor_app::PanePollOutcome,semio_framework_job::OriginalTurnFailure>{
 use semio_plugin_reactor_app::PanePollOutcome;
 if !PANE_POLL_OWNER_SEAM_ENABLED || request.transition_sequence==0 || owner.lifetime()!=request.lifetime{return Ok(PanePollOutcome::Rejected)}
 if cx.is_cancelled()||cx.should_yield(){return Ok(PanePollOutcome::Pending)}
 let Ok(live)=runtime.live_instance_key(request.lifetime.instance_id)else{return Ok(PanePollOutcome::Pending)};
 if live!=owner{return Ok(PanePollOutcome::Rejected)}
 let cell=runtime_instance_cell(runtime,request.lifetime.instance_id)?;
 if std::sync::Arc::as_ptr(&cell) as usize!=owner.allocation{return Ok(PanePollOutcome::Rejected)}
 let mut active=match cell.instance.try_lock(){Ok(active)=>active,Err(std::sync::TryLockError::WouldBlock)=>return Ok(PanePollOutcome::Pending),Err(std::sync::TryLockError::Poisoned(_))=>return Err(plugin_internal_fault("pane poll app owner is poisoned").into())};
 let Ok(current)=runtime.live_instance_key(request.lifetime.instance_id)else{return Ok(PanePollOutcome::Pending)};
 if current!=owner{return Ok(PanePollOutcome::Rejected)}
 active.app.pane_poll_fence(request,cx)
}

`;
typed=sub(typed,"impl PluginExchangeOutput{",helper+"impl PluginExchangeOutput{");rows[3].src=typed;
let out=g+"bim-pane-owned-fence-seam-stage/";fs.mkdirSync(out,{recursive:true});let changes=[];for(let row of rows){let after=sha(row.src);fs.writeFileSync(out+after,row.src);changes.push({path:row.path,before:row.before,after,source:"object",stage:"host"})}let result=JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes,nativePin:"94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01"},null,2)+"\n";fs.writeFileSync(out+"review.json",result);console.log(JSON.stringify({pin:sha(result),changes:changes.map(z=>({before:z.before,after:z.after}))}));