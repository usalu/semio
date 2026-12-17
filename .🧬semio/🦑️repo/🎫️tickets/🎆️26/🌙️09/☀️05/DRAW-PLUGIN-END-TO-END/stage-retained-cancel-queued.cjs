const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process');
const t=__dirname,g=path.join(t,'🗑️generated','cancel-exact');
const parent='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/📮️requests/🦀️.rs';
const child='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/📮️requests/🎯️cancel-exact/🦀️.rs';
const before=fs.readFileSync(path.join(g,'parent-after.rs'),'utf8');
function replace(source,old,next){if(source.split(old).length!==2)throw Error('Ambiguous anchor '+old);return source.replace(old,next)}
let after=replace(before,'outbound: std::mem::ManuallyDrop<VecDeque<(u32, Effect)>>,','outbound: std::mem::ManuallyDrop<VecDeque<Option<(u32, Effect)>>>,\n    outbound_epoch: u64,');
after=replace(after,'outbound: std::mem::ManuallyDrop::new(outbound), allocation_admitted:', 'outbound: std::mem::ManuallyDrop::new(outbound), outbound_epoch: 1, allocation_admitted:');
after=after.replaceAll('inner.outbound.push_back((self.instance, effect));','inner.outbound.push_back(Some((self.instance, effect)));\n        inner.outbound_epoch=inner.outbound_epoch.wrapping_add(1);');
after=replace(after,'self.inner.borrow_mut().outbound.drain(..).map(|(_, effect)| effect).collect()','{let mut inner=self.inner.borrow_mut();let count=inner.outbound.len();let mut result=Vec::new();let mut changed=false;for _ in 0..count{match inner.outbound.pop_front().expect("fixed outbound frontier"){None=>changed=true,Some((instance,effect))=>{let hold=cancel_exact::request_id(&effect).and_then(|id|inner.get(id)).is_some_and(|entry|entry.instance==instance&&matches!(&entry.value,Slot::Shared{sender,..} if sender.cancellation_requested()!=Some(None)));if hold{inner.outbound.push_back(Some((instance,effect)))}else{result.push(effect);changed=true}}}}if changed{inner.outbound_epoch=inner.outbound_epoch.wrapping_add(1)}result}');
after=replace(after,'                match inner.outbound.pop_front() {','                inner.outbound_epoch=inner.outbound_epoch.wrapping_add(1);\n                match inner.outbound.pop_front() {');
after=replace(after,'Some((owner, effect)) if owner == cursor.instance => Some(effect),','Some(Some((owner, effect))) if owner == cursor.instance => Some(effect),');
after=replace(after,'Some(entry) => {\n                        inner.outbound.push_back(entry);','Some(Some(entry)) => {\n                        inner.outbound.push_back(Some(entry));');
after=replace(after,'                    None => None,\n                }\n            };\n            drop(detached);','                    Some(None) | None => None,\n                }\n            };\n            drop(detached);');
after=replace(after,'                let index = cursor.index;\n                cursor.index += 1;','                let index = cursor.index;\n                if inner.get_at(index).is_some_and(|entry|entry.instance==cursor.instance&&matches!(&entry.value,Slot::Shared{sender,..} if sender.cancellation_requested()!=Some(None))){return RequestCloseStep::Pending;}\n                cursor.index += 1;');
after=replace(after,'cancel_partial: Option<semio_framework_value::retirement::controlled::ControlledRetirement<Vec<u8>>> },','cancel_partial: Option<semio_framework_value::retirement::controlled::ControlledRetirement<Vec<u8>>>, cancel_effect: Option<semio_framework_value::retirement::controlled::ControlledRetirement<Effect>>, queue_scan: usize, queue_version: u64 },');
after=after.replaceAll('partial: Vec::new(), cancel_partial: None }','partial: Vec::new(), cancel_partial: None, cancel_effect: None, queue_scan: 0, queue_version: 0 }');
after=after.replaceAll('sender, partial, cancel_partial }','sender, partial, cancel_partial, .. }').replaceAll('sender,partial,cancel_partial}', 'sender,partial,cancel_partial,..}');
const dir=path.join(t,'🗑️generated','cancel-queued');fs.mkdirSync(dir,{recursive:true});
function diff(name,a,b){const x=path.join(dir,'a'),y=path.join(dir,'b');fs.writeFileSync(x,a);fs.writeFileSync(y,b);const result=cp.spawnSync('diff',['-u','--label','a/'+name,'--label','b/'+name,x,y],{encoding:'utf8'});if(result.status!==1)throw Error(result.stderr||'unchanged');return result.stdout}
const childBefore=fs.readFileSync(path.join(t,'retained-cancel-exact.rs'),'utf8'),childAfter=fs.readFileSync(path.join(t,'retained-cancel-queued.rs'),'utf8');
fs.writeFileSync(path.join(t,'retained-cancel-queued.DRAFT.patch'),diff(parent,before,after)+diff(child,childBefore,childAfter));
console.log('Queued cancellation candidate staged; pending exact graph and runtime proof.');
