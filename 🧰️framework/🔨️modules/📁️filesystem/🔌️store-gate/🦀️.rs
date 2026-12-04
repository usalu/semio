//! 🔌️ A bounded probe of native claim-store access before journal I/O.

use serde_json::{json, Value};
use std::fs;
use std::io;
use std::path::Path;
use std::sync::{mpsc, LazyLock};
use std::time::{Duration, Instant};

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("store gate schema"));

pub(super) fn deadline() -> Duration {
    Duration::from_millis(SCHEMA["definitions"]["Policy"]["const"]["probeDeadlineMilliseconds"].as_u64().expect("store probe deadline"))
}

fn receive<T>(reader:&mpsc::Receiver<T>,deadline:Instant,cancelled:Option<&dyn Fn()->bool>)->Result<T,mpsc::RecvTimeoutError>{
    loop {
        if cancelled.is_some_and(|stop|stop()){return Err(mpsc::RecvTimeoutError::Disconnected);}
        let remaining=deadline.saturating_duration_since(Instant::now());
        let timeout=if cancelled.is_some(){remaining.min(Duration::from_millis(25))}else{remaining};
        match reader.recv_timeout(timeout){
            Err(mpsc::RecvTimeoutError::Timeout) if timeout<remaining=>{},
            result=>return result,
        }
    }
}

fn settle(deadline: Duration, cancelled:Option<&dyn Fn()->bool>, worker: impl FnOnce(mpsc::Sender<&'static str>) + Send + 'static) -> &'static str {
    let (progress, result) = mpsc::channel();
    let finish = Instant::now() + deadline;
    if std::thread::Builder::new().name("fleet-store-probe".into()).spawn(move || worker(progress)).is_err() { return "stalled"; }
    match receive(&result,finish,cancelled) {
        Ok("statted") => match receive(&result,finish,cancelled) {
            Ok(access) => access,
            Err(mpsc::RecvTimeoutError::Timeout) => "waiting-for-consent",
            Err(mpsc::RecvTimeoutError::Disconnected) => "stalled",
        },
        Ok(access) => access,
        Err(_) => "stalled",
    }
}

pub(super) fn probe(root: &Path) -> &'static str { probe_observed(root,None) }

/// 🛑️ Polls the same store deadline while observing a caller's shutdown signal.
pub(super) fn probe_observed(root:&Path,cancelled:Option<&dyn Fn()->bool>)->&'static str{
    let root = root.to_path_buf();
    settle(deadline(), cancelled, move |progress| {
        if !fs::metadata(&root).is_ok_and(|entry| entry.is_dir()) {
            let _ = progress.send("missing");
            return;
        }
        let _ = progress.send("statted");
        let access = match fs::read_dir(root).and_then(|entries| entries.map(|entry| entry.map(drop)).collect::<io::Result<()>>()) {
            Ok(_) => "ok",
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => "denied",
            Err(_) => "missing",
        };
        let _ = progress.send(access);
    })
}

/// 📖️ Bounds an admitted read even if the store stops responding after its probe.
pub(super) fn read_bounded<T: Send + 'static>(read: impl FnOnce() -> T + Send + 'static) -> Option<T> {read_observed(None,read)}

/// 🛟️ Rejects an interrupted observation without waiting for its filesystem operation to unblock.
pub(super) fn read_observed<T:Send+'static>(cancelled:Option<&dyn Fn()->bool>,read:impl FnOnce()->T+Send+'static)->Option<T>{
    let (writer, reader) = mpsc::sync_channel(1);
    std::thread::Builder::new().name("fleet-store-read".into()).spawn(move || {
        let _ = writer.send(read());
    }).ok()?;
    receive(&reader,Instant::now()+deadline(),cancelled).ok()
}

pub(super) fn skip(access: &str) -> Value {
    let catalog = &SCHEMA["definitions"]["Texts"]["const"];
    json!({"access":access,"en":catalog["en"][access],"de":catalog["de"][access]})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancelled_observations_return_before_a_stalled_filesystem(){
        let (done,hold)=mpsc::channel::<()>();
        let start=Instant::now();
        let cancel=||start.elapsed()>Duration::from_millis(40);
        assert!(read_observed(Some(&cancel),move||hold.recv().is_ok()).is_none());
        assert!(start.elapsed()<Duration::from_secs(2));
        done.send(()).unwrap();
    }

    #[test]
    fn bounded_store_probe_distinguishes_stalled_stat_from_stalled_listing() {
        for (echo, expected) in [(false, "stalled"), (true, "waiting-for-consent")] {
            let (done, hold) = mpsc::channel();
            assert_eq!(settle(Duration::from_millis(100), None, move |progress| {
                if echo { let _ = progress.send("statted"); }
                let _ = hold.recv();
            }), expected);
            done.send(()).unwrap();
        }
    }
}
