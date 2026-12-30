import { readFile,mkdir,writeFile,rm,readdir } from 'node:fs/promises';
import { spawnSync } from 'node:child_process';
import { dirname,join } from 'node:path';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';
const dir=dirname(fileURLToPath(import.meta.url));
const out=join(dir,'🗑️generated','selected-native-sink');
const root=process.cwd();
const sourcePath="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/💾️save/📤️sink.rs";
const sink=await readFile(join(root,sourcePath),'utf8');
const selected=await readFile(join(dir,'selected-media-native-file-sink.rs'),'utf8');
const strip=s=>s.replace(/^\/\/!.*$/gm,'');
const exercise=`
use std::{fs,path::Path};
use selected::{SelectedFileSink,publish};
fn clean(d:&Path){assert_eq!(fs::read_dir(d).unwrap().count(),0)}
fn main(){let d=std::env::args().nth(1).unwrap();let d=Path::new(&d);let path=d.join("result.bin");
{let mut s=SelectedFileSink::create(&path,5,10,3,&||false).unwrap();s.page(&[0,255,1],false,&||false).unwrap();s.page(&[2,3],false,&||false).unwrap();s.page(&[],true,&||false).unwrap();let ready=s.prepare(&||false).unwrap();publish(ready,true,&||false).unwrap();assert_eq!(fs::read(&path).unwrap(),[0,255,1,2,3]);fs::remove_file(&path).unwrap();}clean(d);
{let mut s=SelectedFileSink::create(&path,2,10,3,&||false).unwrap();assert!(s.page(&[1,2,3],false,&||false).is_err());assert!(s.prepare(&||false).is_err());}clean(d);
{let mut s=SelectedFileSink::create(&path,2,10,3,&||false).unwrap();s.page(&[1],false,&||false).unwrap();assert!(s.page(&[],true,&||false).is_err());}clean(d);
{let mut s=SelectedFileSink::create(&path,1,10,3,&||false).unwrap();assert!(s.page(&[1],false,&||true).is_err());}clean(d);
{let mut s=SelectedFileSink::create(&path,0,10,3,&||false).unwrap();s.page(&[],true,&||false).unwrap();let r=s.prepare(&||false).unwrap();assert!(publish(r,false,&||false).is_err());}clean(d);
{let mut s=SelectedFileSink::create(&path,0,10,3,&||false).unwrap();s.page(&[],true,&||false).unwrap();let r=s.prepare(&||false).unwrap();assert!(publish(r,true,&||true).is_err());}clean(d);
{let mut s=SelectedFileSink::create(&path,1,10,3,&||false).unwrap();s.page(&[1],false,&||false).unwrap();assert!(s.prepare(&||false).is_err());}clean(d);\n{let a=SelectedFileSink::create(&path,0,10,3,&||false).unwrap();let b=SelectedFileSink::create(&path,0,10,3,&||false).unwrap();assert_eq!(fs::read_dir(d).unwrap().count(),2);drop(a);drop(b);}clean(d);
println!("8 native staged-file scenarios passed");}
`;
await mkdir(out,{recursive:true});try{const file=join(out,'main.rs'),binary=join(out,'witness'),tmp=join(out,'files');await mkdir(tmp);await writeFile(file,'mod sink {\n'+strip(sink)+'\n}\nmod selected {\n'+strip(selected)+'\n}\n'+exercise);const rust=spawnSync('rustup',['run','nightly-2026-07-20','rustc','--edition=2021',file,'-o',binary],{encoding:'utf8'});assert.equal(rust.status,0,rust.stderr||String(rust.error));const run=spawnSync(binary,[tmp],{encoding:'utf8'});assert.equal(run.status,0,run.stderr||String(run.error));process.stdout.write(run.stdout);assert.deepEqual(await readdir(tmp),[])}finally{await rm(out,{recursive:true,force:true})}
