const fs = require("node:fs");
const path = require("node:path");
const os = require("node:os");
const {spawnSync} = require("node:child_process");
const [source, fixture] = process.argv.slice(2);
const rustSource = fs.readFileSync(source, "utf8");
const opening = rustSource.indexOf("                            ClientFrame::OriginalOpen { request_id, link_id, frontier } => {");
const closing = rustSource.indexOf("                            ClientFrame::OriginalUploadOpen {", opening);
if (opening < 0 || closing < 0) throw Error("missing original socket dispatch");
const dispatch = rustSource.slice(opening, closing);
const cases = JSON.parse(fs.readFileSync(fixture, "utf8")).map(test => {
  const values = test.ids.map((id, i) => {
    switch (test.frames[i]) {
      case "cancel": return "ClientFrame::OriginalCancel {request_id:" + id + "}";
      case "read": return "ClientFrame::OriginalRead {request_id:" + id + ",offset:0,length:1}";
      case "open": return "ClientFrame::OriginalOpen {request_id:" + id + ',link_id:String::new(),frontier:Frontier{document_id:("test".into(),)}}';
      default: throw Error("bad socket frame");
    }
  });
  const result = 'vec![' + test.replies.map(id => 'ServerFrame::OriginalClosed{request_id:' + id + '}') + ']';
  return '(' + JSON.stringify(test.name) + ',vec![' + values.join(",") + '],'+test.remaining+','+test.cancelled+','+result+')';
}).join(",\n");
const pinned = fs.readFileSync("rust-toolchain.toml", "utf8").match(/^channel = "([^"]+)"/m)[1];
const toolchains = path.join(os.homedir(), ".rustup", "toolchains");
const rustc = process.platform === "win32" ? "rustc.exe" : "rustc";
const installed = fs.readdirSync(toolchains).find(entry => entry.startsWith(pinned) && fs.existsSync(path.join(toolchains, entry, "bin", rustc)));
if (!installed) throw Error("missing pinned Rust compiler");
const target = path.join(path.dirname(fixture), "🗑️generated", "original-cancel-dispatch");
fs.mkdirSync(target, {recursive:true});
try {
  const code = path.join(target,"case.rs");
  const bin = path.join(target,process.platform==="win32"?"case.exe":"case");
  fs.writeFileSync(code, [
    'use std::sync::{Arc,Weak}; use std::task::{Context,Poll,Waker}; use std::future::Future;',
    'struct Frontier { document_id:(String,) }',
    'enum ClientFrame { OriginalOpen{request_id:u64,link_id:String,frontier:Frontier},OriginalRead{request_id:u64,offset:u64,length:u32},OriginalCancel{request_id:u64} }',
    '#[derive(Debug,PartialEq,Eq)] enum OriginalErrorCode {InvalidRequest}',
    '#[derive(Debug,PartialEq,Eq)] enum ServerFrame { OriginalClosed{request_id:u64},OriginalError{request_id:u64,code:OriginalErrorCode} }',
    'struct DocumentOriginalWork{ request_id:u64,cancelled:bool }',
    'impl DocumentOriginalWork { fn is_cancelled(&self)->bool{self.cancelled} fn cancel(&mut self){self.cancelled=true} fn read(&mut self,_:u64,_:u32)->bool{true} fn start(_:(),_:Weak<()>,request_id:u64,_:Frontier,_:String)->Self{Self{request_id,cancelled:false}} }',
    'fn original_frame_frontier(frontier:Frontier)->Frontier{frontier}',
    'async fn send_original_frame(sender:&mut Vec<ServerFrame>,_:&str,f:&ServerFrame)->bool{ match f {ServerFrame::OriginalClosed{request_id} => sender.push(ServerFrame::OriginalClosed{request_id:*request_id}),ServerFrame::OriginalError{request_id,..} => sender.push(ServerFrame::OriginalError{request_id:*request_id,code:OriginalErrorCode::InvalidRequest})};true}',
    'async fn run(frames:Vec<ClientFrame>)->(u64,bool,Vec<ServerFrame>){let mut replies=Vec::new();let sender=&mut replies;let document_id="test";let state=();let socket_live=Arc::new(());let mut original_request_sequence=41;let mut original_work=Some(DocumentOriginalWork{request_id:41,cancelled:false});',
    'for frame in frames { match frame {', dispatch, '} }',
    '(original_work.as_ref().map(|w|w.request_id).unwrap_or(0),original_work.is_some_and(|w|w.cancelled),replies) }',
    'fn main(){ for (name,frames,id,cancelled,want) in ['+cases+'] { let mut check=std::pin::pin!(run(frames)); let mut context=Context::from_waker(Waker::noop()); let Poll::Ready(got)=check.as_mut().poll(&mut context) else{panic!("dispatch stalled")}; assert_eq!(got,(id,cancelled,want),"{name}");println!("{name}"); }}',
  ].join("\n"));
  const run = (binary, args) => {const result=spawnSync(binary,args,{stdio:"inherit"}); if(result.status!==0) throw Error("test failed "+result.status);};
  run(path.join(toolchains,installed,"bin",rustc),["--edition=2024","-A","warnings",code,"-o",bin]);
  run(bin,[]);
} finally {fs.rmSync(target,{recursive:true,force:true});}
