//! 🥾️ Makes the published descriptor emitter current before a component build: a fresh one is left alone, a missing, stale or unusable one is rebuilt and republished. The owner of the store implements [`EmitterPorts`]; this model owns the order of its calls, the reasons it reports and the failure text.
//! @see ../🌡️freshness/🦀️.rs

use crate::contract::{Mode, Platform};
use crate::freshness::BUILD_TARGET;
use crate::text::Text;
use semio_framework_io_ordered_json::Json;

/// 🔐️ Names the lease that lets one of several concurrent component builds republish the emitter; a `tools:` singleton, taken before any store.
pub fn resource(mode: Mode, platform: Platform) -> String { format!("tools:descriptor-emitter:{}:{}", mode.as_str(), platform.as_str()) }

/// 🌡️ What the inspection of the published emitter found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmitterState {
    Fresh,
    Missing,
    Stale { changed: usize, first: String },
    Unreadable { reason: String },
}

/// 🧾️ A failure as the owner reports it: an error with an optional cause and the children of an aggregate, or any other value rendered as text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    Error { message: String, cause: Option<Box<Failure>>, children: Vec<Failure> },
    Value(String),
}

impl Failure {
    pub fn error(message: impl Into<String>) -> Self { Failure::Error { message: message.into(), cause: None, children: Vec::new() } }
    fn text(&self) -> &str { match self { Failure::Error { message, .. } => message, Failure::Value(text) => text } }
}

/// 🗣️ Names why the emitter is rebuilt, in English and German.
pub fn rebuild_reason(state: &EmitterState) -> Option<Text> {
    match state {
        EmitterState::Fresh => None,
        EmitterState::Missing => Some(Text::new("Descriptor emitter is not published; building it first.", "Der Deskriptor-Emitter ist nicht veröffentlicht; er wird zuerst gebaut.")),
        EmitterState::Stale { changed, first } => Some(Text::new(format!("Descriptor emitter is stale ({changed} changed source file(s), first: {first}); rebuilding it first."), format!("Der Deskriptor-Emitter ist veraltet ({changed} geänderte Quelldatei(en), erste: {first}); er wird zuerst neu gebaut."))),
        EmitterState::Unreadable { reason } => Some(Text::new(format!("Descriptor emitter publication is unusable ({reason}); rebuilding it first."), format!("Die Veröffentlichung des Deskriptor-Emitters ist unbrauchbar ({reason}); er wird zuerst neu gebaut."))),
    }
}

/// 🧾️ The failure text with every child of an aggregate failure and the cause chain named, so the generic headline never hides the root cause.
pub fn failure_detail(cause: &Failure, depth: usize) -> String {
    let text = cause.text();
    let children = match cause {
        Failure::Error { children, .. } if !children.is_empty() => children.iter().enumerate().map(|(index, child)| format!("[{}] {}", index + 1, failure_detail(child, depth + 1))).filter(|line| !text.contains(line.as_str())).collect::<Vec<_>>().join("; "),
        _ => String::new(),
    };
    let root = match cause {
        Failure::Error { cause: Some(inner), .. } if depth < 4 && !text.contains(inner.text()) => format!(" <- {}", failure_detail(inner, depth + 1)),
        _ => String::new(),
    };
    format!("{text}{}{root}", if children.is_empty() { String::new() } else { format!(" ({children})") })
}

/// 🚧️ Wraps a failed prerequisite build so the dev learns the exact target to run for the full output, in English and German.
pub fn build_failure(cause: Failure) -> Failure {
    let detail = failure_detail(&cause, 0);
    Failure::Error { message: format!("Descriptor emitter prerequisite build failed: {detail}. Run \"repo run {BUILD_TARGET}\" for the full output. / Der Voraussetzungs-Build des Deskriptor-Emitters ist fehlgeschlagen: {detail}. \"repo run {BUILD_TARGET}\" zeigt die vollständige Ausgabe."), cause: Some(Box::new(cause)), children: Vec::new() }
}

/// 🔌️ The owner of the emitter store: inspection, the build and its serialized publication, reporting and cancellation. `publish` runs the build and then offers its final publication to `publishing`, which serializes it.
pub trait EmitterPorts {
    fn inspect(&self) -> Result<EmitterState, Failure>;
    fn publish(&self, publishing: &mut dyn FnMut(&mut dyn FnMut() -> Result<(), Failure>) -> Result<(), Failure>) -> Result<(), Failure>;
    fn serialize(&self, body: &mut dyn FnMut() -> Result<(), Failure>) -> Result<(), Failure>;
    fn report(&self, line: &str);
    fn cancelled(&self) -> bool;
}

/// 🥾️ Whether the emitter was left alone or rebuilt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ensured { Fresh, Built }

impl Ensured {
    pub fn as_str(self) -> &'static str { match self { Ensured::Fresh => "fresh", Ensured::Built => "built" } }
}

/// 🛑️ Why an ensure ended without an emitter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ended { Cancelled, Failed(Failure) }

/// 🥾️ Makes the published emitter current. The inspection holds no custody when it returns, so the publisher never waits on its own reader; the build, with its registry fetch, runs outside `serialize`, and only the final publication is serialized, where one of several concurrent callers publishes while the rest re-inspect and find it fresh.
pub fn ensure_fresh(ports: &dyn EmitterPorts) -> Result<Ensured, Ended> {
    let first = ports.inspect().map_err(Ended::Failed)?;
    let Some(reason) = rebuild_reason(&first) else { return Ok(Ensured::Fresh) };
    ports.report(&reason.render(None));
    let mut published = false;
    let outcome = ports.publish(&mut |body| ports.serialize(&mut || {
        if ports.inspect()? == EmitterState::Fresh { return Ok(()); }
        body()?;
        published = true;
        Ok(())
    }));
    match outcome {
        Err(_) if ports.cancelled() => Err(Ended::Cancelled),
        Err(failure) => Err(Ended::Failed(build_failure(failure))),
        Ok(()) => Ok(if published { Ensured::Built } else { Ensured::Fresh }),
    }
}

/// 📌️ Captures a validated selection before retaining only that exact publication, without holding the reader across retention.
pub fn retain_fresh<T, E>(ensure: impl FnOnce() -> Result<(), E>, select: impl FnOnce() -> Result<T, E>, retain: impl FnOnce(&T) -> Result<(), E>) -> Result<T, E> {
    ensure()?;
    let selected = select()?;
    retain(&selected)?;
    Ok(selected)
}

/// 🧾️ The one line that reports the start or the successful settlement of one managed prerequisite attempt, as compact JSON.
pub fn attempt_line(attempt: &str, mode: Mode, platform: Platform, result: Option<Ensured>) -> String {
    let record = Json::obj().with("version", Json::Int(1)).with("kind", Json::str("descriptor-emitter-prerequisite")).with("attempt", Json::str(attempt)).with("mode", Json::str(mode.as_str())).with("platform", Json::str(platform.as_str()));
    match result { None => record.with("stage", Json::str("started")), Some(done) => record.with("stage", Json::str("complete")).with("result", Json::str(done.as_str())) }.compact()
}

/// 🧾️ Reports the start and the successful settlement of one attempt around `body`; a failing body reports the start only.
pub fn report_attempt<E>(attempt: &str, mode: Mode, platform: Platform, report: &mut dyn FnMut(&str), body: impl FnOnce() -> Result<Ensured, E>) -> Result<Ensured, E> {
    report(&attempt_line(attempt, mode, platform, None));
    let result = body()?;
    report(&attempt_line(attempt, mode, platform, Some(result)));
    Ok(result)
}
