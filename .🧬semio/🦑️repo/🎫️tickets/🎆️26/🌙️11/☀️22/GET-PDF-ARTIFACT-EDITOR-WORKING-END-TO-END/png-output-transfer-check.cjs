const a=require('node:assert/strict'),f=require('node:fs'),p=require('node:path');
const {spawnSync}=require('node:child_process');
const owner = f.readFileSync('🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode/🦀️.rs','utf8');
const parts = ['result','into_result','take_result'].map(name=>owner.match(new RegExp('^    pub fn '+name+'\\b[\\s\\S]+?^    \\}', 'm'))?.[0]);
a(parts.every(Boolean),'real PNG terminal methods');
const code = [`
#![allow(dead_code)]
use std::hash::Hasher;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PixelEditError { Cancelled, Incomplete, Invalid(&'static str) }
struct Raster { width:u32, height:u32 }
impl Raster { fn raster(&self)->&Self{self} }
pub struct EncodedPngImage { width:u32, height:u32, data:Vec<u8>, content_hash:u64 }
struct Job {
    image:Raster, bytes:Vec<u8>, cursor:usize, total:usize, cancelled:bool,
    hasher:std::collections::hash_map::DefaultHasher
}
impl Job {
`,...parts,'}',`
fn job(ready:bool)->Job { Job { image:Raster{width:3,height:2}, bytes:vec![137,80,78,71],
    cursor:usize::from(ready), total:1, cancelled:false, hasher:Default::default() } }
fn main() {
    let mut pending = job(false);
    assert_eq!(pending.take_result().err(),Some(PixelEditError::Incomplete));
    assert_eq!(pending.bytes,vec![137,80,78,71]);
    let mut cancelled = job(true);
    cancelled.cancelled=true;
    assert_eq!(cancelled.take_result().err(),Some(PixelEditError::Cancelled));
    assert_eq!(cancelled.bytes,vec![137,80,78,71]);
    let mut completed = job(true);
    let known = completed.result().unwrap().to_vec();
    let transferred = completed.take_result().unwrap();
    assert_eq!(transferred.data,known);
    assert_eq!((transferred.width,transferred.height),(3,2));
    assert!(matches!(completed.result(),Err(PixelEditError::Invalid(_))), "a borrowed read must refuse retired output");
    assert!(matches!(completed.take_result(),Err(PixelEditError::Invalid(_))), "only one owned result may leave this job");
    assert!(matches!(completed.into_result(),Err(PixelEditError::Invalid(_))));
    assert_eq!(job(true).into_result().unwrap().data,known);
}`].join('\n');
const generated=p.join(__dirname,'🗑️generated'), src=p.join(generated,'png-output-transfer-check.rs');
const executable=p.join(generated,process.platform==='win32'?'png-output-transfer-check.exe':'png-output-transfer-check');
f.writeFileSync(src,code);
a.equal(spawnSync('rustup',['run','nightly-2026-07-20','rustc','--edition=2021',src,'-o',executable],{stdio:'inherit'}).status,0);
a.equal(spawnSync(executable,[],{stdio:'inherit'}).status,0);
console.log('actual PNG terminal ref, move and double-delivery cases passed');
