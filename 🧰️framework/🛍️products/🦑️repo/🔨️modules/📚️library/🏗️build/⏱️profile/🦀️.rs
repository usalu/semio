//! ⏱️ Bounded monotonic phase capture and wire rendering for owned repository actions.

use serde::Serialize;
use serde_json::Value;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("phase profile schema"));
static SESSION: OnceLock<Option<Session>> = OnceLock::new();
thread_local! { static PARENT: Cell<(u32, u32)> = const { Cell::new((0, 0)) }; }

#[derive(Clone, Copy)]
enum Mode { Table, Json }

impl Mode {
    fn read(value: &str) -> Result<Option<Self>, String> {
        match value.to_ascii_lowercase().as_str() {
            "" | "0" | "off" | "false" => Ok(None),
            "1" | "on" | "true" | "table" | "tsv" => Ok(Some(Self::Table)),
            "json" => Ok(Some(Self::Json)),
            _ => Err(format!("Expected SEMIO_REPO_PROFILE=1|json|off, got \"{value}\" / Erwartet SEMIO_REPO_PROFILE=1|json|off, erhalten \"{value}\"")),
        }
    }
}

fn bound(key: &str) -> u64 { SCHEMA["definitions"]["CapturePolicy"]["const"][key].as_u64().expect("profile capture limit") }

struct Session {
    started: Instant,
    time_origin: f64,
    mode: Mode,
    frames: Mutex<Option<Vec<Frame>>>,
}

#[derive(Clone)]
struct Frame {
    id: u32,
    parent: u32,
    depth: u32,
    phase: String,
    start: f64,
    end: Option<f64>,
    detail: Option<String>,
}

#[derive(Serialize)]
struct Row {
    seq: usize,
    id: u32,
    parent: u32,
    depth: u32,
    phase: String,
    start: f64,
    duration: f64,
    #[serde(rename = "self")]
    own: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Summary {
    pid: u32,
    time_origin: f64,
    version: u8,
    unit: &'static str,
    total: f64,
    covered: f64,
    uncovered: f64,
    rows: Vec<Row>,
}

fn finite_ms(time: Instant) -> f64 { time.elapsed().as_secs_f64()*1000. }
fn round(time: f64) -> f64 { (time*1000.).round()/1000. }

/// ⚙️ Samples the launch mode once, before routing the command.
pub fn initialize() -> Result<(), String> {
    let value = std::env::var("SEMIO_REPO_PROFILE").unwrap_or_default();
    let mode = Mode::read(&value)?;
    let _ = SESSION.set(mode.map(|mode| Session {
        started: Instant::now(),
        time_origin: SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64()*1000.,
        mode, frames: Mutex::new(Some(Vec::new())),
    }));
    Ok(())
}

fn phase_valid(name: &str) -> bool {
    name.len() <= bound("maximumPhase") as usize && name.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && name.split(['.', ':', '/', '-']).all(|part| !part.is_empty()
            && part.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit()))
}

