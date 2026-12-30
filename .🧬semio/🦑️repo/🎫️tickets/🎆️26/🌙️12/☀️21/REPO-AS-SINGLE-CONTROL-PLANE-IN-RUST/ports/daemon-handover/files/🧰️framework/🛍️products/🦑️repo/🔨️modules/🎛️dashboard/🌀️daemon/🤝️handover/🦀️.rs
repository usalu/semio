//! 🤝️ What a newer client asks an older daemon: are you idle, and will you make way? Question and answer travel in a frame kind of their own with two small JSON shapes that no protocol revision changes, so every later daemon understands them; a daemon that does not know them answers with an error and nothing changes. A daemon yields only to a newer client, with no running task and no other attached view.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/🌀️daemon/🔣️.json

use super::ipc;
use super::transport::{Poller, Stream, Token};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

const ANSWER: Duration = Duration::from_secs(2);

/// ❓️ The protocol of the client that asks the daemon to make way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question { pub protocol: u32 }

/// 💡️ What the daemon still holds, and whether it ends now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer { pub tasks: u32, pub views: u32, pub yielding: bool }

/// 🧭️ What the asking client does next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step { Keep, Wait, Replace }

/// 🔁️ What became of an older daemon, as a connection reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handover {
    Replaced { protocol: u32 },
    Waiting { tasks: u32, views: u32 },
}

/// ⚖️ The daemon's decision.
pub fn answer(own: u32, asker: u32, tasks: u32, views: u32) -> Answer { Answer { tasks, views, yielding: asker > own && tasks == 0 && views == 0 } }

/// 👣️ The client's decision; `serving` says whether a daemon that gave no answer still accepts connections.
pub fn step(answer: Option<Answer>, serving: bool) -> Step {
    match answer {
        Some(answer) if answer.yielding => Step::Replace,
        Some(_) => Step::Wait,
        None if serving => Step::Keep,
        None => Step::Replace,
    }
}

/// 📨️ Asks the daemon of `root` to make way for a client of `protocol`; `None` when it gives no answer.
pub fn ask(root: &std::path::Path, protocol: u32) -> Option<Answer> {
    let mut stream = Stream::connect(root).ok()?;
    let mut poller = Poller::new().ok()?;
    poller.waker().watch_stream(&stream);
    let question = ipc::frame(ipc::KIND_HANDOVER, &serde_json::to_vec(&Question { protocol }).ok()?).ok()?;
    let mut buffer = ipc::FrameBuffer::default();
    let mut page = [0u8; 4096];
    let mut sent = 0;
    let deadline = Instant::now() + ANSWER;
    while Instant::now() < deadline {
        if sent < question.len() { sent += stream.try_write(&question[sent..]).ok()?; }
        while let Some((kind, payload)) = buffer.next_frame().ok()? {
            if kind == ipc::KIND_HANDOVER { return serde_json::from_slice(payload).ok(); }
            if kind == ipc::KIND_CONTROL && serde_json::from_slice::<serde_json::Value>(payload).ok()?["type"] == "error" { return None; }
        }
        match stream.try_read(&mut page).ok()? {
            Some(0) => return None,
            Some(count) => buffer.extend(&page[..count]),
            None => {
                poller.begin();
                poller.stream(Token::Client(0), &stream, true, sent < question.len());
                poller.wait(Duration::from_millis(20)).ok()?;
            }
        }
    }
    None
}
