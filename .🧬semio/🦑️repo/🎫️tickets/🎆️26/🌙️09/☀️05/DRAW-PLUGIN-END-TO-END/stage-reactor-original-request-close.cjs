const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process');
const t=__dirname,dir=path.join(t,'🗑️generated','reactor-original-request-close');fs.mkdirSync(dir,{recursive:true});
const retained='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/📮️requests/🫴️retained/🦀️.rs';
const registry='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/📮️requests/🦀️.rs';
function replace(source,old,next){if(source.split(old).length!==2)throw Error('Ambiguous anchor '+old);return source.replace(old,next)}
const a=fs.readFileSync(retained,'utf8'),b=fs.readFileSync(registry,'utf8');
const x=replace(a,'impl SharedRequestSender {\n','impl SharedRequestSender {\n    pub(super) fn original_inert_owner(&self) -> Option<bool> { self.0.try_lock().map(|reply| reply.issuer.is_some() && reply.inert_wake) }\n');
const y=replace(b,'if inner.get_at(index).is_some_and(|entry|entry.instance==cursor.instance&&matches!(&entry.value,Slot::Shared{sender,..} if sender.cancellation_requested()!=Some(None))){return RequestCloseStep::Blocked;}','if inner.get_at(index).is_some_and(|entry|entry.instance==cursor.instance&&matches!(&entry.value,Slot::Shared{sender,..} if sender.original_inert_owner()!=Some(false))){return RequestCloseStep::Blocked;}');
function diff(name,old,next){const p=path.join(dir,'before'),q=path.join(dir,'after');fs.writeFileSync(p,old);fs.writeFileSync(q,next);const r=cp.spawnSync('diff',['-u','--label','a/'+name,'--label','b/'+name,p,q],{encoding:'utf8'});if(r.status!==1)throw Error(r.stderr||'unchanged');return r.stdout}
fs.writeFileSync(path.join(t,'reactor-original-request-close.DRAFT.patch'),diff(retained,a,x)+diff(registry,b,y));console.log('Original-owned inert requests defer instance-close before the cancellation mark.');
