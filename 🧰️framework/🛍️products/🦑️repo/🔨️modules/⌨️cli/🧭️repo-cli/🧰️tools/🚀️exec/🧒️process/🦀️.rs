//! 🧒️ Owns child execution, cancellation, and terminal or bounded output.
use semio_framework_repo_run_record::{tee, Run};
use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::process::{Command, Stdio};
use semio_framework_process_owned_child::drive_tool as platform;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub fn run(command: Command, record: Option<Run>) -> i32 {
    run_with_stdout(command, record, io::stdout())
}

pub fn registered_tool(root: &std::path::Path, directory: &std::path::Path, args: &[String], stdout: Option<&mut (dyn Write + Send)>) -> Result<i32, semio_framework_repo_cli_command_framework::CliError> {
    let (tool, tail) = args.split_first().ok_or("Missing registered tool")?;
    let mut command = Command::new(std::env::current_exe().map_err(|error| error.to_string())?);
    command.arg("--repo").arg(root).args(["tools", "exec", "--cwd"]).arg(directory).arg(tool).arg("--").args(tail).current_dir(directory);
    Ok(match stdout { Some(sink) => run_with_stdout(command, None, sink), None => run(command, None) })
}

/// 👁️ Reads every byte an admitted tool writes to its output streams.
pub type OutputObserver = Box<dyn FnMut(&[u8]) + Send>;

static OBSERVER: Mutex<Option<OutputObserver>> = Mutex::new(None);

/// 👁️ Installs the observer the next admitted run feeds; the run takes it, so each run needs its own.
pub fn observe_output(observer: OutputObserver) { *OBSERVER.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(observer); }

/// 🎟️ Tees the outputs of an already admitted tool into its ordinary Run record and into the observer the caller installed.
pub fn run_admitted(command:Command,record:Option<Run>,execute:impl FnOnce(Command)->i32)->i32{
    let observer=OBSERVER.lock().unwrap_or_else(|poisoned|poisoned.into_inner()).take();
    if record.is_none()&&observer.is_none(){return execute(command);}
    let record=Mutex::new(record);
    let observer=Mutex::new(observer);
    let code=tee::drive(command,execute,|bytes|{
        if let Some(run)=record.lock().expect("tool output lock").as_mut(){run.copy(bytes);}
        if let Some(watch)=observer.lock().unwrap_or_else(|poisoned|poisoned.into_inner()).as_mut(){watch(bytes);}
    }).unwrap_or_else(|error|{
        eprintln!("Cannot record registered tool / Registriertes Werkzeug kann nicht protokolliert werden: {error}");
        1
    });
    if let Some(run)=record.into_inner().expect("tool output lock"){run.finish(code);}
    code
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

pub struct Captured {
    pub exit: Option<i32>,
    pub timed_out: bool,
    pub interruption: Option<i32>,
    pub child_signal: Option<i32>,
    pub stderr: Vec<u8>,
    pub stdout: Vec<u8>,
    pub overflow: bool,
}

pub fn capture(command: Command, timeout: Duration, maximum_bytes: usize, progress: impl FnMut() + Send) -> io::Result<Captured> {
    receive_pipes(command,timeout,maximum_bytes,None::<fn(&[u8])>,None,None,progress,|| Ok(io::sink()))
}

pub fn capture_output(command: Command, timeout: Duration, maximum_bytes: usize, progress: impl FnMut() + Send) -> io::Result<Captured> {
    capture_output_scoped(command,timeout,maximum_bytes,None,progress)
}

/// 🌊️ Captures both streams using the caller's existing process cancellation scope.
pub fn capture_output_scoped(command:Command,timeout:Duration,maximum_bytes:usize,
    cancelled:Option<&(dyn Fn()->bool+Sync)>,progress:impl FnMut()+Send)->io::Result<Captured>{
    capture_output_with_stderr(command,timeout,maximum_bytes,cancelled,progress,|| Ok(io::sink()))
}

/// 📣️ Relays the bounded diagnostic stream while the child runs and preserves separate terminal captures.
pub fn capture_output_with_stderr<W: Write>(
    command: Command, timeout: Duration, maximum_bytes: usize, cancelled: Option<&(dyn Fn() -> bool + Sync)>,
    progress: impl FnMut() + Send, open_stderr: impl FnOnce() -> io::Result<W> + Send,
) -> io::Result<Captured> {
    capture_output_policy(command, timeout, maximum_bytes, cancelled, None, progress, open_stderr)
}

pub fn capture_tool_receipt(
    command: Command, timeout: Duration, maximum_bytes: usize,
    cancelled: &(dyn Fn() -> bool + Sync), progress: impl FnMut() + Send,
) -> io::Result<Captured> {
    let overflow = AtomicBool::new(false);
    let stopped = || cancelled() || overflow.load(Ordering::Acquire);
    capture_output_policy(command, timeout, maximum_bytes, Some(&stopped), Some(&overflow), progress, || Ok(io::sink()))
}

fn capture_output_policy<W: Write>(
    command: Command, timeout: Duration, maximum_bytes: usize, cancelled: Option<&(dyn Fn() -> bool + Sync)>,
    stop_overflow: Option<&AtomicBool>, progress: impl FnMut() + Send, open_stderr: impl FnOnce() -> io::Result<W> + Send,
) -> io::Result<Captured> {
    if cancelled.is_some_and(|check|check()){return Err(io::ErrorKind::Interrupted.into());}
    let mut buffer=Vec::new();
    let mut overflow=false;
    let mut result=receive_pipes(command,timeout,maximum_bytes,Some(|bytes:&[u8]|{
        let count=maximum_bytes.saturating_sub(buffer.len()).min(bytes.len());
        overflow |= count != bytes.len();
        if overflow { if let Some(stop) = stop_overflow { stop.store(true, Ordering::Release); } }
        buffer.extend_from_slice(&bytes[..count]);
    }),cancelled,stop_overflow,progress,open_stderr)?;
    result.stdout=buffer;
    result.overflow |= overflow;
    Ok(result)
}

/// 🌊️ Delivers stdout chunks to a bounded decoder while the owned command and its pipes settle.
pub fn capture_streamed_stdout(command:Command,timeout:Duration,maximum_stderr:usize,consume:impl FnMut(&[u8])+Send,progress:impl FnMut()+Send) -> io::Result<Captured> {
    receive_pipes(command,timeout,maximum_stderr,Some(consume),None,None,progress,|| Ok(io::sink()))
}

fn receive_pipes<W: Write>(mut command: Command, timeout: Duration, maximum_bytes: usize, output: Option<impl FnMut(&[u8]) + Send>, cancelled:Option<&(dyn Fn()->bool+Sync)>, stop_overflow: Option<&AtomicBool>, progress: impl FnMut() + Send, open_stderr: impl FnOnce() -> io::Result<W> + Send) -> io::Result<Captured> {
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
            scope.spawn(|| {
                let mut sink = open_stderr().ok();
                tee::relay(errors, io::sink(), &exited, |bytes| {
                    let size = maximum_bytes.saturating_sub(stderr.len()).min(bytes.len());
                    overflow |= size != bytes.len();
                    if overflow { if let Some(stop) = stop_overflow { stop.store(true, Ordering::Release); } }
                    let accepted = &bytes[..size];
                    stderr.extend_from_slice(accepted);
                    if !accepted.is_empty() && sink.as_mut().is_some_and(|writer| writer.write_all(accepted).is_err()) {
                        sink = None;
                    }
                })
            });
            let status = child.wait();
            exited.store(true, Ordering::Release);
            release();
            status
        })
    })?;
    let exit = if completion.timed_out || completion.interruption.is_some() { None } else { completion.exit };
    Ok(Captured { exit, timed_out:completion.timed_out, interruption: completion.interruption, child_signal:completion.child_signal, stderr, stdout:Vec::new(), overflow })
}

