const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process');
const t=__dirname,g=path.join(t,'🗑️generated','cancel-mark');
const parent='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/📮️requests/🦀️.rs';
const child='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/📮️requests/🎯️cancel-exact/🦀️.rs';
const before=fs.readFileSync(path.join(g,'parent-after.rs'),'utf8');
function replace(source,old,next){if(source.split(old).length!==2)throw Error('Ambiguous anchor '+old);return source.replace(old,next)}
let after=replace(before,'pub use retained::SharedRequestReceiver;','pub use retained::SharedRequestReceiver;\n#[path = "🎯️cancel-exact/🦀️.rs"]\nmod cancel_exact;');
after=replace(after,'    Shared { sender: retained::SharedRequestSender, partial: Vec<u8> },','    Shared { sender: retained::SharedRequestSender, partial: Vec<u8>, cancel_partial: Option<semio_framework_value::retirement::controlled::ControlledRetirement<Vec<u8>>> },');
after=after.replaceAll('Slot::Shared { sender, partial: Vec::new() }','Slot::Shared { sender, partial: Vec::new(), cancel_partial: None }');
after=replace(after,'Some(Slot::Shared { sender, partial }) if partial.is_empty()','Some(Slot::Shared { sender, partial, cancel_partial }) if partial.is_empty() && cancel_partial.is_none() && sender.cancellation_requested() == Some(None)');
after=replace(after,'pub fn take_pending_partial(&self,id:RequestId)->Option<Vec<u8>>{match &mut self.inner.borrow_mut().get_mut(id.0)?.value{Slot::Pending{partial,..}|Slot::Shared{partial,..}=>Some(std::mem::take(partial)),_=>None}}','pub fn take_pending_partial(&self,id:RequestId)->Option<Vec<u8>>{match &mut self.inner.borrow_mut().get_mut(id.0)?.value{Slot::Pending{partial,..}=>Some(std::mem::take(partial)),Slot::Shared{sender,partial,cancel_partial} if cancel_partial.is_none() && sender.cancellation_requested()==Some(None)=>Some(std::mem::take(partial)),_=>None}}');
after=replace(after,'if let Slot::Shared{sender,partial}=&mut entry.value {\n            if !partial.is_empty() || !sender.receive(result)', 'if let Slot::Shared{sender,partial,cancel_partial}=&mut entry.value {\n            if cancel_partial.is_some() || sender.cancellation_requested()!=Some(None) || !partial.is_empty() || !sender.receive(result)');
const dir=path.join(t,'🗑️generated','cancel-exact');fs.mkdirSync(dir,{recursive:true});
function diff(name,a,b){const x=path.join(dir,'a'),y=path.join(dir,'b');fs.writeFileSync(x,a);fs.writeFileSync(y,b);const result=cp.spawnSync('diff',['-u','--label','a/'+name,'--label','b/'+name,x,y],{encoding:'utf8'});if(result.status!==1)throw Error(result.stderr);return result.stdout}
const lines=fs.readFileSync(path.join(t,'retained-cancel-exact.rs'),'utf8').trimEnd().split('\n');
const host='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/🦀️.rs';
const hostBefore=fs.readFileSync(path.join(g,'host-after.rs'),'utf8');
const anchor='    /// 🔥️ Fire-and-forget dispatch shared by every non-completable method below — queues `effect`';
const hostAfter=replace(hostBefore,anchor,`    /// 🎯️ Retires exactly one marked retained request.\n    pub fn cancel_retained_step(&self, identity:&requests::RequestCancellationIdentity, drained:&mut bool, effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<semio_framework_value::RetainedCloneStep,semio_framework_value::ValueError>{match &self.backend{HostBackend::Poll(registry)=>registry.cancel_retained_exact(identity,drained,effect)}}\n\n`+anchor);
fs.writeFileSync(path.join(dir,'parent-after.rs'),after);fs.writeFileSync(path.join(dir,'host-after.rs'),hostAfter);
fs.writeFileSync(path.join(t,'retained-cancel-exact.DRAFT.patch'),diff(parent,before,after)+`--- a/${child}\n+++ b/${child}\n@@ -0,0 +1,${lines.length} @@\n`+lines.map(x=>'+'+x).join('\n')+'\n'+diff(host,hostBefore,hostAfter));
console.log('Exact identity and in-slot cancellation staged; outbound queue must already be empty.');
