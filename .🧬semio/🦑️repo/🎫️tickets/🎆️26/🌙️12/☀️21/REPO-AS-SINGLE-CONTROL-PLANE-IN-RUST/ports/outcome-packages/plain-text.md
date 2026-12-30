# One language, handed on as plain text

142 places on 2026-12-23, found by `python3 -I <outcome crate>/🧪️tests/🐍️.py --plain` in my copy (turns 8–20 and P9–P15 merged). A count, no law finding yet.

Counted: a sentence of at least three plain words in an `Err(…)`, `ok_or`, `ok_or_else`, `map_err`, `io::Error::new/other`, `problems.push(…)` or a `reason:` on the same line, in Rust sources outside the test folders, where the line holds no German text.
Not seen: a sentence that starts on a later line, one built from parts, shorter texts, a `const` handed on by name, TypeScript, and tests that sit inside a source file are counted although nobody reads them.
Whether a place reaches a person is not checked place by place: many are invariants of internal files (`scheduler queue position`), for which `Fault::internal` is the form; the sentences a person can meet need a row in both languages.

- P9–P15: 95
- sync-ready (`🤝️shared-worktree`): 45
- storage doctor, not compiled: 2

## P9–P15

- `⌨️cli/🧭️repo-cli/🎮️command-framework/🦀️.rs:90` — `_ => Err(format!("invalid boolean for --{}: {raw}", self.name)),`
- `⌨️cli/🧭️repo-cli/🎮️command-framework/🦀️.rs:92` — `FlagValue::Int(_) => go_atoi(raw).map(FlagValue::Int).ok_or_else(|| format!("invalid integer for --{}: {raw}", self.name)),`
- `⌨️cli/🧭️repo-cli/🎮️command-framework/🦀️.rs:98` — `raw.split(',').map(go_atoi).collect::<Option<Vec<i64>>>().map(FlagValue::Ints).ok_or_else(|| format!("invalid integer list for --{}: {raw}", self.name`
- `⌨️cli/🧭️repo-cli/🎮️command-framework/🦀️.rs:100` — `FlagValue::Duration(_) => parse_duration(raw).map(FlagValue::Duration).ok_or_else(|| format!("invalid duration for --{}: {raw}", self.name)),`
- `⌨️cli/🧭️repo-cli/🎮️command-framework/🦀️.rs:169` — `Arity::AtMost(maximum) if count > maximum => Err(format!("accepts at most {maximum} arg(s), received {count}")),`
- `⌨️cli/🧭️repo-cli/🎮️command-framework/🦀️.rs:170` — `Arity::Between(minimum, maximum) if count < minimum || count > maximum => Err(format!("accepts between {minimum} and {maximum} arg(s), received {count`
- `⌨️cli/🧭️repo-cli/🎮️command-framework/🦀️.rs:326` — `let raw = match word.strip_prefix("--language=") { Some(value) => value.to_owned(), None => tail.next().cloned().ok_or_else(|| format!("flag needs an `
- `⌨️cli/🧭️repo-cli/🔖️version/🦀️.rs:313` — `path("LOCALAPPDATA").ok_or(StoreError::Cache("%LocalAppData% is not defined"))`
- `⌨️cli/🧭️repo-cli/🔖️version/🦀️.rs:315` — `Ok(path("HOME").ok_or(StoreError::Cache("$HOME is not defined"))?.join("Library/Caches"))`
- `⌨️cli/🧭️repo-cli/🔖️version/🦀️.rs:319` — `Ok(path("HOME").ok_or(StoreError::Cache("neither $XDG_CACHE_HOME nor $HOME are defined"))?.join(".cache"))`
- `⌨️cli/🧭️repo-cli/🔖️version/🦀️.rs:362` — `std::path::absolute(user).map_err(|_| StoreError::Cache("the current directory is unavailable"))?`
- `⌨️cli/🧭️repo-cli/🚦️verbs/📣️replica-conflict-verbs/📍️relocate/🦀️.rs:64` — `let wait: u64 = parsed.values.get("--wait").map_or(Ok(0), |text| text.parse::<u64>().ok().filter(|seconds| *seconds <= 86_400).ok_or_else(|| format!("`
- `⌨️cli/🧭️repo-cli/🚦️verbs/🔁️replica-verbs/🦀️.rs:55` — `let message = MESSAGES.get(key).and_then(|row| row[language].as_str()).ok_or_else(|| format!("Declared replica message required: {key}"))?;`
- `⌨️cli/🧭️repo-cli/🚦️verbs/🔁️replica-verbs/🦀️.rs:64` — `let value = variables.iter().find(|(known, _)| *known == name).ok_or_else(|| format!("Replica message variable missing: {name}"))?;`
- `⌨️cli/🧭️repo-cli/🚦️verbs/🔁️replica-verbs/↩️undo/🦀️.rs:17` — `topology["storeMount"][platform].as_str().map(PathBuf::from).ok_or_else(|| "Declared store mount required".to_owned())`
- `⌨️cli/🧭️repo-cli/🚦️verbs/🔁️replica-verbs/🪪️identity/🦀️.rs:21` — `topology["storeMount"][platform].as_str().map(PathBuf::from).ok_or_else(|| "Declared store mount required".to_owned())`
- `⌨️cli/🧭️repo-cli/🚦️verbs/🔍️replica-verify-verbs/🔍️verify/🦀️.rs:178` — `Err("Replica verify timed out waiting for the daemon".to_owned())`
- `⌨️cli/🧭️repo-cli/🚦️verbs/🗜️replica-store-verbs/🗜️store-operations/🦀️.rs:50` — `let days = match parsed.values.get("--retention-days") { Some(text) => whole("--retention-days", text, 0, 3650)?, None => topology["replica"]["retenti`
- `⌨️cli/🧭️repo-cli/🚦️verbs/🗜️replica-store-verbs/🧱️fleet-compaction/🦀️.rs:22` — `let settings = Settings::from_value(&topology["replica"]["compaction"]).ok_or("Declared compaction settings required")?;`
- `⌨️cli/🧭️repo-cli/🚦️verbs/🧩️system-verbs/🔄️update/🦀️.rs:60` — `let filename = manifest.file_name().and_then(|name| name.to_str()).ok_or("Invalid manifest filename")?;`
- `⌨️cli/🧭️repo-cli/🚦️verbs/🧩️system-verbs/🔄️update/🦀️.rs:101` — `for project in document["projects"].as_array().ok_or("Invalid NuGet project report")? {`
- `⌨️cli/🧭️repo-cli/🚦️verbs/🧩️system-verbs/🔄️update/🦀️.rs:102` — `for framework in project["frameworks"].as_array().ok_or("Invalid NuGet frameworks")? {`
- `⌨️cli/🧭️repo-cli/🚦️verbs/🧩️system-verbs/🔄️update/🦀️.rs:104` — `for package in packages.as_array().ok_or("Invalid NuGet packages")? {`
- `⌨️cli/🧭️repo-cli/🚦️verbs/🧩️system-verbs/🔄️update/🦀️.rs:105` — `let target = framework["framework"].as_str().ok_or("Missing NuGet framework")?;`
- `⌨️cli/🧭️repo-cli/🚦️verbs/🧩️system-verbs/🔄️update/🦀️.rs:106` — `let id = package["id"].as_str().ok_or("Missing NuGet package ID")?;`
- `⌨️cli/🧭️repo-cli/🚦️verbs/🧩️system-verbs/🔄️update/🦀️.rs:107` — `let version = package["latestVersion"].as_str().ok_or("Missing NuGet version")?;`
- `⌨️cli/🧭️repo-cli/🚦️verbs/🧩️system-verbs/🔄️update/🦀️.rs:120` — `let directory = step.manifest.parent().ok_or("Missing package root")?;`
- `⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/🧒️process/🦀️.rs:18` — `let (tool, tail) = args.split_first().ok_or("Missing registered tool")?;`
- `⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/🧒️process/🦀️.rs:244` — `relay.join().map_err(|_| io::Error::other("owned pipe relay failed"))??;`
- `🎛️dashboard/⚙️preferences/🦀️.rs:152` — `fn check_cancelled(cancel:&AtomicBool)->io::Result<()>{if cancel.load(std::sync::atomic::Ordering::Acquire){Err(io::Error::new(io::ErrorKind::Interrup`
- `🎛️dashboard/🌀️daemon/🕹️control/🦀️.rs:41` — `Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "daemon did not list its sessions"))`
- `🎛️dashboard/🌀️daemon/🚚️transport/🦀️.rs:180` — `if !metadata.is_dir() || metadata.uid() != semio_ui_tui_terminal::pty::user_id() { return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied`
- `🎛️dashboard/🎛️console/⌨️terminal/🦀️.rs:146` — `Err(_) => self.message = text(self.de, "Enter a Unix timestamp in milliseconds", "Unix-Zeitstempel in Millisekunden eingeben").into(),`
- `🎛️dashboard/🎮️registry/🔎️source-discovery/🦀️.rs:174` — `if std::fs::symlink_metadata(path).and_then(|facts| if !physical_source(&facts) { Err(std::io::Error::other("source changed to link")) } else { facts.`
- `🎛️dashboard/📊️fleet/🧾️observation/🦀️.rs:47` — `let _locked = SAVE_LOCK.lock().map_err(|_| io::Error::other("fleet observation lock"))?;`
- `🎛️dashboard/📚️inventory/🦀️.rs:86` — `let directory = path.parent().ok_or_else(|| std::io::Error::other("snapshot path has no directory"))?;`
- `🎛️dashboard/🖥️terminal/🗂️plane/📥️read/🦀️.rs:96` — `let events = directories.read().map_err(|_| "claim journals are unreadable".to_string())?;`
- `🏃️test-runner/⚙️execution-and-parsing/🦀️.rs:81` — `.ok_or_else(|| format!("no recorded transcript for {}", argv.join(" ")))`
- `📊️metrics/🔌️git-source/🦀️.rs:153` — `self.logs.get(git_ref).cloned().ok_or_else(|| format!("transcript has no log for ref {git_ref:?}"))`
- `📊️metrics/🔌️git-source/🦀️.rs:157` — `self.tracked.get(git_ref).cloned().ok_or_else(|| format!("transcript has no tracked path list for ref {git_ref:?}"))`
- `📊️metrics/🔌️git-source/🦀️.rs:161` — `self.blobs.get(&GitTranscript::blob_key(git_ref, rel)).map(|body| body.as_bytes().to_vec()).ok_or_else(|| format!("transcript has no blob for {git_ref`
- `📐️model/🦀️.rs:141` — `other => Err(format!("unknown domain type {other}")),`
- `📚️library/⚖️laws/🧰️direct-tool-spawn/prune.rs:27` — `mutation::Error::DigestMismatch { observed } => io::Error::other(format!("test-spawn ledger changed during consultation (SHA-256 {observed})")),`
- `📚️library/🎛️commands/📝️commit/👤️contributor/🦀️.rs:60` — `if said.ok { Ok(said.out) } else { Err(if said.out.is_empty() { "git branch --show-current failed".to_owned() } else { said.out }) }`
- `📚️library/🎛️commands/📝️commit/👤️contributor/🦀️.rs:66` — `Err(error) => Some(format!("{command}: cannot read current branch: {error}")),`
- `📚️library/🎛️commands/🚀️release/🦀️.rs:80` — `None => Err(say(format!("usage: repo publish <{names}>"), format!("Verwendung: repo publish <{names}>"))),`
- `📚️library/🎛️commands/🧬️schema/🔏️atomic-write/🦀️.rs:9` — `let name = path.file_name().ok_or_else(|| io::Error::other("missing file name"))?;`
- `📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/🦀️.rs:380` — `match part { "" | "." => {}, ".." => { parts.pop().ok_or_else(|| refuse(format!("{name} leaves the root")))?; }, other => parts.push(other) }`
- `📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🦀️.rs:1277` — `pub fn start(_config: Config) -> std::io::Result<Self> { Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "Compiler broker needs sockets or pi`
- `📚️library/🏗️build/🦀️.rs:63` — `"storybook" => Err(Text::new("Storybook build accepts only its declared intent", "Der Storybook-Build akzeptiert nur seine deklarierte Absicht")),`
- `📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs:860` — `fn directory(&self, partition: &Path, _: bool) -> Result<PathBuf, Message> { self.accepts.then(|| partition.join("m")).ok_or_else(|| "directory fixtur`
- `📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs:894` — `fn directory(&self, _: &Path, _: bool) -> Result<PathBuf, Message> { Err("directory fixture not selected".into()) }`
- `📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🔌️store/🦀️.rs:21` — `let parent = partition.parent().ok_or("Compiler partition parent required")?;`
- `📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🔌️store/🦀️.rs:24` — `let base = canonical(parent.parent().ok_or("Compiler volume host required")?)?;`
- `📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🔌️store/🦀️.rs:25` — `base.join(parent.file_name().ok_or("Compiler volume name required")?)`
- `📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🔌️store/🦀️.rs:29` — `let directory = parent.join(partition.file_name().ok_or("Compiler partition name required")?);`
- `📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🔌️store/🦀️.rs:31` — `.map_err(|error| format!("Published Darwin compiler directory required: {error:?}"))?;`
- `📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🔌️store/🦀️.rs:36` — `.map_err(|error| format!("Case-sensitive Darwin compiler directory required: {error:?}"))?;`
- `📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🔖️attempt/🦀️.rs:30` — `let invalid = || io::Error::new(io::ErrorKind::PermissionDenied, "Exact physical retained checkout and manifest required");`
- `📚️library/🏗️build/🌐️remote-cache/📊️status/🦀️.rs:191` — `probe.as_object_mut().ok_or_else(|| broken("a probe is not an object"))?.insert("authorized", access);`
- `📚️library/🏗️build/🌐️remote-cache/📊️status/🦀️.rs:216` — `let reason = fault["reason"].as_str().ok_or_else(|| broken("server fault without a reason"))?;`
- `📚️library/🏗️build/🌐️remote-cache/🧹️collector/📊️usage/🦀️.rs:64` — `usage.bytes = usage.bytes.checked_add(info.len()).ok_or_else(|| io::Error::other("cache byte count overflow"))?;`
- `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩺️workers/🦀️.rs:33` — `let name = origin.as_deref().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "exact worker origin required"))?;`
- `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩺️workers/🦀️.rs:70` — `complete &= task.join().map_err(|_| io::Error::other("worker enrichment failed"))??;`
- `📚️library/🏗️build/🏛️sealed/🌳️drift/🔍️facts/🦀️.rs:24` — `io::Error::new(io::ErrorKind::InvalidInput, "sealed drift request")`
- `📚️library/🏗️build/🏡️resident/🚪️client/🔑️key/🦀️.rs:16` — `io::Error::new(io::ErrorKind::InvalidData, "invalid resident service key")`
- `📚️library/🏗️build/🏡️resident/🚪️client/🪪️identity/🦀️.rs:53` — `let invalid = || io::Error::new(io::ErrorKind::InvalidData, "invalid private resident credential");`
- `📚️library/🏗️build/🏷️claims/⌨️command/🦀️.rs:281` — `claims::deferred::record(self.journal, "deferred", &own, now).map_err(|_| format!("claims folder {} cannot be written", self.journal.display()))?;`
- `📚️library/🏗️build/🏷️claims/⌨️command/🦀️.rs:290` — `.map_err(|_| format!("claims folder {} cannot be written", self.directories.write.display()))?;`
- `📚️library/🏗️build/📸️snapshot/⏭️advance/🦀️.rs:261` — `apply::Refusal::Unsafe(path) => Refusal::Io(io::Error::other(format!("unsafe snapshot path: {path}"))),`
- `📚️library/🏗️build/📸️snapshot/📜️manifest/physical.rs:107` — `io::Error::other("source cut read stopped")`
- `📚️library/🏗️build/📸️snapshot/🪟️copy/🦀️.rs:163` — `for worker in workers { worker.join().map_err(|_| io::Error::other("clone worker stopped"))?; }`
- `📚️library/🏗️build/🔬️typecheck/⚙️compiler/🦀️.rs:68` — `let unavailable = || io::Error::other("The admitted JavaScript runtime is not available");`
- `📚️library/🏗️build/🔬️typecheck/🏃️local/🦀️.rs:321` — `let cache = planner::cache(&root,&root,policy(),&env).ok_or_else(||io::Error::other("Typecheck cache required"))?;`
- `📚️library/🏗️build/🔬️typecheck/🏃️local/🦀️.rs:330` — `let signal = version::observe_cancellation().ok_or_else(||io::Error::other("Typecheck cancellation unavailable"))?;`
- `📚️library/🏗️build/🕸️graph/🏭️native-producer/⌨️command/🦀️.rs:24` — `fn failure(error: GraphReservationError) -> io::Error { io::Error::other(format!("graph store refused: {error:?}")) }`
- `📚️library/🏗️build/🕸️graph/🏭️native-producer/⌨️command/🦀️.rs:78` — `let answer = project_reset(&request.to_string(), 75, cancelled).map_err(|code| io::Error::other(format!("reset plan refused ({code})")))?;`
- `📚️library/🏗️build/🗂️queries/direct_lane.rs:123` — `let mut follower = follower.lock().map_err(|_| io::Error::other("task log follower"))?;`
- `📚️library/🏗️build/🗓️scheduler/🎟️ticket/lifecycle.rs:165` — `beat.join().map_err(|_|Error::Store(invalid("scheduler heartbeat stopped")))??;`
- `📚️library/🏗️build/🗓️scheduler/🎟️ticket/lifecycle.rs:206` — `let done=work.take().ok_or_else(||invalid("scheduler repeated ordinary work"))?(context)?;`
- `📚️library/🏗️build/🗓️scheduler/🎟️ticket/transition.rs:55` — `let rows=state["finished"].as_array().ok_or_else(||invalid("scheduler finished rows"))?;`
- `📚️library/🏗️build/🗓️scheduler/🎟️ticket/transition.rs:168` — `Position::Queued(position(state,&ticket.job_id,at).ok_or_else(||invalid("scheduler queue position"))?)`
- `📚️library/🏗️build/🗓️scheduler/🔒️writer/ticket.rs:47` — `let start=queue::own_start().ok_or_else(||io::Error::other("scheduler ticket requires live owner identity"))?;`
- `📚️library/🏗️build/🚉️land/📋️status/🦀️.rs:36` — `let unavailable = || io::Error::other("local wall clock unavailable");`
- `📚️library/🏗️build/🚉️land/🗃️staging/⌨️command/🦀️.rs:147` — `if valid { Ok(Some(stage)) } else { Err(invalid("the document does not match the Stage schema".into())) }`
- `📚️library/🏗️build/🚢️fleet-status/⌨️command/📊️status/🖥️hosts/🎛️command/🦀️.rs:134` — `let rows = scheduler.join().unwrap_or_else(|_| Err("the scheduler observation failed".to_owned()));`
- `📚️library/🏗️build/🚢️fleet-status/📥️readers/🚀️offload/🦀️.rs:122` — `.ok_or_else(|| if cancelled() { ctx.timeout() } else { "compiler slots unavailable".to_owned() })`
- `📚️library/🏗️build/🚧️limits/👁️watch/🦀️.rs:53` — `Err(mpsc::RecvTimeoutError::Disconnected)=>return Some(Err(io::Error::other("limits store reader exited"))),`
- `📚️library/🏗️build/🚧️limits/🔒️lock/🦀️.rs:20` — `let data=read.ok_or_else(||"Physical Cargo input unavailable".to_owned())?;`
- `📚️library/🏗️build/🧰️tool-setup/📋️report/native-probe.rs:650` — `errors.join().map_err(|_| std::io::Error::other("owned stderr relay failed"))??;`
- `📚️library/🏗️build/🧰️tool-setup/📋️report/native-probe.rs:651` — `let status = waiter.join().map_err(|_| std::io::Error::other("owned child wait failed"))?;`
- `📝️todos/📇️index/🦀️.rs:586` — `Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "the operating system keeps its own change journal"))`
- `🔌️mcp/🚦️routing/request_value.rs:49` — `Number::from_f64(value).map(Value::Number).ok_or_else(|| E::custom("invalid JSON number"))`
- `🧩️providers/🐙️github-management/🦀️.rs:147` — `let parsed: Value = serde_json::from_str(&stdout).map_err(|error| output_unreadable("gh api graphql (issue parent)", error))?;`
- `🪝️hooks/🎯️hook-model/🦀️.rs:67` — `HookEvent::parse(raw).ok_or_else(|| HookError::new(format!("invalid hook event {raw:?}, valid events: {}", hook_event_slugs().join(", "))))`

