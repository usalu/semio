import assert from 'node:assert/strict';
import path from 'node:path';
const base='✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/';
const ticket='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/SIMULATE-MACHINE-SPECIFIC-TOOLING-AND-OPERATIONS/';
const manifest=base+'📦️packages/🦀️rust/Cargo.toml',snapshot=base+'📸️snapshot/🦀️.rs',module=base+'📸️snapshot/🪆️typed-child.rs';
const deps=[['semio-framework-value-native-owned-try-map','🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🛡️try-map/📦️packages/🦀️rust'],['semio-framework-value-testing-admission','🧰️framework/🔨️modules/🌱️value/🧪️testing/📥️admission/📦️packages/🦀️rust'],['semio-framework-value-testing-allocator','🧰️framework/🔨️modules/🌱️value/🧪️testing/💾️allocator/📦️packages/🦀️rust']];
const out=[];async function edit(p,f){let s=await Bun.file(p).text();out.push([p,s,f(s)]);}
const once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
assert(!await Bun.file(module).exists());
const source=await Bun.file(ticket+'process3d-child-wrapper-foundation.rs').text();assert(source.includes('NativeTryMappedReceiver'));out.push([module,null,source]);
await edit(snapshot,s=>once(s,'//#region 🔖️Snapshot','#[path = "🪆️typed-child.rs"]\nmod typed_child;\npub use typed_child::{ProcessBrepChild, ProcessFlowChild};\n\n//#region 🔖️Snapshot'));
await edit(manifest,s=>{for(let [n] of deps)assert(!s.includes(n));const row=([n,p])=>n+' = { path = "'+path.relative(path.dirname(manifest),p)+'" }\n';s=once(s,'[dependencies]\n','[dependencies]\n'+row(deps[0]));s=once(s,'[dev-dependencies]\n','[dev-dependencies]\n'+deps.slice(1).map(row).join(''));Bun.TOML.parse(s);return s;});
for(const p of ['✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.lock','🌎️hub/Cargo.lock'])await edit(p,s=>{for(const[n]of deps)assert(s.includes('name = "'+n+'"'),p+' missing '+n);const marker='[[package]]\nname = "semio-s-artifact-process-process3d-model"',i=s.indexOf(marker);assert(i>=0);let end=s.indexOf('\n[[package]]',i+1);if(end<0)end=s.length;let block=s.slice(i,end);for(const[n]of deps)if(!block.includes(' "'+n+'",'))block=once(block,'dependencies = [\n','dependencies = [\n "'+n+'",\n');s=s.slice(0,i)+block+s.slice(end);Bun.TOML.parse(s);return s;});
export const plannedEdits=out;
if(import.meta.main)console.log('checked native child receiver overlay: '+out.length+' files; dry only');
