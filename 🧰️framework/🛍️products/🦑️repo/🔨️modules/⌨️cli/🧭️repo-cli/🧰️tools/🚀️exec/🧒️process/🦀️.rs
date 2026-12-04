//! 🧒️ Owns child execution, cancellation, and terminal or bounded output.
use crate::repo_cli::run_record::{tee, Run};
use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

const TERMINATION_POLICY: &str = include_str!("../../../../../../../../🔨️modules/🏃️process/🪓️termination/🧬️schema/🔣️.json");

fn termination_waits() -> (Duration, Duration) {
    let policy: serde_json::Value = serde_json::from_str(TERMINATION_POLICY).expect("owned tool termination policy");
    let policy = &policy["definitions"]["Policy"]["const"];
    let millis = |name| Duration::from_millis(policy[name].as_u64().expect("termination timeout"));
    (millis("pollMilliseconds"), millis("graceMilliseconds"))
}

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

pub(crate) fn run(command: Command, record: Option<Run>) -> i32 {
    run_with_stdout(command, record, io::stdout())
}

pub(crate) fn registered_tool(root: &std::path::Path, directory: &std::path::Path, args: &[String], stdout: Option<&mut (dyn Write + Send)>) -> Result<i32, semio_framework_repo_cli_command_framework::CliError> {
    let (tool, tail) = args.split_first().ok_or("Missing registered tool")?;
    let mut command = Command::new(std::env::current_exe().map_err(|error| error.to_string())?);
    command.arg("--repo").arg(root).args(["tools", "exec", "--cwd"]).arg(directory).arg(tool).arg("--").args(tail).current_dir(directory);
    Ok(match stdout { Some(sink) => run_with_stdout(command, None, sink), None => run(command, None) })
}

