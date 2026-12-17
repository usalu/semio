//! 📼️ Subject adapter of the replay case: the daemon wire crate keeps what a session printed in memory and in rotating log
//! files, a tracker follows the terminal modes of the bytes and the daemon replays both to a view that attaches late. The
//! expected bytes are the committed vectors; every handler throws when the subject differs from them.
//!
//! @see ./🥒️.feature
//! @see https://invisible-island.net/xterm/ctlseqs/ctlseqs.html
//! @see ../../🌀️daemon/📼️replay/🦀️.rs

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
use semio_framework_repo_dashboard_daemon as _;

#[cfg(feature = "sut")]
#[path = "../../🌀️daemon/🧪️tests/🧰️harness/🦀️.rs"]
mod harness;

#[cfg(feature = "sut")]
mod subject {
    use super::harness::{environment, flag, number, object, text, Daemon, Raw, View};
    use semio_framework_repo_dashboard_daemon::{clients, control};
    use semio_framework_repo_dashboard_wire::ipc::{self, ClientMsg, ServerMsg, SessionCommand, SessionInfo, SessionStatus};
    use semio_framework_repo_dashboard_wire::journal;
    use semio_framework_repo_dashboard_wire::replay::{self, Fetch, SessionLog, Tracker};
    use semio_repo_test_host::{Context, Json, Outcome};
    use std::collections::BTreeSet;
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    const VECTORS: &str = "shared://📼️replay/🔣️.json";
    const CHILD: &str = "shared://🌀️control-plane/child.mjs";
    const BURST: &str = "shared://📼️replay/burst.mjs";

    /// 🧫️ One committed vector group.
    fn vectors(ctx: &Context<'_>, name: &str) -> Result<Json, String> {
        ctx.input_json(VECTORS)?.get(name).cloned().ok_or_else(|| format!("no {name} vectors"))
    }

    /// 🔢️ A numeric vector member.
    fn size(vector: &Json, key: &str) -> Result<usize, String> {
        match vector.get(key) {
            Some(Json::Number(value)) => Ok(*value as usize),
            _ => Err(format!("vector {key} is not a number")),
        }
    }

    /// 🔤️ A text vector member.
    fn string(vector: &Json, key: &str) -> Result<String, String> { vector.get(key).map(|_| vector.str(key)).ok_or_else(|| format!("vector {key} is absent")) }

    /// ⚖️ Throws when the subject differs from the vector.
    fn must(held: bool, what: impl FnOnce() -> String) -> Result<(), String> { if held { Ok(()) } else { Err(what()) } }

    /// 🧾️ Throws unless `found` equals `wanted`, showing both.
    fn same(found: &[u8], wanted: &str, what: &str) -> Result<(), String> { must(found == wanted.as_bytes(), || format!("{what}: {:?} is not {wanted:?}", String::from_utf8_lossy(found))) }

