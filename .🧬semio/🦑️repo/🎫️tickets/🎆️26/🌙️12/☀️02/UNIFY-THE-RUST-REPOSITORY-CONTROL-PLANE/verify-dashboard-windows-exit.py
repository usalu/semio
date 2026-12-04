"""🪟️ Verify the real Windows PTY exit classifier against controlled Win32 observations."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile

root=Path(__file__).resolve().parent
repo=next(path for path in root.parents if (path/"Cargo.toml").is_file())
generated=root/"🗑️generated"
modules=repo/"🧰️framework"
implementation=modules/"🔨️modules/🖱️ui/⌨️tui/🚇️pty/🪟️windows-impl/🏃️pty-process-impl/🦀️.rs"
fixture=modules/"🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/🌀️control-plane/exit-status.json"
source=implementation.read_text()
begin=source.index("    pub fn try_wait(")
end=source.index("\n    pub fn pid(",begin)
program=r"""
#![allow(non_snake_case,dead_code,unused_unsafe)]
struct Pty { process: Process }
struct Process { wait:u32, code:u32 }
impl Process { fn raw(&self)->&Self{self} }
#[derive(Debug)]
struct PtyError;
fn err(_: &str)->PtyError{PtyError}
const WAIT_TIMEOUT:u32=258;
const WAIT_OBJECT_0:u32=0;
const STILL_ACTIVE:u32=259;
const CONTROL_C_EXIT:u32=0xc000013a;
fn WaitForSingleObject(process:&Process,_:u32)->u32{process.wait}
fn GetExitCodeProcess(process:&Process,target:&mut u32)->i32{
    assert_eq!(process.wait,WAIT_OBJECT_0);
    *target=process.code;
    1
}
"""+"\nimpl Pty {\n"+source[begin:end]+r"""
}
fn main(){
    let mut args=std::env::args().skip(1);
    let wait=match args.next().unwrap().as_str(){"running"=>WAIT_TIMEOUT,"signaled"=>WAIT_OBJECT_0,_=>panic!("invalid state")};
    let raw=args.next().unwrap().parse().unwrap();
    let mut pty=Pty{process:Process{wait,code:raw}};
    match pty.try_wait().unwrap(){Some(code)=>println!("{code}"),None=>println!("null")}
}
"""
finish_start=source.index("    pub fn finish(")
finish_end=source.index("\n    /// 🧰",finish_start)
close_program=r"""
#![allow(dead_code)]
use std::sync::mpsc::{channel,sync_channel,Receiver,Sender,SyncSender};
use std::time::Duration;
struct Pty { hpcon:Option<Console>, console_close:SyncSender<Console> }
struct Console { entered:Sender<()>, drain:Receiver<()> }
impl Drop for Console {
    fn drop(&mut self){
        self.entered.send(()).unwrap();
        self.drain.recv().unwrap();
    }
}
"""+"\nimpl Pty {\n"+source[finish_start:finish_end]+r"""
}
fn main(){
    let (closing,waiting)=sync_channel(1);
    let (entered,closing_started)=channel();
    let (drained,drain)=channel();
    let (returned,finish_done)=channel();
    let console=Console{entered,drain};
    let clerk=std::thread::spawn(move || {
        drop(waiting.recv());
    });
    let master=std::thread::spawn(move || {
        let mut pty=Pty{hpcon:Some(console),console_close:closing};
        pty.finish();
        pty.finish();
        returned.send(()).unwrap();
    });
    closing_started.recv_timeout(Duration::from_secs(2)).unwrap();
    let responsive=finish_done.recv_timeout(Duration::from_millis(150)).is_ok();
    drained.send(()).unwrap();
    master.join().unwrap();
    let _=clerk.join();
    println!("{responsive}");
    let (closing,waiting)=sync_channel(1);
    drop(waiting);
    let (entered,_closing_started)=channel();
    let (drained,drain)=channel();
    drained.send(()).unwrap();
    let mut pty=Pty{hpcon:Some(Console{entered,drain}),console_close:closing};
    pty.finish();
    println!("{}",pty.hpcon.is_some());
}
"""
rustc=os.environ.get("SEMIO_WAIT_ORACLE_RUSTC","rustc")
with tempfile.TemporaryDirectory(prefix="win-exit-",dir=generated) as scratch:
    directory=Path(scratch)
    src,exe=directory/"probe.rs",directory/("probe.exe" if os.name=="nt" else "probe")
    src.write_text(program)
    subprocess.run([rustc,"--edition=2024",src,"-o",exe],check=True)
    for row in json.loads(fixture.read_text())["windowsWaits"]:
        actual=json.loads(subprocess.check_output([exe,row["wait"],str(row["raw"])],text=True))
        print(json.dumps({"input":row,"actual":actual}),flush=True)
        assert actual==row["code"]

    src.write_text(close_program)
    subprocess.run([rustc,"--edition=2024",src,"-o",exe],check=True)
    responsive,retained=map(json.loads,subprocess.check_output([exe],text=True).splitlines())
    print(json.dumps({"finishReturnsWhileOutputWaits":responsive,"missingWaiterPreservesOwnership":retained}),flush=True)
    assert responsive is True and retained is True