fn run_with_stdout(mut command: Command, record: Option<Run>, stdout: impl Write + Send) -> i32 {
    command.stdin(Stdio::inherit()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let record = Mutex::new(record);
    let status = platform(&mut command, None, None, || {}, |mut child, release| {
        let output = child.stdout.take().expect("piped tool output");
        let errors = child.stderr.take().expect("piped tool errors");
        let exited = AtomicBool::new(false);
        let copy = |bytes: &[u8]| {
            if let Some(run) = record.lock().expect("tool output lock").as_mut() { run.copy(bytes); }
        };
        std::thread::scope(|scope| {
            scope.spawn(|| tee::relay(output, stdout, &exited, copy));
            scope.spawn(|| tee::relay(errors, io::stderr(), &exited, copy));
            let status = child.wait();
            exited.store(true, Ordering::Release);
            release();
            status
        })
    });
    let code = status.map(|value| value.tool_code()).unwrap_or_else(|error| {
        let line = format!("Cannot run registered tool / Registriertes Werkzeug kann nicht ausgeführt werden: {error}\n");
        let _ = io::stderr().write_all(line.as_bytes());
        if let Some(record) = record.lock().expect("tool output lock").as_mut() { record.copy(line.as_bytes()); }
        1
    });
    if let Some(record) = record.into_inner().expect("tool output lock") { record.finish(code); }
    code
}

struct Completion {
    exit: Option<i32>,
    child_signal: Option<i32>,
    interruption: Option<i32>,
    timed_out: bool,
}

impl Completion {
    fn tool_code(&self) -> i32 {
        self.interruption.or(self.child_signal).map(|number| 128 + number).or(self.exit).unwrap_or(1)
    }
}

pub(crate) struct Captured {
    pub(crate) exit: Option<i32>,
    pub(crate) interruption: Option<i32>,
    pub(crate) child_signal: Option<i32>,
    pub(crate) stderr: Vec<u8>,
    pub(crate) stdout: Vec<u8>,
    pub(crate) overflow: bool,
}

pub(crate) fn capture(command: Command, timeout: Duration, maximum_bytes: usize, progress: impl FnMut() + Send) -> io::Result<Captured> {
    receive_pipes(command,timeout,maximum_bytes,None::<fn(&[u8])>,None,progress)
}

pub(crate) fn capture_output(command: Command, timeout: Duration, maximum_bytes: usize, progress: impl FnMut() + Send) -> io::Result<Captured> {
    capture_output_scoped(command,timeout,maximum_bytes,None,progress)
}

/// 🌊️ Captures both streams using the caller's existing process cancellation scope.
pub(crate) fn capture_output_scoped(command:Command,timeout:Duration,maximum_bytes:usize,
    cancelled:Option<&(dyn Fn()->bool+Sync)>,progress:impl FnMut()+Send)->io::Result<Captured>{
    if cancelled.is_some_and(|check|check()){return Err(io::ErrorKind::Interrupted.into());}
    let mut buffer=Vec::new();
    let mut overflow=false;
    let mut result=receive_pipes(command,timeout,maximum_bytes,Some(|bytes:&[u8]|{
        let count=maximum_bytes.saturating_sub(buffer.len()).min(bytes.len());
        overflow |= count != bytes.len();
        buffer.extend_from_slice(&bytes[..count]);
    }),cancelled,progress)?;
    result.stdout=buffer;
    result.overflow |= overflow;
    Ok(result)
}

/// 🌊️ Delivers stdout chunks to a bounded decoder while the owned command and its pipes settle.
pub(crate) fn capture_streamed_stdout(command:Command,timeout:Duration,maximum_stderr:usize,consume:impl FnMut(&[u8])+Send,progress:impl FnMut()+Send) -> io::Result<Captured> {
    receive_pipes(command,timeout,maximum_stderr,Some(consume),None,progress)
}

fn receive_pipes(mut command: Command, timeout: Duration, maximum_bytes: usize, output: Option<impl FnMut(&[u8]) + Send>, cancelled:Option<&(dyn Fn()->bool+Sync)>, progress: impl FnMut() + Send) -> io::Result<Captured> {
    command.stdin(Stdio::null()).stdout(if output.is_some() { Stdio::piped() } else { Stdio::null() }).stderr(Stdio::piped());
    let mut stderr = Vec::new();
    let mut overflow = false;
    let completion = platform(&mut command, Some(Instant::now() + timeout), cancelled, progress, |mut child, release| {
        let errors = child.stderr.take().expect("piped child errors");
        let exited = AtomicBool::new(false);
        std::thread::scope(|scope| {
            if let Some(output) = output {
                let stream=child.stdout.take().expect("piped child output");
                let exited=&exited;
                scope.spawn(move || tee::relay(stream,io::sink(),exited,output));
            }
            scope.spawn(|| tee::relay(errors, io::sink(), &exited, |bytes| {
                let size = maximum_bytes.saturating_sub(stderr.len()).min(bytes.len());
                overflow |= size != bytes.len();
                stderr.extend_from_slice(&bytes[..size]);
            }));
            let status = child.wait();
            exited.store(true, Ordering::Release);
            release();
            status
        })
    })?;
    let exit = if completion.timed_out || completion.interruption.is_some() { None } else { completion.exit };
    Ok(Captured { exit, interruption: completion.interruption, child_signal:completion.child_signal, stderr, stdout:Vec::new(), overflow })
}

pub(crate) struct CombinedCapture {
    pub exit: Option<i32>,
    pub signal: Option<i32>,
    pub timed_out: bool,
    pub output: Vec<u8>,
    pub overflow: bool,
}

/// 🧵️ Captures stdout and stderr in one pipe while the owned process tree drains.
pub(crate) fn capture_combined(
    command: Command, timeout: Duration, maximum_bytes: usize,
) -> io::Result<CombinedCapture> {
    capture_combined_with_progress(command,timeout,maximum_bytes,||{})
}

/// 📡️ Captures both streams and reports progress while the owned command is still running.
pub(crate) fn capture_combined_with_progress(
    command:Command,timeout:Duration,maximum_bytes:usize,progress:impl FnMut()+Send,
)->io::Result<CombinedCapture>{
    capture_combined_scoped(command,timeout,maximum_bytes,None,progress)
}

/// 🧷️ Shares caller cancellation without installing competing signal handlers for concurrent children.
pub(crate) fn capture_combined_scoped(
    mut command:Command,timeout:Duration,maximum_bytes:usize,cancelled:Option<&(dyn Fn()->bool+Sync)>,progress:impl FnMut()+Send,
)->io::Result<CombinedCapture>{
    if cancelled.is_some_and(|check|check()){return Err(io::ErrorKind::Interrupted.into());}
    let (input, output) = io::pipe()?;
    command.stdin(Stdio::null()).stdout(Stdio::from(output.try_clone()?)).stderr(Stdio::from(output));
    let mut buffer = Vec::new();
    let mut overflow = false;
    let completion = platform(&mut command, Some(Instant::now() + timeout), cancelled, progress, |mut child, release| {
        let exited = AtomicBool::new(false);
        std::thread::scope(|scope| {
            let relay = scope.spawn(|| tee::relay(input, io::sink(), &exited, |bytes| {
                let length = maximum_bytes.saturating_sub(buffer.len()).min(bytes.len());
                overflow |= length != bytes.len();
                buffer.extend_from_slice(&bytes[..length]);
            }));
            let status = child.wait();
            exited.store(true, Ordering::Release);
            release();
            relay.join().map_err(|_| io::Error::other("owned pipe relay failed"))??;
            status
        })
    })?;
    Ok(CombinedCapture {
        exit: completion.exit,
        signal: completion.interruption.or(completion.child_signal),
        timed_out: completion.timed_out,
        output: buffer,
        overflow,
    })
}

#[cfg(unix)]
fn platform(command: &mut Command, timeout: Option<Instant>, cancelled:Option<&(dyn Fn()->bool+Sync)>, mut progress: impl FnMut() + Send, wait: impl FnOnce(Child, &mut dyn FnMut()) -> io::Result<ExitStatus>) -> io::Result<Completion> {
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
fn platform(command: &mut Command, timeout: Option<Instant>, cancelled:Option<&(dyn Fn()->bool+Sync)>, mut progress: impl FnMut() + Send, wait: impl FnOnce(Child, &mut dyn FnMut()) -> io::Result<ExitStatus>) -> io::Result<Completion> {
    use crate::repo_cli::script_runtime::windows_child::{ChildJob, configure_console};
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
        exit: Some(crate::repo_cli::script_runtime::windows_child::exit_code(value)),
        child_signal: None, interruption: (interrupted||cancelled.is_none()&&INTERRUPT.load(Relaxed)).then_some(2), timed_out,
    })
}
