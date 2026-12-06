//! 🪢️ Owns process groups and Job Objects for registered children.

#![cfg_attr(windows, feature(windows_process_extensions_raw_attribute))]

#[path = "../🏗️build/📜️run-record/🧵️tee/🦀️.rs"]
pub mod tool_streams;


#[path = "capture-text.rs"]
pub mod capture_text;

use std::io;
use std::process::{Child, Command, ExitStatus};
use std::sync::{Condvar, Mutex};
use std::time::Instant;

#[cfg(windows)]
#[path = "../../⚙️runtime/🚀️process/🪟️windows-child/🦀️.rs"]
mod windows_child;

use admitted::termination_waits;

fn watch<T>(mut tick: impl FnMut(bool) -> bool + Send, run: impl FnOnce() -> T) -> T {
    let done = Mutex::new(false);
    let wake = Condvar::new();
    let (poll, _) = termination_waits();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let mut finished = done.lock().expect("tool completion lock");
            while !tick(*finished) {
                finished = wake.wait_timeout(finished, poll).expect("tool completion lock").0;
            }
        });
        let result = run();
        *done.lock().expect("tool completion lock") = true;
        wake.notify_one();
        result
    })
}

pub struct Completion {
    pub exit: Option<i32>,
    pub child_signal: Option<i32>,
    pub interruption: Option<i32>,
    pub timed_out: bool,
}

impl Completion {
    pub fn tool_code(&self) -> i32 {
        self.interruption.or(self.child_signal).map(|number| 128 + number).or(self.exit).unwrap_or(1)
    }
}

#[cfg(unix)]
pub fn drive_tool(command: &mut Command, timeout: Option<Instant>, cancelled:Option<&(dyn Fn()->bool+Sync)>, mut progress: impl FnMut() + Send, wait: impl FnOnce(Child, &mut dyn FnMut()) -> io::Result<ExitStatus>) -> io::Result<Completion> {
    use std::os::unix::process::{CommandExt, ExitStatusExt};
    use std::sync::atomic::{AtomicI32, Ordering::Relaxed};

    static GROUP: AtomicI32 = AtomicI32::new(0);
    static INTERRUPT: AtomicI32 = AtomicI32::new(0);
    const TERM: i32 = 15;
    const SIGNALS: [i32; 2] = [2, TERM];
    const KILL: i32 = 9;
    unsafe extern "C" {
        fn signal(number: i32, handler: usize) -> usize;
        fn kill(pid: i32, number: i32) -> i32;
        fn setsid() -> i32;
    }
    extern "C" fn interrupt(number: i32) {
        let _ = INTERRUPT.compare_exchange(0, number, Relaxed, Relaxed);
        let group = GROUP.load(Relaxed);
        if group > 0 { unsafe { kill(-group, TERM); } }
    }
    struct Signals([usize; 2]);
    impl Drop for Signals {
        fn drop(&mut self) {
            GROUP.store(0, Relaxed);
            for (number, old) in SIGNALS.into_iter().zip(self.0) {
                if old != usize::MAX { unsafe { signal(number, old); } }
            }
        }
    }

    let signals=if cancelled.is_none(){
        INTERRUPT.store(0, Relaxed);
        let signals=Signals(SIGNALS.map(|number|unsafe{signal(number,interrupt as *const () as usize)}));
        if signals.0.contains(&usize::MAX){return Err(io::Error::last_os_error());}
        Some(signals)
    }else{None};
    unsafe{command.pre_exec(||if setsid()>=0{Ok(())}else{Err(io::Error::last_os_error())});}
    let child=command.spawn()?;
    let group=child.id() as i32;
    if signals.is_some(){
        GROUP.store(group,Relaxed);
        let interrupted=INTERRUPT.load(Relaxed);
        if interrupted!=0{interrupt(interrupted);}
    }
    let mut scoped_interrupt=false;
    let (_, grace) = termination_waits();
    let mut deadline = None;
    let mut timed_out = false;
    let status = watch(|finished| {
        if !finished { progress(); }
        if !scoped_interrupt&&cancelled.is_some_and(|check|check()){
            scoped_interrupt=true;
            unsafe{kill(-group,TERM);}
        }
        let interrupted=scoped_interrupt||signals.is_some()&&INTERRUPT.load(Relaxed)!=0;
        if !interrupted&&!timed_out {
            if finished || timeout.is_none_or(|limit| Instant::now() < limit) { return finished; }
            timed_out = true;
            unsafe { kill(-group, TERM); }
        }
        if finished && unsafe { kill(-group, 0) } != 0 { return true; }
        if Instant::now() < *deadline.get_or_insert_with(|| Instant::now() + grace) { return false; }
        unsafe { kill(-group, KILL); }
        true
    }, || wait(child, &mut || {}));
    let number=if scoped_interrupt{2}else if signals.is_some(){INTERRUPT.load(Relaxed)}else{0};
    drop(signals);
    status.map(|value| Completion { exit: value.code(), child_signal: value.signal(), interruption: (number != 0).then_some(number), timed_out })
}

#[cfg(windows)]
pub fn drive_tool(command: &mut Command, timeout: Option<Instant>, cancelled:Option<&(dyn Fn()->bool+Sync)>, mut progress: impl FnMut() + Send, wait: impl FnOnce(Child, &mut dyn FnMut()) -> io::Result<ExitStatus>) -> io::Result<Completion> {
    use crate::windows_child::{ChildJob, configure_console};
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
    static INTERRUPT: AtomicBool = AtomicBool::new(false);
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetConsoleCtrlHandler(handler: Option<unsafe extern "system" fn(u32) -> i32>, add: i32) -> i32;
    }
    unsafe extern "system" fn interrupt(event: u32) -> i32 {
        if !matches!(event, 0 | 1) { return 0; }
        INTERRUPT.store(true, Relaxed);
        1
    }
    struct Console;
    impl Drop for Console {
        fn drop(&mut self) { unsafe { SetConsoleCtrlHandler(Some(interrupt), 0); } }
    }

    configure_console(command);
    let _console=if cancelled.is_none(){
        INTERRUPT.store(false,Relaxed);
        (unsafe{SetConsoleCtrlHandler(Some(interrupt),1)}!=0).then_some(Console)
    }else{None};
    let (child,job)=ChildJob::spawn(command,false)?;
    let mut timed_out=false;
    let mut interrupted=false;
    let status = watch(|finished| {
        if !finished { progress(); }
        interrupted=cancelled.map_or_else(||INTERRUPT.load(Relaxed),|check|check());
        if !interrupted {
            if finished || timeout.is_none_or(|limit| Instant::now() < limit) { return finished; }
            timed_out = true;
        }
        let _ = job.terminate(130);
        true
    }, || wait(child, &mut || { let _ = job.terminate(1); }));
    status.map(|value| Completion {
        exit: Some(crate::windows_child::exit_code(value)),
        child_signal: None, interruption: (interrupted||cancelled.is_none()&&INTERRUPT.load(Relaxed)).then_some(2), timed_out,
    })
}


#[path = "🎟️admitted/🦀️.rs"]
mod admitted;
pub use admitted::{run_admitted, Settlement, Stop};
