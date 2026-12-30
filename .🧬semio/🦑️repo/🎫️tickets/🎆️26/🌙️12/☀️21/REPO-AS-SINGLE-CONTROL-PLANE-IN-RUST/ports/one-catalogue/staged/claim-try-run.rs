/// 🚦️ Dispatches a supported claim without starting a build runtime.
/// An add verdict reflects the journals visible at its check. Concurrent events settle when
/// the journals are folded together. The journal serves as an advisory collaboration signal.
pub fn try_run(argv: &[String]) -> Option<i32> {
    let env = |name: &str| std::env::var(name).ok();
    let cwd = std::env::current_dir().ok()?;
    let interrupt = version::observe_cancellation();
    let (result, run) = respond(argv, &cwd, &env, &|| interrupt.as_ref().is_some_and(|check| check()))?;
    let mut run = run;
    let code = match result {
        Ok((code, output)) => {
            if let Some(run) = &mut run { run.copy(output.as_bytes()); }
            match io::stdout().lock().write_all(output.as_bytes()) {
                Ok(()) => code,
                Err(error) if error.kind() == io::ErrorKind::BrokenPipe => code,
                Err(error) => { eprintln!("{error}"); 1 }
            }
        }
        Err(error) => {
            if let Some(run) = &mut run { run.copy(format!("{error}\n").as_bytes()); }
            eprintln!("{error}");
            1
        }
    };
    if let Some(run) = run { run.finish(code); }
    Some(code)
}

/// 🪟️ The answer of a reading claim command without a process: exit code and output, none for every other command line.
pub fn answer(argv: &[String], cwd: &Path, env: sessions::Environment<'_>, cancelled: &dyn Fn() -> bool) -> Option<(i32, String)> {
    if !matches!(route(argv, env)?.0, "list" | "who") { return None; }
    respond(argv, cwd, env, cancelled)?.0.ok()
}

fn respond(argv: &[String], cwd: &Path, env: sessions::Environment<'_>, cancelled: &dyn Fn() -> bool) -> Option<(Result<(i32, String), String>, Option<Run>)> {
    let (command, options) = route(argv, env)?;
    let start = version::start_directory(env).ok()?;
    let root = version::paired_root(&start).ok()??;
    let registry = version::registry(root).ok()?;
    let protocol = version::language_protocol(root, &registry).ok()?;
    let language = version::language(&protocol, sessions::rows(&registry["languages"]), argv, env, version::system_languages).ok()?;
    let paths = options.args.iter().map(|input| input_path(root, cwd, input)).collect::<Option<Vec<_>>>()?;
    let ticket = ticket(env)?;
    let maximum = sessions::number(&claims::policy()["maximumNoteLength"]) as usize;
    let note = match options.values.get("note") { Some(note) => Some(cut_utf16(note, maximum)?), None => None };
    let started = std::time::Instant::now();
    let report = |done: usize, total: usize| {
        if started.elapsed() >= READ_PROGRESS_DELAY && io::stderr().is_terminal() {
            let _ = writeln!(io::stderr().lock(), "{}", message(&SCHEMA, language, "read.progress", &[("done", &done.to_string()), ("total", &total.to_string())]));
        }
    };
    let query = claims::Query { now: sessions::now(), cancelled, progress: &report };
    let (directories, events, status) = read(command, root, env, &query, |model| {
        version::detached::once(&refresh_lock(model), || version::detached::start(&[REFRESH_ARGUMENT.as_ref(), root.as_os_str()]));
    }).ok()?;
    let agent = match options.values.get("agent") {
        Some(&agent) => agent.into(),
        None if command == "list" => String::new(),
        None => agent_name(&current_identity(cwd, env)?),
    };
    let run = (!matches!(command, "list" | "who")).then(|| Run::start(root, argv, env)).flatten();
    let journal = claims::deferred::journal(root, env);
    let invocation = Invocation { command, agent: &agent, paths: &paths, language, options: &options, directories: &directories, status: &status, journal: &journal, ticket: ticket.as_deref(), note: note.as_deref() };
    let result = invocation.run(events);
    confirmer::resume(&journal, sessions::now(), || detach(root));
    Some((result, run))
}

#[cfg(test)]
#[test]
fn only_reading_claims_are_answered_without_a_process() {
    let env = |_: &str| None;
    for words in [["claim", "add", "a.md"], ["claim", "release", "a.md"]] {
        let argv: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
        assert!(answer(&argv, Path::new("."), &env, &|| false).is_none(), "{words:?}");
    }
}

#[cfg(test)]
#[path = "../🧪️tests/🪞️copy/🦀️.rs"]
mod copy_tests;

#[cfg(test)]
#[path = "../🧪️tests/📮️unconfirmed/🦀️.rs"]
mod unconfirmed_tests;
