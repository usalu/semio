const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process');
const t=__dirname,dir=path.join(t,'🗑️generated','reactor-close-yield');fs.mkdirSync(dir,{recursive:true});
const host='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/📮️requests/🦀️.rs';
const reactor='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🏁️close-step/🦀️.rs';
function replace(source,old,next){if(source.split(old).length!==2)throw Error('Ambiguous anchor '+old);return source.replace(old,next)}
const a=fs.readFileSync(host,'utf8'),b=fs.readFileSync(reactor,'utf8');
let x=replace(a,'pub enum RequestCloseStep {\n    Pending,\n    Complete,','pub enum RequestCloseStep {\n    Pending,\n    Blocked,\n    Complete,');
x=replace(x,'if inner.get_at(index).is_some_and(|entry|entry.instance==cursor.instance&&matches!(&entry.value,Slot::Shared{sender,..} if sender.cancellation_requested()!=Some(None))){return RequestCloseStep::Pending;}','if inner.get_at(index).is_some_and(|entry|entry.instance==cursor.instance&&matches!(&entry.value,Slot::Shared{sender,..} if sender.cancellation_requested()!=Some(None))){return RequestCloseStep::Blocked;}');
x=x.replaceAll('else { return RequestCloseStep::Pending };','else { return RequestCloseStep::Blocked };');
const y=replace(b,'            state.requests_complete = REGISTRY.with(|registry| registry.cancel_instance_step(&mut state.request_cursor) == requests::RequestCloseStep::Complete);\n            false','            match REGISTRY.with(|registry| registry.cancel_instance_step(&mut state.request_cursor)) {\n                requests::RequestCloseStep::Complete => state.requests_complete = true,\n                requests::RequestCloseStep::Pending => {},\n                requests::RequestCloseStep::Blocked => return Ok(false),\n            }\n            false');
function diff(name,old,next){const p=path.join(dir,'before'),q=path.join(dir,'after');fs.writeFileSync(p,old);fs.writeFileSync(q,next);const r=cp.spawnSync('diff',['-u','--label','a/'+name,'--label','b/'+name,p,q],{encoding:'utf8'});if(r.status!==1)throw Error(r.stderr||'unchanged');return r.stdout}
fs.writeFileSync(path.join(t,'reactor-request-close-yield.DRAFT.patch'),diff(host,a,x)+diff(reactor,b,y));
console.log('Blocked request close yields its bounded retirement loop; pending actual actor proof.');
