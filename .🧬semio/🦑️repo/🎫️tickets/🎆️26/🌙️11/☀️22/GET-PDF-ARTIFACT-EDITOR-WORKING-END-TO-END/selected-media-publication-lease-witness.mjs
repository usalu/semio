import {readFile,mkdir,writeFile,rm} from 'node:fs/promises';
import {spawnSync} from 'node:child_process';
import {dirname,join} from 'node:path';
import {fileURLToPath} from 'node:url';
import assert from 'node:assert/strict';
const dir=dirname(fileURLToPath(import.meta.url));const source=(await readFile(join(dir,'selected-media-publication-lease.rs'),'utf8')).replace(/^\/\/!.*$/gm,'');
const sinkPath='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/💾️save/📤️sink.rs';
const sink=(await readFile(sinkPath,'utf8')).replace(/^\/\/!.*$/gm,'');
const selected=(await readFile(join(dir,'selected-media-native-file-sink.rs'),'utf8')).replace(/^\/\/!.*$/gm,'');
const body=`
fn main(){
 let first=PublicationOwner::new();let stale=first.lease();let cloned=stale.clone();assert_eq!(stale.publish(||7),Some(7));drop(first);
 let reused=PublicationOwner::new();let current=reused.lease();let mut touched=false;assert_eq!(stale.publish(||{touched=true}),None);assert!(!touched);assert_eq!(cloned.publish(||3),None);assert_eq!(current.publish(||9),Some(9));drop(reused);assert_eq!(current.publish(||0),None);
 let owner=PublicationOwner::new();let lease=owner.lease();let (entered_tx,entered_rx)=std::sync::mpsc::channel();let (release_tx,release_rx)=std::sync::mpsc::channel();
 let worker=std::thread::spawn(move||lease.publish(||{entered_tx.send(()).unwrap();release_rx.recv().unwrap();17}));entered_rx.recv().unwrap();
 let (closed_tx,closed_rx)=std::sync::mpsc::channel();let closer=std::thread::spawn(move||{drop(owner);closed_tx.send(()).unwrap()});assert!(closed_rx.try_recv().is_err());release_tx.send(()).unwrap();assert_eq!(worker.join().unwrap(),Some(17));closer.join().unwrap();closed_rx.recv().unwrap();
 let dir=std::env::args().nth(1).unwrap();let path=std::path::Path::new(&dir).join("out");let owner=PublicationOwner::new();let stale=owner.lease();let mut file=selected::SelectedFileSink::create(&path,0,10,4,&||false).unwrap();file.page(&[],true,&||false).unwrap();let ready=file.prepare(&||false).unwrap();drop(owner);let replacement=PublicationOwner::new();assert!(stale.publish(||ready.commit()).is_none());assert!(!path.exists());assert_eq!(std::fs::read_dir(&dir).unwrap().count(),0);drop(replacement);
 println!("close, reuse, staged-file cleanup and serialized publication passed");}
`;
const out=join(dir,'🗑️generated','publication-lease');await mkdir(out,{recursive:true});try{const file=join(out,'main.rs'),bin=join(out,'test');await mkdir(join(out,'files'));await writeFile(file,'mod sink {\n'+sink+'\n}\nmod selected {\n'+selected+'\n}\n'+source+body);const c=spawnSync('rustup',['run','nightly-2026-07-20','rustc','--edition=2021',file,'-o',bin],{encoding:'utf8'});assert.equal(c.status,0,c.stderr||String(c.error));const r=spawnSync(bin,[join(out,'files')],{encoding:'utf8'});assert.equal(r.status,0,r.stderr||String(r.error));process.stdout.write(r.stdout)}finally{await rm(out,{recursive:true,force:true})}
