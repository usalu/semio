import { readFile, writeFile, mkdir } from 'node:fs/promises';
import assert from 'node:assert/strict';
const root = new URL('.', import.meta.url);
const script = await readFile(new URL('NATIVE-MEDIA-RECEIPT-ANCHORS.mjs',root),'utf8');
const changes = JSON.parse(script.match(/const changes = ([\s\S]*?);\nlet source/)[1]);
const file = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/🎛️handle-doors/🦀️.rs";
let source = await readFile(file,'utf8');
for (const [before,after] of changes) { if (source.includes(after)) continue; assert.equal(source.split(before).length,2); source=source.replace(before,after); }
const selector=source.slice(source.indexOf('fn export_frame('),source.indexOf('/// 🚀️ `submitMediaExport`'));
const poll=source.slice(source.indexOf('    match export_frame(',source.indexOf('pub async fn poll_media_export(')),source.indexOf('/// 🛑️'));
const arm=poll.slice(poll.indexOf('        AppFrame::MediaExportStatus'),poll.indexOf('        _ => Err'));
assert.ok(arm.includes('returned == *handle'));
const cases=JSON.parse(await readFile(new URL('native-media-receipt-vectors.json',root),'utf8'));
const rows=cases.map(c=>{const selected=c.frames.filter(x=>x==='status' && BigInt(c.actual)===BigInt(c.seq));const oracle=selected.length===1 && BigInt(c.generation)===BigInt(c.returned);assert.equal(oracle,c.ok,c.name);return '('+JSON.stringify(c.name)+',vec!['+c.frames.map(x=>JSON.stringify(x)).join(',')+'],'+c.seq+'u64,'+c.actual+'u64,'+c.generation+'u64,'+c.returned+'u64,'+c.ok+')'});
const prefix=`#![allow(dead_code)]
#[derive(Clone,Debug,PartialEq,Eq)] struct Handle { app_instance_id:u32, generation:u64 }
#[derive(Clone,Debug)] enum AppFrame { MediaExportSubmitted{in_reply_to:u64}, MediaExportStatus{in_reply_to:u64,handle:Handle,state:u8,applied_progress:u64,checkpoint_available:bool,mime_type:String,total_bytes:u64,detail:String,descriptor:Vec<u8>}, MediaExportChunk{in_reply_to:u64}, Done{in_reply_to:u64}, Ephemeral }
#[derive(Debug)] struct ProgramMediaExportStatus {handle:Handle,state:u8,applied_progress:u64,checkpoint_available:bool,mime_type:String,total_bytes:u64,detail:String,descriptor:Vec<u8>}
type ProgramFault=String;
fn refused(_: &[AppFrame], _: u64) -> Result<(),ProgramFault>{Ok(())}
`;
const exercise=`
fn status(frames:Vec<AppFrame>,seq:u64,handle:&Handle,instance:u32)->Result<ProgramMediaExportStatus,ProgramFault>{
 match export_frame(frames,seq)? {
`+arm+`        _ => Err("invalid media export status result".into()),
 }
}
fn main(){ for (name,kinds,seq,actual,generation,returned,ok) in vec![`+rows.join(',')+`] {
 let handle=Handle{app_instance_id:7,generation};
 let frames=kinds.into_iter().map(|kind|match kind {
  "ephemeral"=>AppFrame::Ephemeral,
  "other"=>AppFrame::MediaExportStatus{in_reply_to:seq+1,handle:handle.clone(),state:0,applied_progress:0,checkpoint_available:false,mime_type:String::new(),total_bytes:0,detail:String::new(),descriptor:vec![]},
  _=>AppFrame::MediaExportStatus{in_reply_to:actual,handle:Handle{app_instance_id:7,generation:returned},state:0,applied_progress:0,checkpoint_available:false,mime_type:String::new(),total_bytes:0,detail:String::new(),descriptor:vec![]},
 }).collect();
 assert_eq!(status(frames,seq,&handle,7).is_ok(),ok,"{}",name);
 } println!("5 staged Rust mixed-frame vectors matched independent BigInt oracle"); }
`;
await mkdir(new URL('🗑️generated/native-receipt-witness/',root),{recursive:true});
await writeFile(new URL('🗑️generated/native-receipt-witness/main.rs',root),prefix+selector+exercise);
console.log('generated isolated witness from exact staged selector and guard');
