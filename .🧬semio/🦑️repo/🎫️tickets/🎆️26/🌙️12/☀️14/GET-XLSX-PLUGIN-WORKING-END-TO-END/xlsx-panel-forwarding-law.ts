import {join,resolve} from "node:path";
import {homedir} from "node:os";
import {mkdirSync,writeFileSync,rmSync} from "node:fs";
import {Database} from "bun:sqlite";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/",files=["🧩️app/🎛️artifact-app-trait/🦀️.rs","🪟️surface/✏️artifact-editor-trait/🦀️.rs","🪟️surface/🖊️editor-app/🦀️.rs"],names=["mounted_ui_refresh_panel","take_mounted_ui_refresh_panel"],all=[];
for(const f of files){const text=await Bun.file(base+f).text();all.push(names.map(n=>{const line=text.split("\n").find(x=>x.trimStart().startsWith("fn "+n+"("));if(!line)throw Error(f+" missing "+n);return line}).join("\n"))}
const db=new Database(":memory:");const oracle=db.query("select (?1=?2 and ?3=?4) as ok");for(const [a,b,c,d,expected] of [[9,9,"cell","cell",1],[9,8,"cell","cell",0],[9,9,"cell","other",0]])if(oracle.get(a,b,c,d).ok!==expected)throw Error("SQLite oracle");db.close();
const dir=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/🗑️generated"),file=join(dir,"panel-forwarding.rs"),bin=join(dir,"panel-forwarding");mkdirSync(dir,{recursive:true});
const source=`use std::cell::Cell;
pub mod tool_contract { pub struct ArtifactInstanceOperationOwnerHandle(pub u32); }
extern crate self as semio_plugin_decl_app;
trait ArtifactApp { ${all[0]} }
trait ArtifactEditor { ${all[1]} }
struct EditorApp<E>(std::marker::PhantomData<E>);
impl<E:ArtifactEditor> ArtifactApp for EditorApp<E> { ${all[2]} }
thread_local!{static P:Cell<Option<&'static str>>=const{Cell::new(None)};static SEEN:Cell<usize>=const{Cell::new(0)}}
struct E;impl ArtifactEditor for E {
 fn mounted_ui_refresh_panel(o:&tool_contract::ArtifactInstanceOperationOwnerHandle,i:u32)->Option<&'static str>{SEEN.with(|x|x.set(o as *const _ as usize));if o.0==9&&i==7{P.with(|p|p.get())}else{None}}
 fn take_mounted_ui_refresh_panel(o:&tool_contract::ArtifactInstanceOperationOwnerHandle,i:u32,s:&'static str)->bool{assert_eq!(SEEN.with(|x|x.get()),o as *const _ as usize);if o.0==9&&i==7 {P.with(|p|if p.get()==Some(s){p.set(None);true}else{false})}else{false}}
}
struct DefaultApp;impl ArtifactApp for DefaultApp{}
#[test] fn exact_owner_and_admission(){let o=tool_contract::ArtifactInstanceOperationOwnerHandle(9);P.with(|p|p.set(Some("cell")));assert_eq!(EditorApp::<E>::mounted_ui_refresh_panel(&o,8),None);assert_eq!(EditorApp::<E>::mounted_ui_refresh_panel(&o,7),Some("cell"));assert!(!EditorApp::<E>::take_mounted_ui_refresh_panel(&o,7,"other"));assert_eq!(EditorApp::<E>::mounted_ui_refresh_panel(&o,7),Some("cell"));assert!(EditorApp::<E>::take_mounted_ui_refresh_panel(&o,7,"cell"));assert_eq!(EditorApp::<E>::mounted_ui_refresh_panel(&o,7),None);assert_eq!(DefaultApp::mounted_ui_refresh_panel(&o,7),None);assert!(!DefaultApp::take_mounted_ui_refresh_panel(&o,7,"cell"));}
`;
try{writeFileSync(file,source);const rust=join(homedir(),".local","bin",process.platform==="win32"?"rustc.exe":"rustc");for(const args of [[rust,"--edition=2021","--test",file,"-o",bin],[bin]]){const r=Bun.spawnSync(args,{stdout:"pipe",stderr:"pipe"});process.stdout.write(r.stdout);process.stderr.write(r.stderr);if(r.exitCode!==0)process.exitCode=r.exitCode??1;if(process.exitCode)break}if(!process.exitCode)console.log("SQLite oracle: 3 cases passed")}finally{rmSync(file,{force:true});rmSync(bin,{force:true})}
