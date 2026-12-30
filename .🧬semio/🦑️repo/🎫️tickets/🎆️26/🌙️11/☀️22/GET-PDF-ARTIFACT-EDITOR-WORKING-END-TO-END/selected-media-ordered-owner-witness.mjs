import {readFile,mkdir,writeFile,rm} from 'node:fs/promises';
import {spawnSync} from 'node:child_process';
import {dirname,join} from 'node:path';
import {fileURLToPath} from 'node:url';
import assert from 'node:assert/strict';
const dir=dirname(fileURLToPath(import.meta.url));
const script=await readFile(join(dir,'SELECTED-MEDIA-WGPU-ORDERED-OWNER-ANCHOR.mjs'),'utf8');const after=JSON.parse(script.match(/const after=(.*);\nconst source/)[1]);
const rows=JSON.parse(await readFile(join(dir,'selected-media-ordered-owner-vectors.json'),'utf8'));
const q=s=>JSON.stringify(s);
const rust=rows.map(c=>{const effects=c.effects.map(e=>(e.startsWith('s')?'Effect::DownloadSelectedMediaExport':'Effect::Other')+'('+q(e)+')').join(',');const old=c.old?'Some(('+q(c.old[0])+'.into(),'+c.old[1]+'))':'None';const expected=c.effects.map(e=>'('+q(e)+','+(e.startsWith('s')?'Some(("pdf".to_string(),2))':c.old?'Some(('+q(c.old[0])+'.to_string(),'+c.old[1]+'))':'None')+')').join(',');return '{let mut ctx=Ctx::default();let action=Action{controller_id:"viewer".into()};let session=Session{plugin_id:"pdf".into(),instance_id:2};let action_owner='+old+';let queued=vec!['+effects+'];ctx.dispatch(action,session,action_owner,queued);assert_eq!(ctx.all,vec!['+expected+'],'+q(c.n)+');}' }).join('\n');
const head=`mod semio_framework { pub mod kernel { #[derive(Clone)] pub enum Effect {DownloadSelectedMediaExport(&'static str), Other(&'static str)} } }
use semio_framework::kernel::Effect;
struct Action{controller_id:String} struct Session{plugin_id:String,instance_id:u32} #[derive(Default)] struct Ctx{all:Vec<(&'static str,Option<(String,u32)>)>}
impl Ctx {fn as_window_actions(&mut self)->&mut Self{self} fn queue_owned_host_effects(&mut self,_:&str,effects:Vec<Effect>,owner:Option<(String,u32)>){for e in effects {let id=match e {Effect::DownloadSelectedMediaExport(id)|Effect::Other(id)=>id};self.all.push((id,owner.clone()))}} fn dispatch(&mut self,action:Action,session:Session,action_owner:Option<(String,u32)>,queued:Vec<Effect>){`;
const compiled=after.replace('Effect::DownloadSelectedMediaExport { .. }','Effect::DownloadSelectedMediaExport(..)');const tail='}}\nfn main(){'+rust+'println!("6 ordered attribution cases passed");}';
const out=join(dir,'🗑️generated','wgpu-split');await mkdir(out,{recursive:true});try{const file=join(out,'main.rs'),bin=join(out,'test');await writeFile(file,head+compiled+tail);const c=spawnSync('rustup',['run','nightly-2026-07-20','rustc','--edition=2021',file,'-o',bin],{encoding:'utf8'});assert.equal(c.status,0,c.stderr||String(c.error));const r=spawnSync(bin,[],{encoding:'utf8'});assert.equal(r.status,0,r.stderr||String(r.error));process.stdout.write(r.stdout)}finally{await rm(out,{recursive:true,force:true})}
