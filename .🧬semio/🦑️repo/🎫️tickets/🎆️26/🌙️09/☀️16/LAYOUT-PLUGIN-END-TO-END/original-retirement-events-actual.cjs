const fs = require("node:fs");
const path = require("node:path");
const os = require("node:os");
const {spawnSync} = require("node:child_process");
const [source, fixture] = process.argv.slice(2);
const rustSource = fs.readFileSync(source, "utf8");
const opening = rustSource.indexOf("                let Some(mut event) = event else {");
const closing = rustSource.indexOf("\n            }\n            event = async", opening);
if (opening < 0 || closing < 0) throw Error("missing original worker result dispatch");
const dispatch = rustSource.slice(opening, closing);
const rows = JSON.parse(fs.readFileSync(fixture, "utf8"));
const opt = value => value === null ? "None" : "Some(" + value + ")";
const error = value => opt(({ invalid:"Code::InvalidRequest", stale:"Code::StaleFrontier" })[value] ?? null);
const frame = value => opt(({ closed:"ServerFrame::OriginalClosed {request_id:41}", unavailable:"ServerFrame::OriginalError {request_id:41,code:Code::Unavailable}", invalid:"ServerFrame::OriginalError {request_id:41,code:Code::InvalidRequest}", progress:"ServerFrame::OriginalProgress" })[value] ?? null);
const cases = rows.map(r => [JSON.stringify(r.name),frame(r.event),error(r.pending),r.deny,r.active,r.cancelled,opt(r.settled),error(r.expected_pending),frame(r.reply)].join(",")).map(row=>"("+row+")").join(",\n");
const pinned = fs.readFileSync("rust-toolchain.toml", "utf8").match(/^channel = "([^"]+)"/m)[1];
const toolchains = path.join(os.homedir(), ".rustup", "toolchains");
const rustc = process.platform === "win32" ? "rustc.exe" : "rustc";
const installed = fs.readdirSync(toolchains).find(entry => entry.startsWith(pinned) && fs.existsSync(path.join(toolchains, entry, "bin", rustc)));
if (!installed) throw Error("missing pinned Rust compiler");
const target = path.join(path.dirname(fixture), "🗑️generated", "original-retirement-events");
fs.mkdirSync(target, {recursive:true});
try {
  const code = path.join(target,"case.rs");
  const bin = path.join(target,process.platform==="win32"?"case.exe":"case");
  fs.writeFileSync(code, [
    'use std::task::{Context,Poll,Waker};use std::future::Future;',
    '#[derive(Debug,Clone,Copy,PartialEq,Eq)] enum OriginalErrorCode {InvalidRequest,Unavailable,StaleFrontier}',
    'type Code=OriginalErrorCode;',
    '#[derive(Debug,Clone,Copy,PartialEq,Eq)] enum ServerFrame{OriginalClosed{request_id:u64},OriginalMissing,OriginalError{request_id:u64,code:Code},OriginalProgress}',
    'struct DocumentOriginalResponse{frame:ServerFrame,authority:Option<()>}',
    'struct Work{request_id:u64,cancelled:bool}',
    'impl Work{fn finished(&self,frame:&ServerFrame)->bool{!matches!(frame,ServerFrame::OriginalProgress)} fn cancel(&mut self){self.cancelled=true}}',
    'struct Live{id:u64}',
    'async fn send_original_frame(s:&mut Vec<ServerFrame>,_:&str,f:&ServerFrame)->bool{s.push(*f);true}',
    'async fn publish_original_response(s:&mut Vec<ServerFrame>,_:&str,deny:&bool,_:&(),_:&u64,event:DocumentOriginalResponse)->Result<bool,Code>{if *deny{return Err(Code::StaleFrontier)}s.push(event.frame);Ok(true)}',
    'async fn run(frame:Option<ServerFrame>,mut original_retirement_error:Option<Code>,state:bool)->(bool,bool,Option<u64>,Option<Code>,Option<ServerFrame>){',
    'let mut replies=Vec::new(); let sender=&mut replies;let document_id="fixture";let socket_grant=();let socket_live=Live{id:1};',
    'let mut original_work=Some(Work{request_id:41,cancelled:false});let mut settled_original_request=None;',
    'for event in [frame.map(|frame|DocumentOriginalResponse{frame,authority:None})] {',dispatch,'}',
    'assert!(replies.len()<=1);(original_work.is_some(),original_work.is_some_and(|work|work.cancelled),settled_original_request,original_retirement_error,replies.pop()) }',
    'fn main(){ for (name,frame,before,deny,active,cancelled,settled,pending,reply) in ['+cases+'] { let mut check=std::pin::pin!(run(frame,before,deny));let mut cx=Context::from_waker(Waker::noop());let Poll::Ready(got)=check.as_mut().poll(&mut cx) else{panic!("dispatch stalled")};assert_eq!(got,(active,cancelled,settled,pending,reply),"{name}");println!("{name}");}}',
  ].join("\n"));
  const run = (binary, args) => {const result=spawnSync(binary,args,{stdio:"inherit"}); if(result.status!==0) throw Error("test failed "+result.status);};
  run(path.join(toolchains,installed,"bin",rustc),["--edition=2024","-A","warnings",code,"-o",bin]);
  run(bin,[]);
} finally {fs.rmSync(target,{recursive:true,force:true});}
