import assert from "node:assert/strict";
import {spawn,type ChildProcess} from "node:child_process";
import {mkdir,readFile,writeFile} from "node:fs/promises";
import type {Duplex} from "node:stream";
import {fileURLToPath} from "node:url";

const workspace=new URL("../../../../../../../",import.meta.url);
const build=new URL("./🗑️generated/",import.meta.url);
const binary=fileURLToPath(new URL(process.platform==="win32"?"native-platform-pipe-proof.exe":"native-platform-pipe-proof",build));

if(process.argv.includes("--prepare")){
 const source=await readFile(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🔌️client/🧰️wire-helpers-and-credentials/🦀️.rs",workspace),"utf8");
 const slice=(start:string,end:string)=>{
  const first=source.indexOf(start),last=source.indexOf(end,first+start.length);
  assert(first>=0&&last>first);
  return source.slice(first,last);
 };
 const reader=[
  slice("pub struct WipeBytes","pub(super) struct WipeSecretText"),
  slice("impl Drop for WipeBytes","struct WipeDslValue"),
  slice('#[cfg(not(target_arch = "wasm32"))]\nfn take_inherited_private_pipe',"#[cfg(all(test, not(target_arch"),
  slice("#[cfg(windows)]\nfn inherited_windows_file","//#endregion"),
 ].join("\n");
 await mkdir(build,{recursive:true});
 await writeFile(new URL("native-platform-pipe-proof.rs",build),"mod reader {\n#[derive(Debug)] pub enum DirectoryClientError { Unauthorized }\n"+reader+"\n}\n"+"fn main() {\n    let mut args = std::env::args().skip(1);\n    let framing = args.next().expect(\"framing\");\n    let disposition = args.next().expect(\"disposition\");\n    #[cfg(windows)]\n    let original = {\n        unsafe extern \"C\" { fn _get_osfhandle(fd: i32) -> isize; }\n        let handle = unsafe { _get_osfhandle(3) };\n        assert_ne!(handle, -1, \"fd 3 was not inherited\");\n        handle\n    };\n    let bytes = match framing.as_str() {\n        \"text\" => reader::take_inherited_private_text(512),\n        \"frame\" => reader::take_inherited_private_frame(),\n        _ => panic!(\"unknown framing\"),\n    };\n    match (disposition.as_str(), bytes) {\n        (\"reject\", Err(_)) => {}\n        (\"accept\", Ok(bytes)) => {\n            let value = std::str::from_utf8(&bytes.bytes).expect(\"UTF-8\");\n            assert!(value.contains(\"synthetic\"), \"unexpected content\");\n            assert!(value.contains(\"Grüße\"), \"UTF-8 was altered\");\n        }\n        _ => panic!(\"wrong pipe admission\"),\n    }\n    #[cfg(unix)]\n    {\n        unsafe extern \"C\" { fn fcntl(fd: i32, command: i32, ...) -> i32; }\n        assert_eq!(unsafe { fcntl(3, 1) }, -1, \"fd 3 was not consumed and closed\");\n    }\n    #[cfg(windows)]\n    {\n        use std::ffi::c_void;\n        unsafe extern \"system\" { fn GetHandleInformation(handle: *mut c_void, flags: *mut u32) -> i32; }\n        let mut flags = 0;\n        assert_eq!(unsafe { GetHandleInformation(original as *mut c_void, &mut flags) }, 0, \"CRT source handle was not closed\");\n    }\n}\n" );
}else{
 const {deliverCredentialEnvelopeToChild}=await import(new URL("🌎️hub/🔐️auth/📤️credential-delivery/🟦️.ts",workspace).href);
 const {spawnOwnedBunCommandV1,publishOwnedAuxiliaryInputV1}=await import(new URL("🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/📥️auxiliary/🟦️.ts",workspace).href);
 const origin="http://127.0.0.1:7777";
 const generation=JSON.stringify({schema:"semio.native.generation-channel/v1",port:7777,capability:"a".repeat(64)});
 const envelope={clientClass:"native",sessionId:"synthetic Grüße",authorizationGeneration:1,expiresAt:Date.now()+30000,capability:"session.v1."+"b".repeat(32)+"."+"c".repeat(64)};
 const ordinary=Buffer.from(JSON.stringify({message:"synthetic Grüße"}));
 function finish(child:ChildProcess):Promise<void>{
  return new Promise((resolve,reject)=>{
   let stderr="";
   child.stderr?.setEncoding("utf8").on("data",chunk=>stderr+=chunk);
   child.once("error",reject);
   child.once("close",code=>code===0?resolve():reject(new Error(stderr||String(code))));
  });
 }
 function plain(framing:string,disposition:string,bytes:Buffer):Promise<void>{
  const child=spawn(binary,[framing,disposition],{stdio:["ignore","ignore","pipe","pipe"],windowsHide:true});
  const result=finish(child);
  (child.stdio[3] as Duplex).end(bytes);
  return result;
 }
 await finish(await deliverCredentialEnvelopeToChild(binary,["frame","accept"],envelope,"native",origin,process.env,undefined,undefined,generation));
 assert.equal(envelope.capability,"");
 if(process.platform==="win32"){
  const child=spawn(binary,["text","accept"],{env:{...process.env,SEMIO_NATIVE_GENERATION_FD:"3"},stdio:["ignore","ignore","pipe","pipe"],windowsHide:true});
  const outcome=finish(child);
  let refusal:unknown;
  await publishOwnedAuxiliaryInputV1(child.stdio[3] as Duplex,ordinary.toString("utf8"),error=>{refusal=error});
  await outcome;
  assert.equal(refusal,undefined);
 }else{
  const child=spawnOwnedBunCommandV1(binary,["text","accept"],process.cwd(),{SEMIO_NATIVE_GENERATION_FD:"3"},{input:"inherit",output:false,auxiliary:true});
  child.stderr.resume();
  const outcome=new Promise<void>((resolve,reject)=>{
   child.once("error",reject);
   child.once("close",code=>code===0?resolve():reject(new Error("ordinary Bun fd3 child exited "+String(code))));
  });
  let refusal:unknown;
  await publishOwnedAuxiliaryInputV1(child.auxiliary,ordinary.toString("utf8"),error=>{refusal=error});
  await outcome;
  assert.equal(refusal,undefined);
 }
 const frame=Buffer.concat([Buffer.from([0,0,0,ordinary.length]),ordinary]);
 for(const [framing,outcome,bytes] of [
  ["text","accept",ordinary],
  ["text","reject",Buffer.alloc(0)],
  ["text","reject",Buffer.alloc(513,65)],
  ["text","reject",Buffer.from([255])],
  ["frame","reject",frame.subarray(0,-1)],
  ["frame","reject",Buffer.concat([frame,Buffer.from([0])])],
  ["frame","reject",Buffer.from([0,0,0,0])],
  ["frame","reject",Buffer.from([0,0,64,1])],
 ] as const) await plain(framing,outcome,bytes);
 console.log("Passed 10 actual fd3 cases on "+process.platform);
}
