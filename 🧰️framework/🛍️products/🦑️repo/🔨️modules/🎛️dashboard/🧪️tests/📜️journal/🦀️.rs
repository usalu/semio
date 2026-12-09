//! 📜️ Subject adapter of the dashboard journal case: the daemon wire crate writes, projects, compacts and
//! interrupts the session journal of a workspace materialised in the case work directory.
//!
//! @see ./🥒️.feature
//! @see ./🐍️.py
//! @see ../../🌀️daemon/📜️journal/🦀️.rs

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_framework_repo_dashboard_wire::ipc::{self, ServerMsg, SessionCommand, SessionInfo, SessionStatus};
    use semio_framework_repo_dashboard_wire::journal;
    use semio_repo_test_host::{Context, Json, Outcome};
    use std::io::Write;
    use std::path::{Path, PathBuf};

    const VECTORS: &str = "shared://📜️journal/🔣️.json";

    /// 🔠️ An owned JSON object from named members.
    fn object(members: Vec<(&str, Json)>) -> Json {
        Json::Object(members.into_iter().map(|(name, value)| (name.to_string(), value)).collect())
    }

    /// 🔢️ A numeric member of a vector, absent as `None`.
    fn number(vector: &Json, key: &str) -> Option<u64> {
        match vector.get(key) {
            Some(Json::Number(value)) => Some(*value as u64),
            _ => None,
        }
    }

    /// 🚦️ The lifecycle status a vector names.
    fn status(name: &str) -> Result<SessionStatus, String> {
        Ok(match name {
            "pending" => SessionStatus::Pending,
            "running" => SessionStatus::Running,
            "stopping" => SessionStatus::Stopping,
            "exited" => SessionStatus::Exited,
            "failed" => SessionStatus::Failed,
            "interrupted" => SessionStatus::Interrupted,
            "timed_out" => SessionStatus::TimedOut,
            other => return Err(format!("unknown session status {other}")),
        })
    }

    /// 🏷️ The vector spelling of a status.
    fn spelling(status: SessionStatus) -> &'static str {
        match status {
            SessionStatus::Pending => "pending",
            SessionStatus::Running => "running",
            SessionStatus::Stopping => "stopping",
            SessionStatus::Exited => "exited",
            SessionStatus::Failed => "failed",
            SessionStatus::Interrupted => "interrupted",
            SessionStatus::TimedOut => "timed_out",
        }
    }

    /// 📋️ One session as the vectors describe it.
    fn session(id: &str, status: SessionStatus, started_ms: u64, pid: Option<u32>, code: Option<i32>, ended_ms: Option<u64>) -> SessionInfo {
        SessionInfo { session_id: id.into(), command: SessionCommand { cmd: "x".into(), cols: 80, rows: 24, ..Default::default() }, status, started_ms, pid, code, ended_ms, ..Default::default() }
    }

    /// 🧬️ The session changes one vector event expands to.
    fn expand(event: &Json) -> Result<Vec<ServerMsg>, String> {
        let id = event.str("id");
        let changed = |info: SessionInfo| ServerMsg::SessionChanged { session: Box::new(info) };
        match event.str("kind").as_str() {
            "series" => {
                let statuses: Vec<String> = event.array("statuses").iter().map(|name| if let Json::String(text) = name { text.clone() } else { String::new() }).collect();
                let count = number(event, "count").ok_or("a series carries no count")?;
                let mut messages = Vec::new();
                for index in 0..count {
                    messages.push(changed(session(&id, status(&statuses[index as usize % statuses.len()])?, index + 1, None, None, None)));
                }
                Ok(messages)
            }
            "ended-series" => {
                let count = number(event, "count").ok_or("a series carries no count")?;
                let (started, ended) = (number(event, "startedMsFrom").ok_or("no start")?, number(event, "endedMsFrom").ok_or("no end")?);
                let prefix = event.str("idPrefix");
                Ok((0..count).map(|index| changed(session(&format!("{prefix}{index:03}"), SessionStatus::Exited, started + (count - 1 - index), None, None, Some(ended + index)))).collect())
            }
            "changed" => Ok(vec![changed(session(&id, status(&event.str("status"))?, number(event, "startedMs").unwrap_or(0), number(event, "pid").map(|pid| pid as u32), number(event, "code").map(|code| code as i32), number(event, "endedMs")))]),
            "removed" => Ok(vec![ServerMsg::SessionRemoved { session_id: id }]),
            other => Err(format!("unknown journal event kind {other}")),
        }
    }

    /// 📂️ A fresh workspace directory under the case work directory.
    fn workspace(ctx: &Context<'_>, name: &str) -> Result<PathBuf, String> {
        let root = ctx.work_dir.join(name);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).map_err(|error| error.to_string())?;
        Ok(root)
    }

    /// ✍️ Writes every event of a vector through the journal's own appender.
    fn record(root: &Path, events: &[Json]) -> Result<(), String> {
        let (mut journal, _) = journal::Journal::open(root).map_err(|error| error.to_string())?;
        for event in events {
            for message in expand(event)? {
                journal.append(&message).map_err(|error| error.to_string())?;
            }
        }
        Ok(())
    }

    /// 🪞️ A session as the projection states it.
    fn project(info: &SessionInfo) -> Json {
        let optional = |value: Option<u64>| value.map_or(Json::Null, |number| Json::Number(number as f64));
        object(vec![
            ("id", Json::String(info.session_id.clone())),
            ("status", Json::String(spelling(info.status).into())),
            ("startedMs", Json::Number(info.started_ms as f64)),
            ("endedMs", optional(info.ended_ms)),
            ("pid", optional(info.pid.map(u64::from))),
            ("code", info.code.map_or(Json::Null, |code| Json::Number(f64::from(code)))),
        ])
    }

    /// 📏️ The lines the journal file holds, a torn last line included.
    fn lines(root: &Path) -> Result<f64, String> {
        Ok(std::fs::read_to_string(ipc::event_log_path(root)).map_err(|error| error.to_string())?.lines().count() as f64)
    }

    /// 🧮️ Opening a journal of many changes, a removal and a torn line restores the last state only and compacts.
    pub fn projection(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vector = ctx.input_json(VECTORS)?;
        let vector = vector.get("projection").ok_or("no projection vector")?;
        let root = workspace(ctx, "projection")?;
        record(&root, &vector.array("events"))?;
        let mut torn = std::fs::OpenOptions::new().append(true).open(ipc::event_log_path(&root)).map_err(|error| error.to_string())?;
        torn.write_all(vector.str("torn").as_bytes()).map_err(|error| error.to_string())?;
        drop(torn);
        let before = lines(&root)?;
        let (_, restored) = journal::Journal::open(&root).map_err(|error| error.to_string())?;
        Ok(Outcome::projection(object(vec![("linesBefore", Json::Number(before)), ("restored", Json::Array(restored.iter().map(project).collect())), ("linesAfter", Json::Number(lines(&root)?))])))
    }

    /// 🗄️ More ended sessions than the journal retains: the ones that ended first leave.
    pub fn retention(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vector = ctx.input_json(VECTORS)?;
        let vector = vector.get("retention").ok_or("no retention vector")?;
        let root = workspace(ctx, "retention")?;
        record(&root, &vector.array("events"))?;
        let (_, restored) = journal::Journal::open(&root).map_err(|error| error.to_string())?;
        let ended: Vec<u64> = restored.iter().filter_map(|info| info.ended_ms).collect();
        Ok(Outcome::projection(object(vec![
            ("limit", Json::Number(journal::RETAINED_SESSIONS as f64)),
            ("count", Json::Number(restored.len() as f64)),
            ("oldestEndedMs", Json::Number(ended.iter().copied().min().unwrap_or(0) as f64)),
            ("newestEndedMs", Json::Number(ended.iter().copied().max().unwrap_or(0) as f64)),
            ("ids", Json::Array(restored.iter().map(|info| Json::String(info.session_id.clone())).collect())),
        ])))
    }

    /// ⛔️ What a journal with live sessions shows without a daemon and what a starting daemon makes of it.
    pub fn interruption(ctx: &Context<'_>) -> Result<Outcome, String> {
        let vector = ctx.input_json(VECTORS)?;
        let vector = vector.get("interruption").ok_or("no interruption vector")?;
        let root = workspace(ctx, "interruption")?;
        record(&root, &vector.array("events"))?;
        let offline = journal::offline(&root);
        let (_, mut started) = journal::Journal::open(&root).map_err(|error| error.to_string())?;
        let at = number(vector, "daemonStartedMs").ok_or("no daemon start")?;
        for info in started.iter_mut().filter(|info| info.status.live()) {
            journal::interrupt(info, Some(at));
        }
        Ok(Outcome::projection(object(vec![("offline", Json::Array(offline.iter().map(project).collect())), ("daemon", Json::Array(started.iter().map(project).collect()))])))
    }
}

/// 🧭️ Registration entry point the generated host calls; the reference is the Python adapter.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("the-journal-projects-sessions-survives-a-torn-line-and-compacts", subject::projection)
        .subject("the-journal-retains-a-bounded-number-of-sessions", subject::retention)
        .subject("sessions-alive-without-a-daemon-come-back-interrupted", subject::interruption);
    built
}