/// 📍️ One span in the command's current execution thread.
#[must_use]
pub struct Span {
    active: Option<(&'static Session, u32, (u32, u32))>,
    thread: std::marker::PhantomData<std::rc::Rc<()>>,
}

/// ⌚ Records the owned phase, or returns an empty guard when profiling is disabled.
pub fn enter(name: &str, detail: Option<&str>) -> Span {
    let active = SESSION.get().and_then(Option::as_ref).and_then(|session| {
        if !phase_valid(name) { return None; }
        let previous = PARENT.with(Cell::get);
        let mut locked = session.frames.lock().ok()?;
        let frames = locked.as_mut()?;
        if frames.len() as u64 >= bound("maximumRows") || u64::from(previous.1)>bound("maximumDepth") { return None; }
        let id = (frames.len()+1) as u32;
        let detail = detail.map(|text| text.chars().take(bound("maximumDetail") as usize)
            .map(|ch| if ch.is_control() { ' ' } else { ch }).collect());
        frames.push(Frame { id, parent:previous.0, depth:previous.1, phase:name.into(), start:finite_ms(session.started), end:None, detail });
        PARENT.with(|parent| parent.set((id,previous.1+1)));
        Some((session,id,previous))
    });
    Span { active, thread: std::marker::PhantomData }
}

impl Drop for Span {
    fn drop(&mut self) {
        let Some((session,id,previous)) = self.active.take() else { return };
        if let Ok(mut locked) = session.frames.lock() {
            if let Some(frame) = locked.as_mut().and_then(|frames| frames.get_mut(id as usize-1)) {
                frame.end = Some(finite_ms(session.started));
            }
        }
        PARENT.with(|parent| { if parent.get().0==id { parent.set(previous); } });
    }
}

/// 🔎️ Runs a closure in its named phase and returns its unchanged result.
pub fn phase<R>(name: &str, detail: Option<&str>, body: impl FnOnce() -> R) -> R {
    let _span = enter(name,detail);
    body()
}

/// ⚡ Records an instantaneous event.
pub fn mark(name: &str, detail: Option<&str>) {
    let mut span = enter(name,detail);
    if let Some((session,id,previous)) = span.active.take() {
        if let Ok(mut lock) = session.frames.lock() {
            if let Some(frame) = lock.as_mut().and_then(|frames| frames.get_mut(id as usize-1)) {
                frame.end = Some(frame.start);
            }
        }
        PARENT.with(|parent| parent.set(previous));
    }
}

fn covered(intervals: &mut [(f64, f64)], from: f64, to: f64) -> f64 {
    intervals.sort_by(|left,right| left.0.total_cmp(&right.0));
    let mut end = from;
    let mut sum = 0.;
    for &(start, stop) in intervals.iter() {
        let stop = stop.min(to);
        sum += (stop-start.max(end)).max(0.);
        end=end.max(stop);
    }
    sum
}

fn summarize(mut frames: Vec<Frame>, total: f64, pid: u32, time_origin: f64) -> Summary {
    let mut children: BTreeMap<u32,Vec<(f64,f64)>> = BTreeMap::new();
    for frame in &frames {
        children.entry(frame.parent).or_default().push((frame.start,frame.end.unwrap_or(total)));
    }
    let coverage = covered(children.entry(0).or_default(),0.,total);
    frames.sort_by(|left,right| left.start.total_cmp(&right.start).then_with(|| left.id.cmp(&right.id)));
    let rows = frames.into_iter().enumerate().map(|(index,frame)| {
        let end=frame.end.unwrap_or(total);
        let duration=end-frame.start;
        let own=duration-covered(children.entry(frame.id).or_default(),frame.start,end);
        Row { seq:index+1,id:frame.id,parent:frame.parent,depth:frame.depth,phase:frame.phase,start:round(frame.start),
            duration:round(duration),own:round(own.max(0.)),detail:frame.detail }
    }).collect();
    Summary { pid,time_origin,version:1,unit:"ms",total:round(total),covered:round(coverage),uncovered:round((total-coverage).max(0.)),rows }
}

fn table(summary: &Summary, output: &mut impl Write) -> io::Result<()> {
    writeln!(output,"#repo-profile\tversion=1\tpid={}\tunit=ms",summary.pid)?;
    writeln!(output,"#seq\tdepth\tphase\tstart\tduration\tself\tdetail")?;
    for row in &summary.rows {
        writeln!(output,"{}\t{}\t{}\t{:.1}\t{:.1}\t{:.1}\t{}",row.seq,row.depth,row.phase,row.start,row.duration,row.own,row.detail.as_deref().unwrap_or_default())?;
    }
    writeln!(output,"#total\t{:.1}\tcovered\t{:.1}\tuncovered\t{:.1}",summary.total,summary.covered,summary.uncovered)
}

/// 🔇 Leaves profile ownership with the selected installed executable.
pub fn discard() {
    if let Some(session) = SESSION.get().and_then(Option::as_ref) {
        if let Ok(mut frames) = session.frames.lock() { frames.take(); }
    }
}

/// 📤 Emits one profile on stderr, including phases still active at process exit or exec.
pub fn flush() {
    let Some(session) = SESSION.get().and_then(Option::as_ref) else { return };
    let Some(frames) = session.frames.lock().ok().and_then(|mut lock| lock.take()) else { return };
    let summary = summarize(frames,finite_ms(session.started),std::process::id(),session.time_origin);
    let mut bytes = Vec::new();
    let result = match session.mode {
        Mode::Table => table(&summary,&mut bytes),
        Mode::Json => serde_json::to_writer(&mut bytes,&summary).map_err(io::Error::other).and_then(|()| bytes.write_all(b"\n")),
    };
    if result.is_ok() { let _ = io::stderr().lock().write_all(&bytes); }
}

#[path = "📐️timeline/🦀️.rs"]
pub mod timeline;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
