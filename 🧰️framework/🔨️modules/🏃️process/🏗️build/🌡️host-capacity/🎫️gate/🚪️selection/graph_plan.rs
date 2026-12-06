//! 🏡 Holds a paid resident graph booking from the startup handshake through the owned child exit.
use super::{io, CommandScope, Prepared, Session, Value};
use semio_framework_capacity_ledger::ScopeError;
use semio_framework_capacity_run_request::{GraphPlanSizing, Request};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::json;
use std::{
    io::{BufRead, BufReader, Read, Write},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering}, mpsc::{self, RecvTimeoutError}, Arc, LazyLock,
    },
    time::{Duration, Instant},
};

static CONTRACT: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/graph-plan.json")).expect("graph plan owner contract"));
static VALIDATORS: LazyLock<[OwnedJsonSchemaValidator; 5]> = LazyLock::new(|| {
    ["Ask", "Ready", "Start", "Control", "Started"].map(|name| {
        let schema = json!({"$ref":format!("#/definitions/{name}"),"definitions":CONTRACT["definitions"]});
        OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("graph plan owner schema")
    })
});

fn number(key: &str) -> usize {
    CONTRACT["definitions"]["Protocol"]["const"][key].as_u64().expect("graph plan owner bound") as usize
}

/// 🏡 Names the registered worker that serves the resident graph reservation protocol.
pub fn worker() -> &'static str {
    CONTRACT["definitions"]["Protocol"]["const"]["worker"].as_str().expect("graph plan owner worker")
}

/// 🧭 Names the registered worker module in the exact resident implementation checkout.
pub fn worker_module() -> &'static str {
    CONTRACT["definitions"]["Protocol"]["const"]["workerModule"].as_str().expect("graph plan worker module")
}

