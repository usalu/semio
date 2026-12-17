//! 🚀️ Entrypoint: the stdio transport loop and the public run entry points.
//!
//! Holds the `🦀️Entrypoint` region of the crate root; the root re-exports its items.

use super::*;
use super::client_roots::{ClientRoots, WorkspaceRepository};
use std::path::{Path, PathBuf};

//#region 🦀️Entrypoint

#[path = "🪪️profile/🦀️.rs"]
mod profile;
pub use profile::PROFILE_ENVIRONMENT;

/// 🧺️ The queue every handler thread of one served peer pulls its next payload from: the pending
/// payloads, the condition the readers wait on, and the flag that closes the queue.
type Frame = (Vec<u8>, Result<Request, (String, RpcError)>, Option<Context>);
type JobQueue = (Mutex<std::collections::VecDeque<Frame>>, Condvar, AtomicBool);

/// 📏 Reads one LF or CRLF frame with room for at most its two delimiter bytes.
pub(super) fn read_frame(reader: &mut impl BufRead, limit: usize, payload: &mut Vec<u8>) -> Result<bool, Error> {
    payload.clear();
    let mut bounded = reader.take((limit as u64).saturating_add(2));
    let bytes = bounded.read_until(b'\n', payload).map_err(|_| Error::PeerDropped)?;
    if payload.last() == Some(&b'\n') { payload.pop(); }
    if payload.last() == Some(&b'\r') { payload.pop(); }
    if payload.len() > limit { return Err(Error::PayloadTooLarge); }
    Ok(bytes != 0)
}

/// 🚚️ Serves one peer over a line-delimited byte stream until the peer drops.
pub fn serve(server: &Arc<Server>, peer: &str, reader: impl Read + Send, writer: impl Write + Send + 'static) -> Result<(), Error> {
    serve_with_roots(server, peer, reader, writer, None)
}

fn serve_with_roots(server: &Arc<Server>, peer: &str, reader: impl Read + Send, writer: impl Write + Send + 'static, roots: Option<Arc<ClientRoots>>) -> Result<(), Error> {
    let output = Arc::new(Mutex::new(writer));
    let sink_output = Arc::clone(&output);
    let output_sink: Sink = Arc::new(move |payload: &[u8]| {
        let mut guard = sink_output.lock().unwrap_or_else(|poison| poison.into_inner());
        guard.write_all(payload).and_then(|()| guard.write_all(b"\n")).and_then(|()| guard.flush()).map_err(|_| Error::PeerDropped)
    });
    let session = server.connect(peer, Some(output_sink))?;
    let sink: Sink = {
        let session = Arc::clone(&session);
        Arc::new(move |payload| session.emit(payload))
    };
    let limits = server.config.limits;
    let jobs: Arc<JobQueue> = Arc::new((Mutex::new(std::collections::VecDeque::new()), Condvar::new(), AtomicBool::new(false)));
    let mut workers = Vec::new();
    for _ in 0..limits.max_handlers {
        let jobs = Arc::clone(&jobs);
        let session = Arc::clone(&session);
        let server = Arc::clone(server);
        let sink = Arc::clone(&sink);
        let roots = roots.clone();
        workers.push(std::thread::spawn(move || loop {
            let (payload, decoded, registered) = {
                let (queue, ready, closed) = &*jobs;
                let mut guard = queue.lock().unwrap_or_else(|poison| poison.into_inner());
                while guard.is_empty() {
                    if closed.load(Ordering::SeqCst) {
                        return;
                    }
                    guard = ready.wait(guard).unwrap_or_else(|poison| poison.into_inner());
                }
                guard.pop_front().expect("non-empty handler queue")
            };
            server.handler_queued.fetch_sub(1, Ordering::SeqCst);
            server.handler_active.fetch_add(1, Ordering::SeqCst);
            let roots_capability = roots.as_ref().and_then(|_| decoded.as_ref().ok())
                .filter(|request| request.method == "initialize")
                .map(|request| request.params["capabilities"]["roots"].is_object());
            if let Ok(Some(response)) = session.dispatch_wire(&payload, decoded, registered) {
                if sink(response.as_bytes()).is_ok() {
                    if let Some((roots, supports_roots)) = roots.as_ref().zip(roots_capability) {
                        if serde_json::from_str::<serde_json::Value>(&response).is_ok_and(|reply| reply["result"].is_object()) {
                            roots.initialized(supports_roots);
                            if session.lock().phase == Phase::Ready { let _ = roots.request(&sink, false, || {}); }
                        }
                    }
                }
            }
            server.handler_active.fetch_sub(1, Ordering::SeqCst);
        }));
    }
    let mut reader = BufReader::new(reader);
    let mut payload = Vec::new();
    let mut outcome = Ok(());
    loop {
        match read_frame(&mut reader, limits.max_payload_bytes, &mut payload) {
            Ok(false) => break,
            Ok(true) if payload.is_empty() => continue,
            Ok(true) => {}
            Err(error) => { outcome = Err(error); break; }
        }
        let decoded = session.decode_request(&payload);
        if decoded.is_err() && roots.as_ref().is_some_and(|roots| roots.receive(&payload, limits.max_nesting)) { continue; }
        if matches!(&decoded, Ok(request) if request.id.is_none()) {
            let changed = matches!(&decoded, Ok(request) if request.method == "notifications/roots/list_changed");
            let _ = session.dispatch_decoded(&payload, decoded);
            if let Some(roots) = roots.as_ref().filter(|_| session.lock().phase == Phase::Ready) {
                if let Err(error) = roots.request(&sink, changed, || session.cancel_root_work()) { outcome = Err(error); break; }
            }
            continue;
        }
        if matches!(&decoded, Ok(request) if matches!(request.method.as_str(), "tasks/get" | "tasks/list" | "tasks/cancel")) {
            let result = session.dispatch_wire(&payload, decoded, None).and_then(|response| match response {
                Some(response) => sink(response.as_bytes()),
                None => Ok(()),
            });
            if let Err(error) = result { outcome = Err(error); break; }
            continue;
        }
        if !server.reserve_handler_queue_slot() {
            let result = session.reject(&payload, decoded, RpcError::new(CODE_SERVER_BUSY, "handler queue full"))
                .and_then(|response| sink(response.as_bytes()));
            if let Err(error) = result { outcome = Err(error); break; }
            continue;
        }
        let registered = match decoded.as_ref().ok().and_then(|request| request.id.as_ref()) {
            Some(id) => match session.begin(&id.key()) {
                Ok(context) => Some(context),
                Err(error) => {
                    server.handler_queued.fetch_sub(1, Ordering::SeqCst);
                    let result = session.reject(&payload, decoded, error).and_then(|response| sink(response.as_bytes()));
                    if let Err(error) = result { outcome = Err(error); break; }
                    continue;
                }
            },
            None => None,
        };
        if matches!(&decoded, Ok(request) if request.method == "initialize") {
            session.expect_handshake();
        }
        let (queue, ready, _) = &*jobs;
        queue.lock().unwrap_or_else(|poison| poison.into_inner()).push_back((std::mem::take(&mut payload), decoded, registered));
        ready.notify_one();
    }
    if let Some(roots) = &roots { roots.close(); }
    session.stop_task_work();
    let (queue, ready, closed) = &*jobs;
    {
        let _guard = queue.lock().unwrap_or_else(|poison| poison.into_inner());
        closed.store(true, Ordering::SeqCst);
    }
    if outcome.is_err() { session.drop_session(); }
    ready.notify_all();
    for worker in workers {
        let _ = worker.join();
    }
    session.close()?;
    outcome
}

