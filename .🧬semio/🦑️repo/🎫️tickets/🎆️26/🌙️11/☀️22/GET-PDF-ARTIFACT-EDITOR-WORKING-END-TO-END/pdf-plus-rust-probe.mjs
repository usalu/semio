import {readFile,mkdtemp,writeFile,rm} from 'node:fs/promises';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
const root=fileURLToPath(new URL('.',import.meta.url)),repo=resolve(root,'../../../../../../..'),generated=join(root,'🗑️generated'),temp=await mkdtemp(join(generated,'plus-rust-'));
const matcher='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📄️docs/🧰️window-actions-and-commands/🦀️.rs',capture='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🕹️input/🧰️window-actions-and-commands/🦀️.rs';
const source=await readFile(join(repo,matcher),'utf8'),other=await readFile(join(repo,capture),'utf8'),vectors=JSON.parse(await readFile(join(root,'pdf-plus-policy-cases.json'),'utf8'));
function extract(text,name){const start=text.indexOf('pub fn '+name+'('),end=text.indexOf('\n}',start);if(start<0||end<0||text.indexOf('pub fn '+name+'(',start+1)>=0)throw Error('missing or duplicate function');return text.slice(start,end+2)}
function once(text,old,change){if(text.split(old).length!==2)throw Error('missing or duplicate patch anchor');return text.replace(old,change)}
const before=extract(source,'key_event_matches_chord'),beforeCapture=extract(other,'keybinding_capture_key_token');
if(!before.includes('c.eq_ignore_ascii_case(if key_token == "plus" { "+" } else { &key_token })'))throw Error('mounted matcher missing');const after=once(before,'pub fn key_event_matches_chord(','pub fn candidate_match(');
if(!beforeCapture.includes('if key == "+" { "plus".into() } else { key }'))throw Error('mounted capture missing');const afterCapture=once(beforeCapture,'pub fn keybinding_capture_key_token(','pub fn candidate_capture(');
const rows=vectors.map(r=>`(${JSON.stringify(r.id)},${JSON.stringify(r.chord)},${JSON.stringify(r.key)},${r.shift},${r.ctrl},${r.meta},${r.alt},${r.editable},${r.match})`).join(',\n');
const program=`#![allow(dead_code)]
mod semio_ui_wgpu_input { #[derive(Clone)] pub enum KeyAction { Char(String), Enter, Escape, Backspace, Delete, Tab, ArrowLeft, ArrowRight, ArrowUp, ArrowDown, Home, End, PageUp, PageDown, Function(u8), Space(bool), ContextMenu } }
mod semio_renderer_wgpu_host_base { use std::sync::atomic::{AtomicBool,Ordering}; pub static APPLE:AtomicBool=AtomicBool::new(false); pub fn host_platform_uses_meta()->bool { APPLE.load(Ordering::Relaxed) } }
struct PointerModifiers { ctrl:bool, meta:bool, shift:bool, alt:bool }
${before}
${after}
${beforeCapture}
${afterCapture}
fn main(){ let rows=[${rows}]; let mut count=0;
for (id,chord,key,shift,ctrl,meta,alt,editable,expected) in rows { let action=semio_ui_wgpu_input::KeyAction::Char(key.to_string());let mods=PointerModifiers{ctrl,meta,shift,alt};let actual=!editable && candidate_match(&action,&mods,chord);assert_eq!(actual,expected,"{}",id);count+=1; }
let action=semio_ui_wgpu_input::KeyAction::Char("+".to_string());let plain=PointerModifiers{ctrl:true,meta:false,shift:false,alt:false};let shifted=PointerModifiers{ctrl:true,meta:false,shift:true,alt:false};assert!(key_event_matches_chord(&action,&plain,"mod+plus"));assert!(candidate_match(&action,&plain,"mod+plus"));assert!(candidate_match(&action,&shifted,"mod+shift+plus"));assert!(!candidate_match(&action,&shifted,"mod+plus"));assert_eq!(keybinding_capture_key_token(&action).as_deref(),Some("plus"));assert_eq!(candidate_capture(&action).as_deref(),Some("plus"));
semio_renderer_wgpu_host_base::APPLE.store(true,std::sync::atomic::Ordering::Relaxed);let mac=PointerModifiers{ctrl:false,meta:true,shift:false,alt:false};assert!(candidate_match(&action,&mac,"mod+plus"));assert!(!candidate_match(&action,&plain,"mod+plus")); println!("{} extracted matcher vectors passed; capture and Apple modifier checks passed",count); }
`;
try{if(process.argv.slice(2).length===0){console.log(JSON.stringify({vectors:vectors.length,anchors:'matched',action:'plan-only',note:'Rust code not compiled or executed'}));process.exitCode=0}else{if(process.argv.slice(2).join(' ')!=='--execute')throw Error('Usage: pdf-plus-rust-probe.mjs [--execute]');const file=join(temp,'probe.rs'),bin=join(temp,'probe');await writeFile(file,program);const rustc=process.env.PDF_PINNED_RUSTC;if(!rustc||!/[/\\]nightly-2026-07-20-[^/\\]+[/\\]bin[/\\]rustc(?:\.exe)?$/.test(rustc))throw Error('PDF_PINNED_RUSTC must name the pinned toolchain compiler');const version=spawnSync(rustc,['--version'],{cwd:repo,encoding:'utf8'});if(version.status!==0||version.stdout.trim()!=='rustc 1.99.0-nightly (9f36de775 2026-07-19)')throw Error('unexpected compiler identity');console.log(version.stdout.trim());const compile=spawnSync(rustc,['--edition=2024',file,'-o',bin],{cwd:repo,encoding:'utf8'});process.stdout.write(compile.stdout);process.stderr.write(compile.stderr);if(compile.status!==0)throw Error('rustc failed '+compile.status);const run=spawnSync(bin,[],{cwd:repo,encoding:'utf8'});process.stdout.write(run.stdout);process.stderr.write(run.stderr);if(run.status!==0)throw Error('probe failed '+run.status)}}finally{await rm(temp,{recursive:true,force:true})}