## sync-ready (`🤝️shared-worktree`)

- `🤝️shared-worktree/📒️journal/✍️append/🦀️.rs:28` — `if events.is_empty() { return prior.ok_or_else(|| Error::Refused("append of at least one event", origin.to_owned())); }`
- `🤝️shared-worktree/📒️journal/🛢️blob/🦀️.rs:352` — `if stored.stable { Ok(stored.created) } else { Err(Error::Refused("blob source (changed while publishing)", sha256.to_owned())) }`
- `🤝️shared-worktree/🔁️replica/⚙️engine/🧾️proof/🦀️.rs:40` — `self.faults.note(faults::Fault { kind: "manifest-gap", origin: self.settings.origin.clone(), path: Some(first), segment: None, byte: None, event: None`
- `🤝️shared-worktree/🔁️replica/⚙️engine/🧾️proof/🦀️.rs:117` — `self.faults.note(faults::Fault { kind: "manifest-unprovable", origin: self.settings.origin.clone(), path: None, segment: None, byte: None, event: None`
- `🤝️shared-worktree/🔁️replica/🏃️daemon/🦀️.rs:74` — `let field = |name: &str| value[name].as_str().filter(|text| !text.is_empty()).map(str::to_owned).ok_or_else(|| format!("Closed replica machine require`
- `🤝️shared-worktree/🔁️replica/🏃️daemon/♻️retirement/🦀️.rs:54` — `let reason: String = format!("probation: a put of {path} differs from the head of its path; the origin is lifted by the fleet{later} once it drained a`
- `🤝️shared-worktree/🔁️replica/🏃️daemon/🔄️update/🦀️.rs:133` — `Err(_) => return Check::Failed { reason: "the native code is being prepared".to_owned(), again: true },`
- `🤝️shared-worktree/🔁️replica/🏃️daemon/🔄️update/🦀️.rs:137` — `Some(Failure::Missing) => Check::Failed { reason: format!("no native code of {} is in the store and this machine does not build", &digest[..12.min(dig`
- `🤝️shared-worktree/🔁️replica/🏃️daemon/🔄️update/🦀️.rs:140` — `None => { self.start(digest); Check::Failed { reason: "the native code is being prepared".to_owned(), again: true } }`
- `🤝️shared-worktree/🔁️replica/🏃️daemon/🔬️selfcheck/🦀️.rs:21` — `let document: Value = serde_json::from_str(text).map_err(|error| format!("{name} texts are not valid JSON: {error}"))?;`
- `🤝️shared-worktree/🔁️replica/🏃️daemon/🔬️selfcheck/🦀️.rs:24` — `let messages = document["messages"].as_object().ok_or_else(|| format!("{name} texts have no messages"))?;`
- `🤝️shared-worktree/🔁️replica/🏃️daemon/🔬️selfcheck/🦀️.rs:30` — `let document: Value = serde_json::from_str(text).map_err(|error| format!("{name} schema is not valid JSON: {error}"))?;`
- `🤝️shared-worktree/🔁️replica/🏃️daemon/🔬️selfcheck/🦀️.rs:31` — `document["definitions"].as_object().filter(|definitions| !definitions.is_empty()).map(|_| 1).ok_or_else(|| format!("{name} schema has no definitions")`
- `🤝️shared-worktree/🔁️replica/🏃️daemon/🔬️selfcheck/🦀️.rs:90` — `if arrived { Ok(()) } else { Err(format!("a file did not reach the second daemon within {} s", limit.as_secs())) }`
- `🤝️shared-worktree/🔁️replica/🏃️daemon/🛟️supervise/🦀️.rs:35` — `let mut child = command.spawn().map_err(|error| format!("self-check could not start: {error}"))?;`
- `🤝️shared-worktree/🔁️replica/🏃️daemon/🛟️supervise/🦀️.rs:113` — `let relative = file.strip_prefix(&base).map_err(|_| io::Error::other(format!("a source lies outside the worktree: {}", file.display())))?;`
- `🤝️shared-worktree/🔁️replica/👁️watcher/🦀️.rs:62` — `{ let _ = (root, layout); Err("no native watcher on this platform".to_owned()) }`
- `🤝️shared-worktree/🔁️replica/👁️watcher/🐧️inotify/🦀️.rs:44` — `return if error.kind() == io::ErrorKind::NotFound || error.raw_os_error() == Some(20) { Ok(()) } else if error.raw_os_error() == Some(NO_SPACE) { Err(`
- `🤝️shared-worktree/🔁️replica/💽️engine-persist/🦀️.rs:110` — `pub fn finish(self) -> Result<u32, Error> { self.handle.join().map_err(|_| Error::Io(std::io::Error::other("the save panicked")))?.map_err(|text| Erro`
- `🤝️shared-worktree/🔁️replica/📣️conflicts/🦀️.rs:311` — `Ok(content) => read_ledger(&content, &home.origin, true).ok_or_else(|| Error::Local("the local conflict ledger is torn".to_owned())),`
- `🤝️shared-worktree/🔁️replica/🔄️engine-refresh/🧾️proof/🦀️.rs:58` — `self.faults.note(faults::Fault { kind: "manifest-unprovable", origin: self.settings.origin.clone(), path: None, segment: None, byte: None, event: None`
- `🤝️shared-worktree/🔁️replica/🔄️engine-refresh/🧾️proof/🦀️.rs:133` — `self.faults.note(faults::Fault { kind: "manifest-gap", origin: self.settings.origin.clone(), path: first, segment: None, byte: None, event: None, reas`
- `🤝️shared-worktree/🔁️replica/🔄️native/🦀️.rs:122` — `output.is_file().then_some(output).ok_or_else(|| "the build produced no binary".to_owned())`
- `🤝️shared-worktree/🔁️replica/🔄️native/📤️publication/🦀️.rs:103` — `fs::write(&part, format!("{marker}\n")).and_then(|()| fs::rename(&part, &last)).map_err(|error| { let _ = fs::remove_file(&part); format!("the withdra`
- `🤝️shared-worktree/🔁️replica/🔄️native/📤️publication/🦀️.rs:120` — `let record = match sha256 { None => held.first(), Some(wanted) => held.iter().find(|record| record.sha256 == wanted) }.ok_or_else(|| format!("no publi`
- `🤝️shared-worktree/🔁️replica/🔄️native/📤️publication/🦀️.rs:126` — `fs::write(&part, format!("{marker}\n")).and_then(|()| fs::rename(&part, &file)).map_err(|error| { let _ = fs::remove_file(&part); format!("the promoti`
- `🤝️shared-worktree/🔁️replica/🔄️native/📤️publication/🦀️.rs:268` — `if fs::hard_link(&payload, &file).is_err() { fs::copy(&payload, &file).map_err(|error| format!("the payload cannot be copied: {error}"))?; }`
- `🤝️shared-worktree/🔁️replica/🔄️native/📤️publication/🦀️.rs:298` — `let bytes = fs::read(file).map_err(|error| format!("the binary cannot be read: {error}"))?;`
- `🤝️shared-worktree/🔁️replica/🔄️native/📤️publication/🦀️.rs:302` — `RECORD.validate_json(&record.to_string()).map_err(|error| format!("invalid native publication record: {error:?}"))?;`
- `🤝️shared-worktree/🔁️replica/🔄️native/📤️publication/🦀️.rs:348` — `let record = held.iter().find(|record| record.sha256 == sha).ok_or("the record vanished")?;`
- `🤝️shared-worktree/🔁️replica/🔄️native/📤️publication/🦀️.rs:351` — `let length = fs::metadata(&file).map_err(|error| format!("the published binary cannot be read: {error}"))?.len();`
- `🤝️shared-worktree/🔁️replica/🛟️supervisor/🔏️code/🦀️.rs:149` — `let seal = read_seal(&local).ok_or("local snapshot: no closed seal")?;`
- `🤝️shared-worktree/🔁️replica/🛬️engine-follow/🦀️.rs:168` — `let parent = copy.parent().ok_or_else(|| io::Error::other("the copy has no directory"))?;`
- `🤝️shared-worktree/🔁️replica/🛬️engine-follow/🦀️.rs:170` — `let name = copy.file_name().ok_or_else(|| io::Error::other("the copy has no name"))?.to_string_lossy().into_owned();`
- `🤝️shared-worktree/🔁️replica/🧷️sidecars/🦀️.rs:60` — `let number = |item: &Value, key: &str| item[key].as_u64().ok_or_else(|| format!("sidecars: {key} is not a count"));`
- `🤝️shared-worktree/🔁️replica/🧷️sidecars/🦀️.rs:61` — `let text = |item: &Value, key: &str| item[key].as_str().map(str::to_owned).ok_or_else(|| format!("sidecars: {key} is not text"));`
- `🤝️shared-worktree/🔁️replica/🧷️sidecars/🦀️.rs:62` — `let list = |item: &Value, key: &str| item[key].as_array().map(|rows| rows.iter().filter_map(|row| row.as_str().map(str::to_owned)).collect::<Vec<_>>()`
- `🤝️shared-worktree/🔁️replica/🧷️sidecars/🦀️.rs:63` — `let children = value["children"].as_array().ok_or("sidecars: children is not a list")?.iter().map(|item| Ok(Child { name: text(item, "name")?, script:`
- `🤝️shared-worktree/🔁️replica/🧷️sidecars/🦀️.rs:65` — `Ok(Self { enabled: value["enabled"].as_bool().ok_or("sidecars: enabled is not a flag")?, start_after_seconds: number(value, "startAfterSeconds")?, res`
- `🤝️shared-worktree/🔁️replica/🧷️sidecars/🦀️.rs:108` — `validator("Record").validate_json(&value.to_string()).map_err(|error| format!("Closed sidecar record required: {error:?}"))?;`
- `🤝️shared-worktree/🔁️replica/🧷️sidecars/🦀️.rs:129` — `validator("Lease").validate_json(&value.to_string()).map_err(|error| format!("Closed sidecar lease required: {error:?}"))?;`
- `🤝️shared-worktree/🔁️replica/🧷️sidecars/🦀️.rs:226` — `pub fn check_health(value: &Value) -> Result<(), String> { validator("Health").validate_json(&value.to_string()).map(|_| ()).map_err(|error| format!("`
- `🤝️shared-worktree/🔁️replica/🧾️manifest-proof/🌱️seed/🦀️.rs:94` — `Err(TryRecvError::Disconnected) => { self.failure = Some("the snapshot reader ended without a result".to_owned()); self.ended = true; }`
- `🤝️shared-worktree/🗜️compaction/🦀️.rs:288` — `let invalid = || io::Error::new(io::ErrorKind::InvalidData, "valid conflict ledger required for reclaim");`
- `🤝️shared-worktree/🚶️walk/🦀️.rs:58` — `fn cancelled() -> io::Error { io::Error::new(io::ErrorKind::Interrupted, "worktree walk cancelled") }`

## storage doctor, not compiled

- `📚️library/🏗️build/🩺️doctor/🔎️probes/💾️storage/📈️grow/🦀️.rs:33` — `Err(error) => Err(format!("The image lease of {id} is not available: {error:?}")),`
- `📚️library/🏗️build/🩺️doctor/🔎️probes/💾️storage/📜️journal/🦀️.rs:30` — `if written == read { Ok(event) } else { Err("The event carries members outside the closed schema".to_owned()) }`
