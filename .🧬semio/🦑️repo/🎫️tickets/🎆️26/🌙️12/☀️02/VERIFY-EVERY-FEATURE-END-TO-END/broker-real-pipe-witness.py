from pathlib import Path
import subprocess

root=Path(__file__).resolve().parents[7]
ticket=Path(__file__).resolve().parent
path=root/'🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🦀️.rs'
source=path.read_text(encoding="utf-8")
def section(start,end):
 i=source.index(start)
 return source[i:source.index(end,i)]
busy=section('fn pipe_busy(', '\n}\n')+'\n}'
retry=section('fn retry_while<', '\n}\n')+'\n}'
inner=section('const PIPE_BUSY_ATTEMPTS:', ';')+';'
delay=section('const PIPE_BUSY_DELAY:', ';')+';'
open_call='retry_while(|| std::fs::OpenOptions::new().read(true).write(true).open(endpoint), pipe_busy, PIPE_BUSY_ATTEMPTS, PIPE_BUSY_DELAY)'
assert open_call in source
harness=r'''
use std::time::Duration;
use std::ptr::null_mut;
#[link(name="kernel32")]
unsafe extern "system" {
 fn CreateNamedPipeW(name:*const u16,open:u32,mode:u32,max:u32,out:u32,input:u32,timeout:u32,security:*mut std::ffi::c_void)->*mut std::ffi::c_void;
 fn ConnectNamedPipe(handle:*mut std::ffi::c_void,overlapped:*mut std::ffi::c_void)->i32;
 fn DisconnectNamedPipe(handle:*mut std::ffi::c_void)->i32;
 fn CloseHandle(handle:*mut std::ffi::c_void)->i32;
}
#[test]
fn real_saturated_pipe_recovers_after_release(){
 let endpoint_owned=format!(r"\\.\pipe\semio-proof-{}",std::process::id());
 let endpoint=endpoint_owned.as_str();
 let wide:Vec<u16>=endpoint.encode_utf16().chain([0]).collect();
 let server=unsafe{CreateNamedPipeW(wide.as_ptr(),3,0,1,4096,4096,0,null_mut())};
 assert_ne!(server as isize,-1,"server: {}",std::io::Error::last_os_error());
 let client=std::fs::OpenOptions::new().read(true).write(true).open(endpoint).expect("occupy only instance");
 unsafe{ConnectNamedPipe(server,null_mut());}
 let error=std::fs::OpenOptions::new().read(true).write(true).open(endpoint).unwrap_err();
 assert_eq!(error.raw_os_error(),Some(231));
 assert!(pipe_busy(&error));
 let server_address=server as usize;
 let release=std::thread::spawn(move||{std::thread::sleep(Duration::from_millis(300));drop(client);assert_ne!(unsafe{DisconnectNamedPipe(server_address as *mut _)},0);let connected=unsafe{ConnectNamedPipe(server_address as *mut _,null_mut())};if connected==0{assert_eq!(std::io::Error::last_os_error().raw_os_error(),Some(535));}});
 let started=std::time::Instant::now();
 let reopened=OPEN_CALL.expect("same production open path after release");
 assert!(started.elapsed()>=Duration::from_millis(150));
 drop(reopened);
 release.join().unwrap();
 assert_ne!(unsafe{CloseHandle(server)},0);
 println!("actual OS error 231; reopened after {:?}",started.elapsed());
}
'''.replace("OPEN_CALL",open_call)
generated=next(x for x in ticket.iterdir() if x.name.endswith("generated"))
rs=generated/'broker-real-pipe-witness.rs'
exe=generated/'broker-real-pipe-witness.exe'
rs.write_text(harness[:harness.index("#[test]")]+inner+'\n'+delay+'\n'+busy+'\n'+retry+'\n'+harness[harness.index("#[test]"):],encoding="utf-8")
subprocess.run(['repo','tools','exec','--light','rustup','--','run','nightly-2026-07-20','rustc','--edition=2021','--test',str(rs),'-o',str(exe)],cwd=root,check=True)
raise SystemExit(subprocess.run([str(exe),'--nocapture'],cwd=root,timeout=40).returncode)