#[derive(Clone, Copy)]
enum Frame { Ask, Ready, Start, Control, #[cfg(test)] Started }

fn validate(frame: Frame, bytes: &[u8]) -> io::Result<Value> {
    let source = std::str::from_utf8(bytes).map_err(io::Error::other)?;
    VALIDATORS[frame as usize].validate_json(source).map_err(io::Error::other)?;
    serde_json::from_str(source).map_err(io::Error::other)
}

fn read(input: &mut impl BufRead, maximum: usize) -> io::Result<Option<Vec<u8>>> {
    let mut line = Vec::new();
    if input.take((maximum + 1) as u64).read_until(b'\n', &mut line)? == 0 { return Ok(None); }
    if line.len() > maximum || line.last() != Some(&b'\n') { return Err(io::ErrorKind::InvalidData.into()); }
    Ok(Some(line))
}

/// 📨 Carries an acknowledged resident slice launch request after its actual booking has been returned.
pub struct Start {
    pub dispatch: String,
    pub spool: String,
    pub environment: Vec<(String, String)>,
}

struct Inbound {
    ask: mpsc::Receiver<io::Result<Value>>,
    start: mpsc::Receiver<Value>,
    controls: mpsc::Receiver<Vec<u8>>,
    ready: Arc<AtomicBool>,
    closed: Arc<AtomicBool>,
}

fn receive() -> io::Result<Inbound> {
    let (ask_out, ask) = mpsc::sync_channel(1);
    let (start_out, start) = mpsc::sync_channel(1);
    let (control_out, controls) = mpsc::sync_channel(number("controlQueueFrames"));
    let ready = Arc::new(AtomicBool::new(false));
    let closed = Arc::new(AtomicBool::new(false));
    let (awaited, ended) = (Arc::clone(&ready), Arc::clone(&closed));
    std::thread::Builder::new().name("graph-owner-input".into()).spawn(move || {
        let receive_owned = || -> io::Result<()> {
            let mut input = BufReader::new(io::stdin().lock());
            let first = read(&mut input, number("requestMaximumBytes")).and_then(|line|
                line.ok_or_else(|| io::ErrorKind::UnexpectedEof.into()).and_then(|line| validate(Frame::Ask,&line)));
            let valid = first.is_ok();
            if ask_out.send(first).is_err() || !valid { return Ok(()); }
            let Some(frame) = read(&mut input, number("startMaximumBytes"))? else { return Ok(()); };
            if !awaited.load(Ordering::Acquire) { return Err(io::ErrorKind::InvalidData.into()); }
            start_out.try_send(validate(Frame::Start,&frame)?).map_err(io::Error::other)?;
            while let Some(frame) = read(&mut input, number("controlMaximumFrameBytes"))? {
                validate(Frame::Control,&frame)?;
                control_out.try_send(frame).map_err(io::Error::other)?;
            }
            Ok(())
        };
        let _ = receive_owned();
        ended.store(true,Ordering::Release);
    })?;
    Ok(Inbound {ask,start,controls,ready,closed})
}

fn acknowledge(id: &str, megabytes: u64) -> io::Result<()> {
    let mut line = serde_json::to_vec(&json!({"type":"booked","id":id,"megabytes":megabytes})).map_err(io::Error::other)?;
    validate(Frame::Ready, &line)?;
    line.push(b'\n');
    let mut stdout = io::stdout().lock();
    stdout.write_all(&line)?;
    stdout.flush()
}

fn run_slice(
    scope: &CommandScope<'_>, id: &str, mut command: Command, incoming: Inbound,
    configure: impl FnOnce(&mut Command, Start) -> Result<(), String>,
) -> Result<i32, String> {
    let paid = scope.reserved_megabytes().map_err(|error|format!("{error:?}"))?;
    incoming.ready.store(true, Ordering::Release);
    acknowledge(id, paid).map_err(|error|error.to_string())?;
    let limit = Instant::now()+Duration::from_millis(number("startMilliseconds") as u64);
    let frame = loop {
        if let Some(stop) = scope.stop() { return Ok(ScopeError::Stopped(stop).stopped_status().expect("graph owner stop")); }
        let remaining = limit.saturating_duration_since(Instant::now());
        if remaining.is_zero() { return Err("graph worker start timed out".into()); }
        match incoming.start.recv_timeout(remaining.min(Duration::from_millis(25))) {
            Ok(frame)=>break frame,
            Err(RecvTimeoutError::Timeout)=>continue,
            Err(RecvTimeoutError::Disconnected)=>return Ok(130),
        }
    };
    let string = |name| frame[name].as_str().expect("validated graph worker start").to_owned();
    let mut environment=Vec::new();
    for (name,value) in frame["environment"].as_object().expect("validated graph worker environment") {
        let value=value.as_str().expect("validated environment value");
        if name.is_empty() || name.contains(['=','\0']) || value.contains('\0') {
            return Err("invalid graph worker environment".into());
        }
        environment.push((name.clone(),value.to_owned()));
    }
    configure(&mut command, Start{dispatch:string("dispatch"),spool:string("spool"),environment})?;
    let (reader, mut writer) = io::pipe().map_err(|error|error.to_string())?;
    command.stdin(Stdio::from(reader));
    std::thread::Builder::new().name("graph-owner-control".into()).spawn(move || {
        for frame in incoming.controls {
            if writer.write_all(&frame).is_err() { break; }
        }
    }).map_err(|error|error.to_string())?;
    match scope.run_configured(command,|_,_|Ok(())) {
        Ok(code)=>Ok(code),
        Err(error)=>error.stopped_status().ok_or_else(||format!("{error:?}")),
    }
}

/// 🚪 Runs the fixed worker command only after the parentless graph booking and the caller's start acknowledgement.
pub fn serve(
    command: Command, interrupted: &(dyn Fn() -> bool + Sync),
    acquire: impl FnOnce(&Prepared, Option<&Session>, &(dyn Fn() -> bool + Sync), Box<dyn FnOnce(&CommandScope<'_>) -> i32 + '_>) -> Result<i32,String>,
    configure: impl FnOnce(&mut Command, Start) -> Result<(), String>,
) -> Result<i32, String> {
    let incoming = receive().map_err(|error|error.to_string())?;
    let limit = Instant::now()+Duration::from_millis(number("startMilliseconds") as u64);
    let ask = loop {
        if interrupted() { return Ok(130); }
        if Instant::now() >= limit { return Err("graph reservation request timed out".into()); }
        match incoming.ask.recv_timeout(Duration::from_millis(25)) {
            Ok(ask)=>break ask.map_err(|error|error.to_string())?,
            Err(RecvTimeoutError::Timeout)=>continue,
            Err(RecvTimeoutError::Disconnected)=>return Ok(130),
        }
    };
    let id = ask["id"].as_str().expect("validated graph plan ID");
    let amount = |name| ask[name].as_u64();
    let request = Request::graph_plan(id,GraphPlanSizing{
        wanted_megabytes:amount("megabytes").expect("validated graph memory"),
        minimum_megabytes:amount("minimumMegabytes"),floor_megabytes:amount("floorMegabytes"),
        queued_since_ms:amount("queuedSinceMs"),expected_milliseconds:amount("expectedMilliseconds"),
    }).map_err(|error|error.to_string())?;
    let prepared = Prepared::for_tool(request,&command).map_err(|error|error.to_string())?;
    let session = ask.get("session").map(|row|
        Session::new(row["address"].as_str().expect("validated graph session"),row["weight"].as_u64().expect("validated graph weight")))
        .transpose().map_err(|error|format!("{error:?}"))?;
    let closed = Arc::clone(&incoming.closed);
    let stopped = || interrupted() || closed.load(Ordering::Acquire);
    let scope = |scope: &CommandScope<'_>| run_slice(scope,id,command,incoming,configure).unwrap_or_else(|error|{
        eprintln!("Graph worker / Graph-Worker: {error}");
        2
    });
    acquire(&prepared, session.as_ref(), &stopped, Box::new(scope))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn graph_owner_frames_follow_the_language_neutral_schema() {
        let cases:Value=serde_json::from_str(include_str!("🧪️tests/graph-plan-wire.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let frame=match row["definition"].as_str().unwrap() {
                "Ask"=>Frame::Ask,"Ready"=>Frame::Ready,"Start"=>Frame::Start,"Control"=>Frame::Control,"Started"=>Frame::Started,
                _=>unreachable!(),
            };
            assert_eq!(validate(frame,row["value"].to_string().as_bytes()).is_ok(),row["valid"]==true);
        }
        let mut comments = io::Cursor::new(b"123\n456\n");
        assert_eq!(read(&mut comments,4).unwrap().unwrap(),b"123\n");
        assert!(read(&mut comments,3).is_err());
    }
}
