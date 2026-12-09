//! 🪢️ Owns process groups and Job Objects for registered children.

#![cfg_attr(windows, feature(windows_process_extensions_raw_attribute))]

#[path = "../🏗️build/📜️run-record/🧵️tee/🦀️.rs"]
pub mod tool_streams;


#[path = "capture-text.rs"]
pub mod capture_text;

#[path = "🧾️kill-record/🦀️.rs"]
pub mod kill_record;

use std::io;
use std::process::{Child, Command, ExitStatus};
use std::sync::{Condvar, Mutex};
use std::time::Instant;

#[cfg(windows)]
#[path = "../../⚙️runtime/🚀️process/🪟️windows-child/🦀️.rs"]
pub mod windows_child;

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

/// 📨️ Ends `child` (SIGKILL, TerminateProcess on Windows) after noting sender, target and reason in the shared kill journal that the death note of the target and `repo capacity status` read; a child that is gone is not an error.
/// @see ../../🎛️owned-execution/🪦️death-note/🟦️.ts
pub fn kill_child(child: &mut Child, reason: &str) -> io::Result<()> {
    kill_record::record_kill(child.id() as i32, "KILL", reason);
    child.kill()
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

/// 📡 Relays both streams of an owned process and observes each stdout chunk before forwarding it.
pub fn relay_observed(
    mut command: Command,
    cancelled: &(dyn Fn() -> bool + Sync),
    observe: &(dyn Fn(&[u8]) + Sync),
) -> io::Result<i32> {
    use std::{process::Stdio, sync::atomic::{AtomicBool, Ordering}};
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    drive_tool(&mut command, None, Some(cancelled), || {}, |mut child, release| {
        let output = child.stdout.take().expect("piped output");
        let errors = child.stderr.take().expect("piped diagnostics");
        let exited = AtomicBool::new(false);
        std::thread::scope(|scope| {
            let out = scope.spawn(|| tool_streams::relay(output, io::stdout(), &exited, observe));
            let err = scope.spawn(|| tool_streams::relay(errors, io::stderr(), &exited, |_| {}));
            let status = child.wait();
            exited.store(true, Ordering::Release);
            release();
            for pipe in [out, err] {
                if let Err(error) = pipe.join().map_err(|_| io::Error::other("owned stream relay failed"))? {
                    if error.kind() != io::ErrorKind::BrokenPipe { return Err(error); }
                }
            }
            status
        })
    }).map(|completion| completion.tool_code())
}

#[cfg(test)]
#[path = "🧪️tests/relay-observed.rs"]
mod relay_observed_tests;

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
    let record = |target: i32, signal: &str, reason: &str| kill_record::record_kill(target, signal, reason);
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
    let mut noted = false;
    let status = watch(|finished| {
        if !finished { progress(); }
        if !scoped_interrupt&&cancelled.is_some_and(|check|check()){
            scoped_interrupt=true;
            record(-group,"TERM","cancellation");
            unsafe{kill(-group,TERM);}
        }
        let interrupted=scoped_interrupt||signals.is_some()&&INTERRUPT.load(Relaxed)!=0;
        if interrupted&&!scoped_interrupt&&!noted{noted=true;record(-group,"TERM","SIGINT or SIGTERM received by the parent, forwarded to the group");}
        if !interrupted&&!timed_out {
            if finished || timeout.is_none_or(|limit| Instant::now() < limit) { return finished; }
            timed_out = true;
            record(-group, "TERM", "timeout");
            unsafe { kill(-group, TERM); }
        }
        if finished && unsafe { kill(-group, 0) } != 0 { return true; }
        if Instant::now() < *deadline.get_or_insert_with(|| Instant::now() + grace) { return false; }
        record(-group, "KILL", if interrupted { "grace after interrupt ended" } else { "grace after timeout ended" });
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

#[cfg(all(test, unix))]
mod kill_child_tests {
    use super::kill_child;
    use std::process::Command;

    #[test]
    fn notes_the_child_and_the_reason_before_it_ends_the_child() {
        let mut child = Command::new("sleep").arg("30").spawn().expect("sleep starts");
        let pid = child.id();
        kill_child(&mut child, "cancellation of the kill-child test").expect("the child is ended");
        assert!(child.wait().expect("the child is reaped").code().is_none(), "ended by a signal");
        let directory = std::env::temp_dir().join("semio-repo").join(unsafe { getuid() }.to_string()).join("stop-requests");
        let found = std::fs::read_dir(directory).expect("the journal directory exists").filter_map(Result::ok).any(|entry| {
            std::fs::read_to_string(entry.path()).is_ok_and(|text| text.contains(&format!("\"target\":{pid}")) && text.contains("\"signal\":\"SIGKILL\"") && text.contains("cancellation of the kill-child test"))
        });
        assert!(found, "the journal names the child, the signal and the reason");
    }

    unsafe extern "C" { fn getuid() -> u32; }
}
