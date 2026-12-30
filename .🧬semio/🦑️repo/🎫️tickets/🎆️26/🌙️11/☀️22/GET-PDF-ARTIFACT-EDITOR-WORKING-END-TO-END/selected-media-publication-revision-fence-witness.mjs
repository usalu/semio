import {readFile,mkdir,writeFile,rm} from 'node:fs/promises';
import {spawnSync} from 'node:child_process';
import {dirname,join} from 'node:path';
import {fileURLToPath} from 'node:url';
import assert from 'node:assert/strict';
const dir=dirname(fileURLToPath(import.meta.url));const source=(await readFile(join(dir,'selected-media-publication-revision-fence.rs'),'utf8')).replace(/^\/\/!.*$/gm,'');
const sink=(await readFile('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/💾️save/📤️sink.rs','utf8')).replace(/^\/\/!.*$/gm,'');
const selected=(await readFile(join(dir,'selected-media-native-file-sink.rs'),'utf8')).replace(/^\/\/!.*$/gm,'');
const body=`
fn main(){let dir=std::env::args().nth(1).unwrap();let path=std::path::Path::new(&dir).join("out");
let a=[1;32];let mut b=a;b[31]=2;let owner=PublicationOwner::new(a,9);let lease=owner.lease().unwrap();
let mut sink=selected::SelectedFileSink::create(&path,0,10,4,&||false).unwrap();sink.page(&[],true,&||false).unwrap();let ready=sink.prepare(&||false).unwrap();
assert!(owner.advance(b,10));assert!(lease.publish(||ready.commit()).is_none());assert!(!path.exists());assert_eq!(std::fs::read_dir(&dir).unwrap().count(),0);
let prior=owner.lease().unwrap();assert!(owner.advance(a,11));assert!(prior.publish(||()).is_none());assert!(!owner.advance(a,11));
let old=owner.lease().unwrap();drop(owner);let new=PublicationOwner::new(a,11);assert!(old.publish(||()).is_none());assert_eq!(new.lease().unwrap().publish(||42),Some(42));
println!("revision suffix, generation ABA, owner reuse and file cleanup passed");}
`;
const out=join(dir,'🗑️generated','revision-fence');await mkdir(join(out,'files'),{recursive:true});try{const file=join(out,'main.rs'),bin=join(out,'test');await writeFile(file,'mod sink {\n'+sink+'\n}\nmod selected {\n'+selected+'\n}\n'+source+body);const c=spawnSync('rustup',['run','nightly-2026-07-20','rustc','--edition=2021',file,'-o',bin],{encoding:'utf8'});assert.equal(c.status,0,c.stderr||String(c.error));const r=spawnSync(bin,[join(out,'files')],{encoding:'utf8'});assert.equal(r.status,0,r.stderr||String(r.error));process.stdout.write(r.stdout)}finally{await rm(out,{recursive:true,force:true})}
