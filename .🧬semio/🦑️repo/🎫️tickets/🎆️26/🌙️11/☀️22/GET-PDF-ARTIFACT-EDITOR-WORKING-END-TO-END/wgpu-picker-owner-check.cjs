const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{spawnSync}=require("node:child_process"),{DatabaseSync}=require("node:sqlite");
const root=__dirname, product=process.argv[2],read=name=>f.readFileSync(p.join(product,name),"utf8");
const opening=read("📂️doc-open/🎨️theme-file-import-and-accessibility/🦀️.rs");
const route=opening.match(/    pub fn begin_import_transfer\([\s\S]+?\n    \}/)[0];
const checker=read("📄️docs/🧩️session-and-topology/🦀️.rs").match(/    pub fn owns_picked_file\([\s\S]+?\n    \}/)?.[0]??"";
const drain=read("🖐️pointer/🎨️theme-file-import-and-accessibility/🦀️.rs");
const relayed=route.includes("action_owner"); const custody=relayed?", action_owner:Option<(String,u32)>":"";
const fixture=JSON.parse(f.readFileSync(p.join(root,"wgpu-picker-owner-cases.json"),"utf8"));
const db=new DatabaseSync(":memory:");db.exec("create table mounted(p text, id integer, c text)");const add=db.prepare("insert into mounted values(?,?,?)"),check=db.prepare("select exists(select 1 from mounted where p=? and id=? and c=?) as accepted");
for(const row of fixture){db.exec("delete from mounted");for(const value of row.live)add.run(...value);a.equal(Boolean(check.get(...(row.receiver??[null,null]),row.controller).accepted),row.accepted,row.name);}db.close();
const lit=JSON.stringify,session=tuple=>"Session{plugin_id:"+lit(tuple[0])+".into(),instance_id:"+tuple[1]+",app:App{controller_id:"+lit(tuple[2])+".into()}}";
const owner=tuple=>tuple?"Some(("+lit(tuple[0])+".into(),"+tuple[1]+"))":"None";
const runtime=[
"use std::collections::VecDeque;",
"type Locale=(); struct ChromeState; struct App{controller_id:String} struct Session{plugin_id:String,instance_id:u32,app:App}",
"struct DocumentState{session:Option<Session>,spawned_session:Option<Session>}",
"impl DocumentState{"+checker+"}",
"struct FileOpenRefusal{notice:&'static str,file:String,maximum_bytes:Option<u64>}",
"struct Opened{ name:String } struct PickedImport{controller_id:String, import_action:String,opened:Vec<Opened>,args:Option<()>,multiple:bool,refusal:Option<FileOpenRefusal>"+custody+"}",
"struct ActionDescriptor; #[allow(dead_code)] enum TransferLane{DocumentImport} struct OpeningState;",
"mod semio_framework{pub enum Severity{Error}} impl ChromeState{fn show_transient_notice(&mut self,_:String,_:semio_framework::Severity,_:Option<&str>){}}",
"fn debug_log(_: &str){} fn import_transfer_notice(_: &str,_:&str,_:Locale)->String{String::new()}",
"fn import_size_notice(_: &str,_:u64,_:Locale)->String{String::new()}",
"fn file_open_import_actions(_: &str,_:&str,_:Vec<Opened>,_:bool,_:Option<&()>)->Vec<ActionDescriptor>{vec![ActionDescriptor]}",
"impl OpeningState{"+route+"fn queue_transfer(&mut self,_:TransferLane,_:String,_:String,_:String,_:VecDeque<ActionDescriptor>,_:&DocumentState"+(relayed?",_:Option<(String,u32)>":"") +")->bool {true}}",
"fn main(){",...fixture.map(row=>"assert_eq!(OpeningState.begin_import_transfer(PickedImport{controller_id:"+lit(row.controller)+".into(),import_action:\"compare-document\".into(),opened:vec![Opened{name:\"picked.pdf\".into()}],args:None,multiple:false,refusal:None"+(relayed?",action_owner:"+owner(row.receiver):"")+"},&DocumentState{session:"+(row.live[0]?"Some("+session(row.live[0])+")":"None")+",spawned_session:"+(row.live[1]?"Some("+session(row.live[1])+")":"None")+"},&mut ChromeState,()),"+row.accepted+","+lit(row.name)+");"),"}",
].join("\n");
const src=p.join(root,"🗑️generated","wgpu-picker-owner-check.rs"),bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");f.writeFileSync(src,runtime);
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
a.match(drain,/dispatch_action_for_owner\(chunk, action_owner\)/);
a.match(drain,/owns_picked_file\(/);
const effect=read("🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs");
a.match(effect,/PendingFileOpen \{ action_owner,/);
a.match(effect,/ShellIoCompletion::Import\(PickedImport \{ action_owner: Some\(action_owner\),/);
console.log(fixture.length,"actual start transfer owner cases matched SQLite and both producers and dispatch are bound");