/// ▶️ Serves the repository over stdio until stdin closes.
pub fn serve_stdio(repository: impl Repository + 'static, profile: Profile) -> Result<(), Error> {
    let server = Arc::new(repository_server(repository, profile, Limits::default())?);
    match serve(&server, "stdio", std::io::stdin(), std::io::stdout()) {
        Err(Error::PeerDropped) => Ok(()),
        other => other,
    }
}

/// 🚀️ Chooses the installed launcher (`~/.local/bin/repo`, `repo.exe` on Windows) when it exists, since a generation's own executable disappears when a newer generation replaces it; otherwise the running executable.
pub(crate) fn launcher_binary(home: Option<&Path>, own: &Path) -> PathBuf {
    let name = if cfg!(windows) { "repo.exe" } else { "repo" };
    home.map(|home| home.join(".local").join("bin").join(name)).filter(|launcher| launcher.is_file()).unwrap_or_else(|| own.to_path_buf())
}

fn build_binary() -> Result<PathBuf, Error> {
    let own = std::env::current_exe().map_err(|error| Error::Invalid(error.to_string()))?;
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
    Ok(launcher_binary(home.as_deref(), &own))
}

/// 🧰 Initializes the repository and build tools for a validated workspace, without opening stdio.
pub fn workspace_server(repository: impl Repository + 'static, profile: Profile, root: PathBuf, native: Option<PathBuf>, observer: Option<BuildObserver>) -> Result<Server, Error> {
    let binary = build_binary()?;
    let mut server = repository_server(repository, profile, Limits::default())?;
    build_runner::register_build_tools_root(&mut server, binary, native, move |_| Ok(root.clone()), observer)?;
    Ok(server)
}

/// 🏗️ Serves repository queries and build operations for the validated workspace.
pub fn serve_workspace(repository: impl Repository + 'static, profile: Profile, root: PathBuf, native: Option<PathBuf>, observer: Option<BuildObserver>) -> Result<(), Error> {
    let server = workspace_server(repository, profile, root, native, observer)?;
    match serve(&Arc::new(server), "stdio", std::io::stdin(), std::io::stdout()) {
        Err(Error::PeerDropped) => Ok(()),
        result => result,
    }
}

/// 📍️ Serves stdio using a local workspace selected from the client's confirmed roots.
pub fn serve_client_workspace<R>(
    profile: Profile,
    open: impl Fn(&Path) -> R + Send + Sync + 'static,
    resolve: impl Fn(Vec<String>) -> Result<PathBuf, String> + Send + Sync + 'static,
    native: Option<PathBuf>,
    observer: Option<BuildObserver>,
) -> Result<(), Error>
where R: Repository + 'static {
    let roots = Arc::new(ClientRoots::new(resolve));
    let binary = build_binary()?;
    let mut server = repository_server(WorkspaceRepository { roots: Arc::clone(&roots), open }, profile, Limits::default())?;
    let build_roots = Arc::clone(&roots);
    build_runner::register_build_tools_root(&mut server, binary, native, move |context| build_roots.root(context), observer)?;
    match serve_with_roots(&Arc::new(server), "stdio", std::io::stdin(), std::io::stdout(), Some(roots)) {
        Err(Error::PeerDropped) => Ok(()),
        result => result,
    }
}

/// ⚙️ The process entry point: no arguments are accepted, the profile comes from the environment.
pub fn run_with(argv: &[String], repository: impl Repository + 'static) -> i32 {
    if !argv.is_empty() {
        eprintln!("repo MCP accepts no command arguments");
        return 1;
    }
    let profile = match Profile::parse(&std::env::var(PROFILE_ENVIRONMENT).unwrap_or_default()) {
        Ok(profile) => profile,
        Err(error) => {
            eprintln!("{error}");
            return 1;
        }
    };
    match serve_stdio(repository, profile) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("{error}");
            1
        }
    }
}

//#endregion 🦀️Entrypoint