    /// 🗂️ A fresh directory below the work directory.
    fn directory(ctx: &Context<'_>, name: &str) -> Result<PathBuf, String> {
        let path = ctx.work_dir.join(name);
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).map_err(|error| error.to_string())?;
        Ok(path)
    }

    /// 📜️ The numbered lines of the output the vectors describe.
    fn lines(ctx: &Context<'_>, count: usize) -> Result<Vec<u8>, String> {
        let template = ctx.input_json(VECTORS)?.str("line");
        Ok((0..count).flat_map(|index| template.replace("{index:07}", &format!("{index:07}")).into_bytes()).collect())
    }

    /// 🧩️ Joins parts of a stream.
    fn stream(parts: Vec<Vec<u8>>) -> Vec<u8> { parts.concat() }

    /// 🔡️ Printable form of bytes for a projection.
    fn shown(bytes: &[u8]) -> Json { text(&String::from_utf8_lossy(bytes)) }

    /// 🎞️ Reads everything a replay would send from `start` to the present.
    fn replayed(log: &mut SessionLog, start: u64) -> Result<Vec<u8>, String> {
        let mut bytes = Vec::new();
        let mut at = start;
        while at < log.end() {
            let before = bytes.len();
            must(log.read(at, 32 * 1024, &mut bytes) == Fetch::Data, || format!("offset {at} cannot be read"))?;
            at += (bytes.len() - before) as u64;
        }
        Ok(bytes)
    }

    /// 🧮️ A tracker that was handed a preamble and then the stream from the replay start.
    fn after_replay(stream: &[u8], start: u64, preamble: &[u8]) -> Tracker {
        let mut tracker = Tracker::new(None);
        tracker.feed(preamble, 0);
        tracker.feed(&stream[start as usize..], preamble.len() as u64);
        tracker
    }

    /// 🧮️ A tracker that read the whole stream.
    fn whole(stream: &[u8]) -> Tracker {
        let mut tracker = Tracker::new(None);
        tracker.feed(stream, 0);
        tracker
    }

    /// 📏️ The replay of one session of printed lines starts at a line and its bytes equal the output from there.
    fn from_a_line(output: &[u8], log: &mut SessionLog) -> Result<(u64, bool), String> {
        let (start, preamble, truncated) = log.replay();
        must(start == 0 || output[start as usize - 1] == b'\n', || format!("a replay starts inside a line at {start}"))?;
        must(preamble.is_empty(), || "a stream without modes has a preamble".into())?;
        must(replayed(log, start)? == output[start as usize..], || "the replayed bytes are not the tail of the output".into())?;
        Ok((start, truncated))
    }

    /// 🏁️ A replay starts at a line and ends at the present.
    pub fn at_a_line(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vector = vectors(ctx, "atALine")?;
        let output = lines(ctx, size(&vector, "lines")?)?;
        let root = directory(ctx, "at-a-line")?;
        let mut log = SessionLog::create(&root, "task", None);
        log.append(&output);
        must(log.end() == output.len() as u64, || "the log does not end where the output ends".into())?;
        let (start, truncated) = from_a_line(&output, &mut log)?;
        must(truncated && start > 0, || "a session larger than the ring replays everything".into())?;
        must(output.len() as u64 - start <= replay::RING_BYTES as u64 + replay::MARK_SPACING * 2, || "the replay is longer than the ring and a spacing".into())?;
        let mut rest = Vec::new();
        must(log.read(log.end(), 1024, &mut rest) == Fetch::Current, || "the present is not current".into())?;
        let (_, preamble, _) = log.replay();
        same(&preamble, &vector.str("preamble"), "the preamble of plain lines")?;
        Ok(Outcome::projection(object(vec![("truncated", flag(truncated)), ("startsAtLine", flag(true)), ("preamble", shown(&preamble)), ("bytesEqualTheTail", flag(true)), ("endsAtThePresent", flag(true)), ("withinTheRingAndASpacing", flag(true))])))
    }

    /// 🎚️ A replay restores the modes and the modes after it equal those of the whole output.
    pub fn terminal_modes(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vector = vectors(ctx, "modes")?;
        let output = stream(vec![vector.str("head").into_bytes(), lines(ctx, size(&vector, "lines")?)?, vector.str("tail").into_bytes(), lines(ctx, size(&vector, "tailLines")?)?]);
        let root = directory(ctx, "terminal-modes")?;
        let mut log = SessionLog::create(&root, "task", None);
        log.append(&output);
        let (start, preamble, _) = log.replay();
        must(start > 0, || "the replay starts at the beginning".into())?;
        same(&preamble, &string(&vector, "replayPreamble")?, "the preamble the replay begins with")?;
        let restored = after_replay(&output, start, &preamble);
        let everything = whole(&output);
        same(&restored.preamble(), &string(&vector, "wholePreamble")?, "the modes after the replay")?;
        must(restored.preamble() == everything.preamble(), || "the modes after the replay differ from those after the whole output".into())?;
        must(restored.title() == Some(vector.str("title").as_str()), || format!("the title after the replay is {:?}", restored.title()))?;
        Ok(Outcome::projection(object(vec![("replayPreamble", shown(&preamble)), ("modesAfterTheReplay", shown(&restored.preamble())), ("modesAfterTheWholeOutput", shown(&everything.preamble())), ("equal", flag(true)), ("title", text(restored.title().unwrap_or("")))])))
    }

    /// ⌨️ A replay re-establishes exactly the input modes that are still on.
    pub fn input_modes(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vector = vectors(ctx, "inputModes")?;
        let mut output = stream(vec![vector.str("head").into_bytes(), lines(ctx, size(&vector, "lines")?)?]);
        let root = directory(ctx, "input-modes")?;
        let mut log = SessionLog::create(&root, "task", None);
        log.append(&output);
        let (start, preamble, _) = log.replay();
        must(start > 0, || "the replay starts at the beginning".into())?;
        same(&preamble, &string(&vector, "replayPreamble")?, "the input modes of the replay")?;
        let off = vector.str("off");
        log.append(off.as_bytes());
        output.extend_from_slice(off.as_bytes());
        let (start, preamble, _) = log.replay();
        let restored = after_replay(&output, start, &preamble).preamble();
        same(&restored, &string(&vector, "afterOffPreamble")?, "the input modes after some were switched off")?;
        Ok(Outcome::projection(object(vec![("replayPreamble", shown(&preamble)), ("modesAfterSwitchingSomeOff", shown(&restored))])))
    }

    /// 🖼️ A full-screen program is replayed from the moment it took the screen.
    pub fn full_screen(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vector = vectors(ctx, "fullScreen")?;
        let mut output = lines(ctx, size(&vector, "linesBefore")?)?;
        let entered = output.len() as u64;
        output.extend_from_slice(vector.str("enter").as_bytes());
        let (frame, rows) = (vector.str("frame"), size(&vector, "rows")?);
        for index in 0..size(&vector, "frames")? { output.extend_from_slice(frame.replace("{row}", &(index % rows + 1).to_string()).replace("{index:06}", &format!("{index:06}")).as_bytes()); }
        must(output.len() > replay::RING_BYTES, || "the redraws do not fill the ring".into())?;
        let root = directory(ctx, "full-screen")?;
        let mut log = SessionLog::create(&root, "task", None);
        log.append(&output);
        let (start, preamble, _) = log.replay();
        must(start == entered, || format!("the screen is rebuilt from {start}, not from its first frame at {entered}"))?;
        same(&preamble, &vector.str("preamble"), "the modes before the program took the screen")?;
        Ok(Outcome::projection(object(vec![("startsWhereTheProgramTookTheScreen", flag(true)), ("startOffset", number(start as i64)), ("preamble", shown(&preamble))])))
    }

    /// ♾️ However much was printed, a replay starts at a line and equals the output from there.
    pub fn property(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vector = vectors(ctx, "property")?;
        let mut found = Vec::new();
        for count in vector.array("lineCounts") {
            let Json::Number(count) = count else { return Err("a line count is not a number".into()) };
            let output = lines(ctx, count as usize)?;
            let root = directory(ctx, &format!("property-{count}"))?;
            let mut log = SessionLog::create(&root, "task", None);
            log.append(&output);
            let (_, truncated) = from_a_line(&output, &mut log)?;
            found.push(object(vec![("lines", number(count as i64)), ("startsAtLine", flag(true)), ("bytesEqualTheTail", flag(true)), ("truncated", flag(truncated))]));
        }
        Ok(Outcome::projection(object(vec![("replays", Json::Array(found))])))
    }

    /// 🗄️ Output beyond the ring is read from the files, also by a daemon that was restarted.
    pub fn beyond_the_ring(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vector = vectors(ctx, "files")?;
        let output = lines(ctx, size(&vector, "lines")?)?;
        must(output.len() > replay::RING_BYTES * 4 && output.len() as u64 > replay::SEGMENT_BYTES, || "the output fits the ring".into())?;
        let (early, tail) = (size(&vector, "earlyBytes")?, size(&vector, "tailBytes")?);
        let root = directory(ctx, "beyond-the-ring")?;
        let mut log = SessionLog::create(&root, "task", None);
        log.append(&output);
        let mut first = Vec::new();
        must(log.read(0, early, &mut first) == Fetch::Data && first == output[..early], || "the first bytes are not read from the files".into())?;
        log.flush();
        let mut restored = SessionLog::restore(&root, "task");
        must(restored.end() == output.len() as u64, || "an ended session's log does not survive its daemon".into())?;
        let mut last = Vec::new();
        must(restored.read(output.len() as u64 - tail as u64, early, &mut last) == Fetch::Data && last == output[output.len() - tail..], || "the last bytes are not read from the files".into())?;
        let (start, _, truncated) = restored.replay();
        must(truncated && start > 0, || "a restored log does not replay its recent tail".into())?;
        Ok(Outcome::projection(object(vec![("firstBytesFromTheFiles", flag(true)), ("restoredEnd", number(restored.end() as i64)), ("lastBytesFromTheFiles", flag(true)), ("restoredReplayIsATail", flag(true))])))
    }

    /// 🧹️ Only the current file and the one before it are kept.
    pub fn retired_segments(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vector = vectors(ctx, "files")?;
        let output = lines(ctx, size(&vector, "retireLines")?)?;
        let root = directory(ctx, "retired-segments")?;
        let mut log = SessionLog::create(&root, "task", None);
        log.append(&output);
        log.flush();
        must(log.oldest() >= replay::SEGMENT_BYTES * size(&vector, "segmentsKept")? as u64, || format!("the log keeps from {}", log.oldest()))?;
        let mut gone = Vec::new();
        must(log.read(0, 16, &mut gone) == Fetch::Lost, || "retired output is not lost".into())?;
        let (start, _, truncated) = log.replay();
        must(truncated && start >= log.oldest(), || "a replay starts before what is kept".into())?;
        Ok(Outcome::projection(object(vec![("keepsAtLeastTheLastTwoFiles", flag(true)), ("retiredOutputIsLost", flag(true)), ("replayStartsWithinWhatIsKept", flag(true))])))
    }

    /// 🔁️ A second run continues the log from clean terminal modes.
    pub fn second_run(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vector = vectors(ctx, "rerun")?;
        let (first, second) = (vector.str("first"), vector.str("second"));
        let root = directory(ctx, "second-run")?;
        let mut log = SessionLog::create(&root, "task", None);
        log.append(first.as_bytes());
        let separator = log.separator();
        same(&separator, &string(&vector, "separator")?, "the separator of a daemon that saw the first run")?;
        log.append(&separator);
        log.append(second.as_bytes());
        log.flush();
        let mut restored = SessionLog::restore(&root, "task");
        let mut bytes = Vec::new();
        must(restored.read(0, 1 << 20, &mut bytes) == Fetch::Data, || "the log cannot be read".into())?;
        let wanted = [first.as_bytes(), separator.as_slice(), second.as_bytes()].concat();
        must(bytes == wanted, || format!("the log reads {:?}", String::from_utf8_lossy(&bytes)))?;
        same(&restored.separator(), &string(&vector, "restoredSeparator")?, "the separator of a daemon that never saw the first run")?;
        Ok(Outcome::projection(object(vec![("separator", shown(&separator)), ("restoredSeparator", shown(&restored.separator())), ("logReadsBothRunsInOrder", flag(true))])))
    }

    /// 🧺️ Log files of sessions nobody keeps are deleted.
    pub fn sweep(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vector = vectors(ctx, "sweep")?;
        let root = directory(ctx, "sweep")?;
        let mut kept = SessionLog::create(&root, "kept", None);
        let mut dropped = SessionLog::create(&root, "dropped", None);
        kept.append(vector.str("kept").as_bytes());
        dropped.append(vector.str("dropped").as_bytes());
        kept.flush();
        dropped.flush();
        replay::sweep_logs(&root, &BTreeSet::from([replay::log_stem("kept")]));
        let (kept_end, dropped_end) = (SessionLog::restore(&root, "kept").end(), SessionLog::restore(&root, "dropped").end());
        must(kept_end as usize == size(&vector, "keptEnd")? && dropped_end as usize == size(&vector, "droppedEnd")?, || format!("{kept_end} bytes kept, {dropped_end} dropped"))?;
        Ok(Outcome::projection(object(vec![("keptEnd", number(kept_end as i64)), ("droppedEnd", number(dropped_end as i64))])))
    }

    /// 🕰️ Waits until a view has been told everything the daemon replays.
    fn complete(view: &mut View) -> Result<(), String> { must(view.until(Duration::from_secs(10), |view| view.replayed()), || "the replay never completed".into()) }

    /// 🚀️ A child program of the shared fixture, as a session command.
    fn child(ctx: &Context<'_>, mode: &str, args: &[&str], root: &std::path::Path) -> SessionCommand { super::harness::child_command(ctx, mode, args, root) }

    /// 🔭️ Where in the control messages of a view a message of the replay of one session sits.
    fn position(view: &View, wanted: &dyn Fn(&ServerMsg) -> bool) -> Result<usize, String> { view.control.iter().position(wanted).ok_or_else(|| "a replay message is missing".to_string()) }

    /// 🏃️ A task that exited is replayed to a later view, read offline and replayed again by a restarted daemon.
    pub fn exited_task(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vector = vectors(ctx, "daemon")?;
        let (code, wanted) = (size(&vector, "exitCode")?, vector.str("exitText"));
        ctx.input(CHILD)?;
        let daemon = Daemon::start(ctx, "exited-task");
        let mut first = daemon.view();
        first.attach("first");
        first.spawn("t1", child(ctx, "exit", &[code.to_string().as_str()], &daemon.root));
        must(first.until(Duration::from_secs(20), |view| view.sessions.get("t1").is_some_and(|session| session.status == SessionStatus::Exited)), || format!("the task never exited: {:?} {:?}", first.sessions, first.errors()))?;
        let info = first.session("t1")?;
        must(info.code == Some(code as i32) && info.pid.is_some() && info.started_ms > 0 && info.ended_ms.is_some_and(|ended| ended >= info.started_ms), || format!("the exit is not recorded: {info:?}"))?;
        must(first.until(Duration::from_secs(5), |view| view.text("t1").contains(&wanted)), || format!("live output: {:?}", first.text("t1")))?;
        let mut second = daemon.view();
        second.attach("second");
        complete(&mut second)?;
        must(second.text("t1").contains(&wanted), || format!("replay: {:?}", second.text("t1")))?;
        let start = position(&second, &|message| matches!(message, ServerMsg::ReplayStart { session_id, .. } if session_id == "t1"))?;
        let ended = position(&second, &|message| matches!(message, ServerMsg::ReplayComplete { session_id: Some(id) } if id == "t1"))?;
        let all = position(&second, &|message| matches!(message, ServerMsg::ReplayComplete { session_id: None }))?;
        must(start < ended && ended < all, || format!("replay messages are out of order: {start} {ended} {all}"))?;
        let mut logged = Vec::new();
        must(control::logs_offline(&daemon.root, "t1", &mut logged).map_err(|error| error.to_string())? > 0 && String::from_utf8_lossy(&logged).contains(&wanted), || "the log files do not hold the output".into())?;
        let daemon = daemon.restart();
        let mut third = daemon.view();
        third.attach("third");
        complete(&mut third)?;
        must(third.session("t1")?.code == Some(code as i32), || "the restarted daemon forgot the exit code".into())?;
        must(third.text("t1").contains(&wanted), || format!("a restarted daemon does not replay from the log files: {:?}", third.text("t1")))?;
        Ok(Outcome::projection(object(vec![("exitCode", number(code as i64)), ("liveOutputHasTheExit", flag(true)), ("laterViewReplaysInOrder", flag(true)), ("offlineLogHoldsTheOutput", flag(true)), ("restartedDaemonReplaysFromTheFiles", flag(true))])))
    }

    /// ♻️ A restart appends the second run to the log of the first.
    pub fn restart_into_the_log(ctx: &Context<'_>) -> Result<Outcome, String> {
        ctx.input(CHILD)?;
        let daemon = Daemon::start(ctx, "restart");
        let mut view = daemon.view();
        view.attach("v");
        view.spawn("r", child(ctx, "print", &["3"], &daemon.root));
        must(view.until(Duration::from_secs(20), |view| view.has_ended("r")), || "the task never ended".into())?;
        let first = view.session("r")?;
        {
            let target: String = "r".into();
            let session = dashboard_daemon::control::tasks(&mut view.connection, std::time::Duration::from_secs(5)).unwrap()
                .into_iter().find(|row| row.session_id == target).unwrap();
            view.send(&session.task_action(dashboard_wire::ipc::TaskAction::Restart).unwrap());
        }
        must(view.until(Duration::from_secs(20), |view| view.sessions.get("r").is_some_and(|session| session.started_ms > first.started_ms && session.status == SessionStatus::Exited)), || format!("the task did not run again: {:?}", view.errors()))?;
        must(view.session("r")?.pid != first.pid, || "the second run has the process of the first".into())?;
        must(view.until(Duration::from_secs(5), |view| view.text("r").matches("child-output-line-2").count() == 2), || format!("both runs are not in one log: {:?}", view.text("r")))?;
        Ok(Outcome::projection(object(vec![("runsAgain", flag(true)), ("newProcess", flag(true)), ("bothRunsInOneLog", flag(true))])))
    }

    /// 🪟️ A title and an alternate screen reach a view that attaches late.
    pub fn title_and_screen(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vector = vectors(ctx, "daemon")?;
        let (title, marker) = (vector.str("title"), vector.str("marker"));
        ctx.input(CHILD)?;
        let daemon = Daemon::start(ctx, "screen");
        let mut view = daemon.view();
        view.attach("v");
        view.spawn("title", child(ctx, "title", &[], &daemon.root));
        view.spawn("alt", child(ctx, "alt", &[], &daemon.root));
        must(view.until(Duration::from_secs(20), |view| view.sessions.get("title").is_some_and(|session| session.title.as_deref() == Some(title.as_str()))), || format!("title: {:?}", view.sessions.get("title")))?;
        must(view.until(Duration::from_secs(10), |view| view.text("alt").contains(&marker)), || "the full-screen marker never arrived".into())?;
        let mut late = daemon.view();
        late.attach("late");
        complete(&mut late)?;
        let text = late.text("alt");
        must(text.contains(&marker), || format!("the screen is not rebuilt for a late view: {text:?}"))?;
        let screen = text.contains("\u{1b}[?1049h");
        #[cfg(unix)]
        must(screen, || format!("a program that took the alternate screen is not replayed from the moment it did: {text:?}"))?;
        must(late.session("title")?.title.as_deref() == Some(title.as_str()), || "the late view lacks the title".into())?;
        Ok(Outcome::projection(object(vec![("lateViewHasTheTitle", flag(true)), ("screenRebuilt", flag(true)), ("replayedFromTheAlternateScreen", flag(screen))])))
    }

    /// 🤐️ A task that prints megabytes beside a view that never reads.
    pub fn stalled_view(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vector = vectors(ctx, "daemon")?;
        let (mebibytes, minimum) = (size(&vector, "burstMebibytes")?, size(&vector, "stalledMinimumBytes")?);
        let program = ctx.input(BURST)?.display().to_string();
        let daemon = Daemon::start(ctx, "stalled");
        let mut stalled = Raw::connect(&daemon.root);
        stalled.controls(Duration::from_secs(5));
        stalled.send(&ClientMsg::Hello { client_id: "raw".into(), protocol: ipc::PROTOCOL, build_id: ipc::build_id().into(), env: environment(&[]) });
        stalled.send(&ClientMsg::Attach { client_id: "stalled".into(), resume: None });
        let mut reader = daemon.view();
        reader.attach("reader");
        reader.spawn("burst", SessionCommand { cmd: "node".into(), args: vec![program, mebibytes.to_string()], cwd: daemon.root.display().to_string(), cols: 100, rows: 30, ..Default::default() });
        let done = |view: &View| view.output.get("burst").is_some_and(|bytes| String::from_utf8_lossy(&bytes[bytes.len().saturating_sub(4096)..]).contains("burst-done"));
        must(reader.until(Duration::from_secs(120), done), || format!("the reader received {} bytes", reader.output.get("burst").map_or(0, Vec::len)))?;
        let received = reader.output.get("burst").map_or(0, Vec::len);
        must(received >= mebibytes * 1024 * 1024, || format!("the reader received {received} bytes"))?;
        let (mut total, mut completed, mut moved) = (0usize, false, Instant::now());
        while !(total >= minimum && completed) && moved.elapsed() < Duration::from_secs(120) {
            let frames = stalled.read(Duration::from_secs(1));
            if !frames.is_empty() { moved = Instant::now(); }
            total += frames.iter().filter(|(kind, _)| *kind == ipc::KIND_OUTPUT).map(|(_, payload)| payload.len()).sum::<usize>();
            completed |= frames.iter().any(|(kind, payload)| *kind == ipc::KIND_CONTROL && String::from_utf8_lossy(payload).contains("replay_complete"));
            must(!stalled.ended, || "a stalled view was disconnected".into())?;
        }
        must(total >= minimum && completed, || format!("the stalled view got {total} bytes when it read again"))?;
        Ok(Outcome::projection(object(vec![("readerReceivedEverything", flag(true)), ("stalledViewStaysConnected", flag(true)), ("stalledViewReceivesWhatItCanReadWhenItReads", flag(true))])))
    }

    /// 📚️ More sessions than a page holds are listed to a fresh view beside a stalled one.
    pub fn many_sessions(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vector = vectors(ctx, "daemon")?;
        let (retained, pages, older) = (size(&vector, "retained")?, size(&vector, "pages")?, size(&vector, "olderSessions")?);
        let (attached, subscribed) = (vector.str("attached"), vector.str("subscribed"));
        must(retained == journal::RETAINED_SESSIONS && pages == retained / clients::PAGE_SESSIONS, || "the vectors disagree with the journal limit and the page size".into())?;
        let mut daemon = Daemon::start(ctx, "many");
        daemon.stop();
        {
            let (mut written, _) = journal::Journal::open(&daemon.root).map_err(|error| error.to_string())?;
            for index in 0..older as u64 {
                let session = SessionInfo { session_id: format!("old-{index:03}"), command: SessionCommand { cmd: "x".into(), args: vec!["a".repeat(200)], cols: 80, rows: 24, ..Default::default() }, status: SessionStatus::Exited, code: Some(0), started_ms: 1000 + index, ended_ms: Some(2000 + index), ..Default::default() };
                written.append(&ServerMsg::SessionChanged { session: Box::new(session) }).map_err(|error| error.to_string())?;
            }
        }
        let daemon = daemon.restart();
        let mut stalled = Raw::connect(&daemon.root);
        stalled.controls(Duration::from_secs(5));
        stalled.send(&ClientMsg::Hello { client_id: "raw".into(), protocol: ipc::PROTOCOL, build_id: ipc::build_id().into(), env: environment(&[]) });
        stalled.send(&ClientMsg::Attach { client_id: "stalled".into(), resume: None });
        let mut fresh = daemon.view();
        let listed = control::tasks(&mut fresh.connection, Duration::from_secs(10)).map_err(|error| error.to_string())?;
        must(listed.len() == retained && listed.windows(2).all(|pair| pair[0].started_ms <= pair[1].started_ms), || format!("{} sessions are listed", listed.len()))?;
        fresh.send(&ClientMsg::Attach { client_id: "dashboard".into(), resume: Some(vec![attached.clone()]) });
        complete(&mut fresh)?;
        let seen = fresh.control.iter().filter(|message| matches!(message, ServerMsg::Sessions { .. })).count();
        must(seen >= pages && fresh.sessions.len() == retained, || format!("{seen} pages, {} sessions", fresh.sessions.len()))?;
        must(fresh.output.keys().map(String::as_str).collect::<Vec<_>>() == [attached.as_str()], || format!("replayed {:?}", fresh.output.keys()))?;
        let epochs = fresh.control.iter().filter(|message| matches!(message, ServerMsg::LaunchEpoch { .. })).count();
        fresh.send(&ClientMsg::Subscribe { session_id: subscribed.clone() });
        must(fresh.until(Duration::from_secs(5), |view| view.output.contains_key(&subscribed)), || "the subscribed session is not replayed".into())?;
        must(fresh.output.keys().map(String::as_str).collect::<Vec<_>>() == [subscribed.as_str(), attached.as_str()], || format!("replayed {:?}", fresh.output.keys()))?;
        must(fresh.control.iter().filter(|message| matches!(message, ServerMsg::LaunchEpoch { .. })).count() == epochs, || "a subscription announced a new launch epoch".into())?;
        must(!stalled.ended, || "the stalled view was disconnected".into())?;
        Ok(Outcome::projection(object(vec![("listed", number(listed.len() as i64)), ("inStartOrder", flag(true)), ("pagesAtLeast", number(pages as i64)), ("sessionsAfterThePages", number(fresh.sessions.len() as i64)), ("replayedOnlyTheNamedSession", flag(true)), ("subscriptionAddsOneReplay", flag(true)), ("stalledViewStaysConnected", flag(true))])))
    }
}

