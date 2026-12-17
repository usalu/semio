import assert from 'node:assert/strict';
import {plannedEdits as native} from './stage-process3d-checked-native-child.mjs';
import {plannedEdits as fields} from './stage-process3d-child-field-migration.mjs';
import {plannedEdits as roster} from './stage-process3d-scoped-members.mjs';
import {plannedEdits as schema} from './stage-process3d-child-dialects.mjs';
import {plannedEdits as mounted} from './stage-process3d-mounted-progressive-close.mjs';
const out=new Map(roster.map(row=>[row[0],row]));
const once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
for(const [p,b,a] of native){if(!out.has(p)){out.set(p,[p,b,a]);continue}let [_,old,now]=out.get(p);assert.equal(old,b);if(p.endsWith('Cargo.toml')){for(const n of ['semio-framework-value-native-owned-try-map','semio-framework-value-testing-admission','semio-framework-value-testing-allocator']){let line=a.split('\n').find(x=>x.startsWith(n+' = '));assert(line);let section=n.includes('testing-')?'[dev-dependencies]\n':'[dependencies]\n';now=once(now,section,section+line+'\n');}}else if(p.endsWith('Cargo.lock')){let mark='[[package]]\nname = "semio-s-artifact-process-process3d-model"',i=now.indexOf(mark),end=now.indexOf('\n[[package]]',i+1);assert(i>=0&&end>i);let block=now.slice(i,end);for(const n of ['semio-framework-value-native-owned-try-map','semio-framework-value-testing-admission','semio-framework-value-testing-allocator'])if(!block.includes(' "'+n+'",'))block=once(block,'dependencies = [\n','dependencies = [\n "'+n+'",\n');now=now.slice(0,i)+block+now.slice(end);}else throw Error('unhandled native overlap '+p);out.set(p,[p,old,now]);}
for(const [p,b,a] of fields){if(!out.has(p)){out.set(p,[p,b,a]);continue}let [_,old,now]=out.get(p);assert.equal(old,b);if(p.endsWith('🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs')){for(const key of ['stock_solid','steps','tool_solids']){let line=a.split('\n').find(x=>x.trimStart().startsWith(key+':'));let original=b.split('\n').find(x=>x.trimStart().startsWith(key+':'));assert(line&&original);now=once(now,original,line);}out.set(p,[p,old,now]);continue}assert(p.endsWith('📸️snapshot/🦀️.rs'),p);let marker='//#region 🔖️Snapshot';let nativeMarker='#[path = "🪆️typed-child.rs"]\nmod typed_child;\npub use typed_child::{ProcessBrepChild, ProcessFlowChild};\n\n'+marker;assert(now.includes(nativeMarker));now=once(a,marker,nativeMarker);out.set(p,[p,old,now]);}
for(const [p,b,a] of mounted){const old=out.get(p);assert(old&&old[1]===b,p);out.set(p,[p,b,a]);}
for(const [p,b,a] of schema){
 if(p.includes('🔀️flow-and-scene-converters'))continue;
 assert(!out.has(p),p);
 if(p.endsWith('🧪️tests/🔬️unit/🦀️.rs')){
  const test=`
/// 🪆️ The language-neutral dialect cases pass through exact child constructors.
#[test]
fn process3d_child_slots_accept_only_their_declared_dialects() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️cases/process3d-child-dialects.json")).unwrap();
 for case in fixture["cases"].as_array().unwrap() {
  let dialect=semio_framework_artifact_reference::ArtifactDialect { artifact_kind:case["kind"].as_str().unwrap().into(),standard:case["standard"].as_str().unwrap().into(),subset:case["subset"].as_str().unwrap().into() };
  let target=semio_framework_artifact_reference::ArtifactRef { artifact_id:"id".into(),dialect };
  let valid=match case["slot"].as_str().unwrap() {
   "stockSolid" | "toolSolids" => semio_s_artifact_process_process3d_model::snapshot::ProcessBrepChild::try_wrap(semio_os_kernel::os_store::artifact_child::ArtifactChild::new("child".into(),target)).is_ok(),
   "steps" => semio_s_artifact_process_process3d_model::snapshot::ProcessFlowChild::try_wrap(semio_os_kernel::os_store::artifact_child::ArtifactChild::new("child".into(),target)).is_ok(),
   _ => panic!("unknown slot"),
  };
  assert_eq!(valid,case["accepted"].as_bool().unwrap(),"{}",case["id"]);
 }
}
`;
  out.set(p,[p,b,b+test]);
 }else out.set(p,[p,b,a]);
}
for(const [p,,a] of out.values()){if(p.endsWith('.toml')||p.endsWith('Cargo.lock'))Bun.TOML.parse(a);if(p.endsWith('.rs')){let r=Bun.spawnSync(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt','--edition','2024','--config','skip_children=true','--emit','stdout'],{stdin:Buffer.from(a),stdout:'ignore',stderr:'pipe'});assert.equal(r.exitCode,0,p+'\n'+r.stderr.toString());}}
export const plannedEdits=[...out.values()];
if(import.meta.main)console.log('composed checked Process3D slots and scoped member overlay: '+out.size+' files; dry only');
