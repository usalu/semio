const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{spawnSync}=require("node:child_process"),{DatabaseSync}=require("node:sqlite");
const root=__dirname, product=process.argv[2],read=name=>f.readFileSync(p.join(product,name),"utf8");
const step=read("🖐️pointer/🎨️theme-file-import-and-accessibility/🦀️.rs").match(/    pub async fn step_import_transfers\([\s\S]+?\n    \}/)[0];
const checker=read("📄️docs/🧩️session-and-topology/🦀️.rs").match(/    pub fn owns_picked_file\([\s\S]+?\n    \}/)[0];
const cases=JSON.parse(f.readFileSync(p.join(root,"wgpu-picker-drain-cases.json"),"utf8"));
const db=new DatabaseSync(":memory:");db.exec("create table mounted(instance integer primary key);create table queue(id integer, receiver integer, chunk integer);");const start=db.prepare("insert into mounted values (?)"),chunk=db.prepare("insert into queue values (?,?,?)"),delivery=db.prepare("select receiver from queue join mounted on receiver=instance where receiver is not ? or chunk=0 order by id,chunk");
for(const row of cases){db.exec("delete from queue;delete from mounted");for(const id of row.mount)start.run(id);for(const [id,owner,c] of row.jobs)for(let i=0;i<c;i++)chunk.run(id,owner,i);a.deepEqual(delivery.all(row.retireDuring).map(x=>x.receiver),row.dispatched,row.name);}db.close();
const lit=JSON.stringify, option=x=>x==null?"None":"Some("+x+")";
const runtime=[
"use std::{collections::VecDeque,future::Future,task::{Context,Poll,Waker}};",
"struct Session{plugin_id:String,instance_id:u32,app:App} struct App{controller_id:String}",
"struct DocumentState{session:Option<Session>,spawned_session:Option<Session>} impl DocumentState{"+checker+"}",
"struct Transfer{id:u64,action_owner:Option<(String,u32)>,controller_id:String,chunks:VecDeque<()>,delivered:usize,file:String,first_file:String}",
"struct Opening{import_transfers:VecDeque<Transfer>} struct PointerCtx{opening:Opening,docs:DocumentState,prefs:Prefs,chrome:Chrome,retire:Option<u32>,sent:Vec<u32>}",
"mod semio_framework{pub enum Severity{Error}} struct Prefs;impl Prefs{fn active_locale(&self){}} struct Chrome;impl Chrome{fn show_transient_notice(&self,_:String,_:semio_framework::Severity,_:Option<&str>){panic!(\"unexpected notice\");}}",
"fn chrome_now_ms()->f64{0.0}const IMPORT_TRANSFER_TURN_MS:f64=1.0;fn debug_log(_: &str){}fn import_transfer_notice(_: &str,_:&str,_:())->String {String::new()}",
"impl PointerCtx{"+step+" fn as_actions(&mut self)->&mut Self{self} async fn dispatch_action_for_owner(&mut self,_:(),owner:Option<(String,u32)>)->Result<(),String>{let owner=owner.unwrap().1;self.sent.push(owner);if self.retire==Some(owner){self.retire=None;self.opening.import_transfers.pop_front();return Err(\"request retired during dispatch\".into());}Ok(())}}",
"fn verify(mount:&[u32],jobs:&[(u64,u32,usize)],retire:Option<u32>,expected:&[u32],label:&str){",
"let session=|id|Session{plugin_id:\"plugin\".into(),instance_id:id,app:App{controller_id:\"pdf\".into()}};",
"let mut ctx=PointerCtx{docs:DocumentState{session:mount.first().copied().map(session),spawned_session:mount.get(1).copied().map(session)},",
"opening:Opening{import_transfers:jobs.iter().map(|(id,owner,chunks)|Transfer{id:*id,action_owner:Some((\"plugin\".into(),*owner)),controller_id:\"pdf\".into(),chunks:VecDeque::from(vec![();*chunks]),delivered:0,file:\"report.pdf\".into(),first_file:\"report.pdf\".into()}).collect()},prefs:Prefs,chrome:Chrome,retire,sent:Vec::new()};",
"let sent={let mut step=std::pin::pin!(ctx.step_import_transfers());let Poll::Ready(sent)=step.as_mut().poll(&mut Context::from_waker(Waker::noop()))else{panic!(\"immediate mocked dispatcher\");};sent};",
"assert_eq!(sent,expected.len(),\"{label}\");assert_eq!(&ctx.sent,expected,\"{label}\");assert!(ctx.opening.import_transfers.is_empty());}",
"fn main(){",...cases.map(row=>"verify(&["+row.mount+"],&["+row.jobs.map(x=>"("+x+")").join(",")+"],"+option(row.retireDuring)+",&["+row.dispatched+"],"+lit(row.name)+");"),"}",
].join("\n");
const src=p.join(root,"🗑️generated","wgpu-picker-drain-check.rs"),bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");f.writeFileSync(src,runtime);
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
console.log(cases.length,"actual chunk-drain cases matched SQLite with retired and alternate owners");