/// 🧭️ Registration entry point the generated host calls; the expected bytes are committed vectors.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("a-replay-starts-at-a-line-and-ends-at-the-present", subject::at_a_line)
        .subject("a-replay-restores-the-terminal-modes", subject::terminal_modes)
        .subject("a-replay-restores-the-input-modes-the-child-is-in", subject::input_modes)
        .subject("a-full-screen-program-is-rebuilt-from-its-first-frame", subject::full_screen)
        .subject("a-replay-never-starts-inside-a-line-whatever-was-printed", subject::property)
        .subject("output-beyond-the-ring-is-served-from-the-log-files", subject::beyond_the_ring)
        .subject("the-oldest-log-segments-are-retired", subject::retired_segments)
        .subject("a-second-run-starts-from-clean-terminal-modes", subject::second_run)
        .subject("log-files-of-forgotten-sessions-are-swept", subject::sweep)
        .subject("a-task-replays-its-output-after-it-exited-and-after-a-restart", subject::exited_task)
        .subject("a-restart-runs-the-task-again-into-the-same-log", subject::restart_into_the_log)
        .subject("a-child-title-and-a-full-screen-program-reach-every-view", subject::title_and_screen)
        .subject("a-view-that-does-not-read-is-never-disconnected", subject::stalled_view)
        .subject("many-retained-sessions-are-listed-to-a-fresh-view-in-pages", subject::many_sessions);
    built
}
