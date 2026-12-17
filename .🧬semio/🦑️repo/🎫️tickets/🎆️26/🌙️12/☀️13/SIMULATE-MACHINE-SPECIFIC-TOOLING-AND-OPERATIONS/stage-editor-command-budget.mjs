import fs from 'node:fs';
import assert from 'node:assert/strict';
import path from 'node:path';
const base='\u270F\uFE0Fs/\u{1f50c}\uFE0Fplugins/\u{1f3ed}\uFE0Fprocess/\u{1f5ff}\uFE0Fartifacts/\u{1f9ca}\uFE0Fprocess3d/\u{1f3c5}\uFE0Fstandards/\u{1f516}\uFE0F1/\u{1fa86}\uFE0Fsubsets/\u2733\uFE0Fany/\u270F\uFE0Feditor/';
const src=base+'\u{1f9ea}\uFE0Ftests/\u{1f52c}\uFE0Funit/\u{1f9f5}\uFE0Fcommand-surface/\u{1f980}\uFE0F.rs';
const target=base+'\u{1f9ea}\uFE0Ftests/\u{1f3ae}\uFE0Finteraction-behavior/\u{1f980}\uFE0F.rs';
const addition=base+'\u{1f9ea}\uFE0Ftests/\u{1f3ae}\uFE0Finteraction-behavior/\u{1f9f5}\uFE0Fcommands.rs';
const before=fs.readFileSync(src,'utf8'), integration=fs.readFileSync(target,'utf8');
assert(!fs.existsSync(addition),'new module already exists');
let remaining=before;
function take(start,end){const a=remaining.indexOf(start),b=remaining.indexOf(end,a+start.length);assert(a>=0&&b>a, 'missing or reversed anchor '+start);const part=remaining.slice(a,b);remaining=remaining.slice(0,a)+remaining.slice(b);return part}
const first=take('/// \u{1f6ab}\uFE0F An unaddressed face-drag command','#[test]\nfn retained_route_dispositions_are_exact_and_exhaustive()');
const bridge=take('/// \u{1f309}\uFE0F Every Process action','/// \u{1f4e2}\uFE0F Every fault code');
const last=take('#[semio_framework_async_macros::async_test]\nasync fn the_artifact_panel_is_only_the_artifact_tree()', '//#endregion \u{1f516}\uFE0FCommandSurface');
const migrated=(first+bridge+last).replace('include_str!("add-step-address.json")','include_str!("../\u{1f52c}\uFE0Funit/\u{1f9f5}\uFE0Fcommand-surface/add-step-address.json")').replace('include_str!("../../../../\u{1f9ec}\uFE0Fschema/','include_str!("../../../\u{1f9ec}\uFE0Fschema/');
const header='//! \u{1f9f5}\uFE0F Public Process3d command and interaction acceptance laws.\n\nuse super::*;\nuse context::{action, process3d_app_manifest_for_tests};\nuse semio_plugin::{ContextMenuRequest, ContextMenuSurfaceTarget, EditorApp, UiMenuRef};\nuse semio_s_artifact_process_process3d_commands::{document::set_active_example, media::export_model, sun::set_sun_azimuth};\nuse semio_s_artifact_process_process3d_kit::{PROCESS3D_EXAMPLE_DEMO, PROCESS3D_EXAMPLE_PLATE};\n\n';
const marker='//#region \u{1f516}\uFE0FCrossCutting';assert.equal(integration.split(marker).length,2);
const integrated=integration.replace(marker,'#[path = "\u{1f9f5}\uFE0Fcommands.rs"]\nmod command_surface;\n\n'+marker);
export const plannedEdits=[[src,before,remaining],[target,integration,integrated],[addition,null,header+migrated]];
const tests=s=>[...s.matchAll(/(?:async )?fn ([a-z0-9_]+)\(/g)].map(x=>x[1]);
assert.deepEqual(tests(first+bridge+last),tests(migrated));
const active=s=>s.split('\n').filter(l=>l.trim()&&!l.trim().startsWith('//')).length;
assert(active(before)-active(remaining)>=150,'insufficient budget reduction');
for(const ref of ['../\u{1f52c}\uFE0Funit/\u{1f9f5}\uFE0Fcommand-surface/add-step-address.json','../../../\u{1f9ec}\uFE0Fschema/\u{1f4a1}\uFE0Finferences/\u{1f9ea}\uFE0Ftests/\u{1f9eb}\uFE0Fcases/plunge-groove.json']) assert(fs.existsSync(requirePath(ref)), 'missing fixture '+ref);
function requirePath(p){return path.resolve(path.dirname(addition), p)}
for(const [file,,after] of plannedEdits){const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,file+" "+r.stderr.toString())}
console.log(JSON.stringify({movedTests:tests(migrated),movedActiveLines:active(before)-active(remaining),edits:plannedEdits.map(x=>x[0])},null,2));
