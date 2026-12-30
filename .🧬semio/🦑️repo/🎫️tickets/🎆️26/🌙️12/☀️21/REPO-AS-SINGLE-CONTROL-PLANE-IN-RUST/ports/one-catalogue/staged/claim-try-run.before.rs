pub fn try_run(argv: &[String]) -> Option<i32> {
    let env = |name: &str| std::env::var(name).ok();
    let (command, options) = route(argv, &env)?;
    let start = version::start_directory(&env).ok()?;
    let root = version::paired_root(&start).ok()??;
    let cwd = std::env::current_dir().ok()?;
    let registry = version::registry(root).ok()?;
    let protocol = version::language_protocol(root, &registry).ok()?;
    let language = version::language(&protocol, sessions::rows(&registry["languages"]), argv, &env, version::system_languages).ok()?;
    let paths = options.args.iter().map(|input| input_path(root, &cwd, input)).collect::<Option<Vec<_>>>()?;
    let ticket = ticket(&env)?;
    let maximum = sessions::number(&claims::policy()["maximumNoteLength"]) as usize;
    let note = match options.values.get("note") { Some(note) => Some(cut_utf16(note, maximum)?), None => None };
    let interrupt = version::observe_cancellation();
    let started = std::time::Instant::now();
    let report = |done: usize, total: usize| {
        if started.elapsed() >= READ_PROGRESS_DELAY && io::stderr().is_terminal() {
            let _ = writeln!(io::stderr().lock(), "{}", message(&SCHEMA, language, "read.progress", &[("done", &done.to_string()), ("total", &total.to_string())]));
        }
    };
    let cancelled = || interrupt.as_ref().is_some_and(|check| check());
    let query = claims::Query { now: sessions::now(), cancelled: &cancelled, progress: &report };
    let (directories, events, status) = read(command, root, &env, &query, |model| {
        version::detached::once(&refresh_lock(model), || version::detached::start(&[REFRESH_ARGUMENT.as_ref(), root.as_os_str()]));
    }).ok()?;
    let agent = match options.values.get("agent") {
        Some(&agent) => agent.into(),
        None if command == "list" => String::new(),
        None => agent_name(&current_identity(&cwd, &env)?),
    };
    let mut run = (!matches!(command, "list" | "who")).then(|| Run::start(root, argv, &env)).flatten();
    let journal = claims::deferred::journal(root, &env);
    let invocation = Invocation { command, agent: &agent, paths: &paths, language, options: &options, directories: &directories, status: &status, journal: &journal, ticket: ticket.as_deref(), note: note.as_deref() };
    let code = match invocation.run(events) {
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
    confirmer::resume(&journal, sessions::now(), || detach(root));
    if let Some(run) = run { run.finish(code); }
    Some(code)
}

#[cfg(test)]
#[path = "../🧪️tests/🪞️copy/🦀️.rs"]
mod copy_tests;

#[cfg(test)]
#[path = "../🧪️tests/📮️unconfirmed/🦀️.rs"]
mod unconfirmed_tests;