pub struct CombinedCapture {
    pub exit: Option<i32>,
    pub signal: Option<i32>,
    pub timed_out: bool,
    pub output: Vec<u8>,
    pub overflow: bool,
}

/// 🧵️ Captures stdout and stderr in one pipe while the owned process tree drains.
pub fn capture_combined(
    command: Command, timeout: Duration, maximum_bytes: usize,
) -> io::Result<CombinedCapture> {
    capture_combined_with_progress(command,timeout,maximum_bytes,||{})
}

/// 📡️ Captures both streams and reports progress while the owned command is still running.
pub fn capture_combined_with_progress(
    command:Command,timeout:Duration,maximum_bytes:usize,progress:impl FnMut()+Send,
)->io::Result<CombinedCapture>{
    capture_combined_scoped(command,timeout,maximum_bytes,None,progress)
}

/// 🧷️ Shares caller cancellation without installing competing signal handlers for concurrent children.
pub fn capture_combined_scoped(
    command:Command,timeout:Duration,maximum_bytes:usize,cancelled:Option<&(dyn Fn()->bool+Sync)>,progress:impl FnMut()+Send,
)->io::Result<CombinedCapture>{
    capture_combined_observed(command, timeout, maximum_bytes, cancelled, progress, |_| {})
}

/// 🗞️ Observes accepted combined output in pipe order while retaining its normal terminal capture.
pub fn capture_combined_observed(
    command:Command,timeout:Duration,maximum_bytes:usize,cancelled:Option<&(dyn Fn()->bool+Sync)>,
    progress:impl FnMut()+Send, mut observe:impl FnMut(&[u8])+Send,
)->io::Result<CombinedCapture>{
    let mut buffer = Vec::new();
    let mut overflow = false;
    let completion = stream_combined(command, Some(Instant::now() + timeout), cancelled, progress, |bytes| {
        let length = maximum_bytes.saturating_sub(buffer.len()).min(bytes.len());
        overflow |= length != bytes.len();
        if length != 0 { observe(&bytes[..length]); }
        buffer.extend_from_slice(&bytes[..length]);
    })?;
    Ok(CombinedCapture {
        exit: completion.exit,
        signal: completion.interruption.or(completion.child_signal),
        timed_out: completion.timed_out,
        output: buffer,
        overflow,
    })
}

/// 🌊️ Relays ordered stdout and stderr chunks from the owned child tree.
pub fn stream_combined(
    mut command: Command, deadline: Option<Instant>, cancelled: Option<&(dyn Fn() -> bool + Sync)>,
    progress: impl FnMut() + Send, mut observe: impl FnMut(&[u8]) + Send,
) -> io::Result<semio_framework_process_owned_child::Completion> {
    if cancelled.is_some_and(|check|check()){return Err(io::ErrorKind::Interrupted.into());}
    let (input, output) = io::pipe()?;
    command.stdin(Stdio::null()).stdout(Stdio::from(output.try_clone()?)).stderr(Stdio::from(output));
    platform(&mut command, deadline, cancelled, progress, |mut child, release| {
        let exited = AtomicBool::new(false);
        std::thread::scope(|scope| {
            let relay = scope.spawn(|| tee::relay(input, io::sink(), &exited, |bytes| observe(bytes)));
            let status = child.wait();
            exited.store(true, Ordering::Release);
            release();
            relay.join().map_err(|_| io::Error::other("owned pipe relay failed"))??;
            status
        })
    })
}

#[cfg(test)]
#[path = "🧪️tests/diagnostic-stream.rs"]
mod diagnostic_stream_tests;
