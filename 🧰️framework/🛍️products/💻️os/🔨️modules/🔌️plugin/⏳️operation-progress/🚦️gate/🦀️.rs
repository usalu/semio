//! 🚦️ When a running operation's progress is worth a repaint, and which operation Escape cancels; twin of `🟦️.ts`.

/// ⏳️ An operation younger than this renders nothing, so work that ends at once never flickers.
pub const SHOW_AFTER_US: u64 = 150_000;
/// 🖼️ The least time between two progress repaints of one operation.
pub const INTERVAL_US: u64 = 100_000;
/// 🤫️ After this long without an announcement, a running operation is announced again.
pub const LONG_PAUSE_US: u64 = 10_000_000;

/// 📢️ What a screen reader is told, politely.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Announcement { Started, Running, Finished, Cancelled, Failed }

/// 🗣️ The sentence of one announcement; `german` picks the language, neither is a default of the caller.
pub fn announcement_text(german: bool, said: Announcement, label: &str) -> String {
    let words = match said {
        Announcement::Started => if german { "gestartet" } else { "started" },
        Announcement::Running => if german { "läuft noch" } else { "still running" },
        Announcement::Finished => if german { "fertig" } else { "finished" },
        Announcement::Cancelled => if german { "abgebrochen" } else { "cancelled" },
        Announcement::Failed => if german { "fehlgeschlagen" } else { "failed" },
    };
    format!("{label}: {words}")
}

/// 🧾️ What a progress display shows; equal values are never painted twice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown<'a> {
    pub done: u64,
    pub total: Option<u64>,
    pub stage: &'a str,
    pub cancelling: bool,
}

fn digest(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3))
}

impl Shown<'_> {
    fn painted(&self) -> (u64, u64, bool) {
        let done = self.total.filter(|&total| total > 0).map_or(self.done, |total| self.done.min(total).saturating_mul(100) / total);
        (done, digest(self.stage), self.cancelling)
    }
}

/// 🚦️ The repaint decisions of one operation; holds no allocation, so it retires with its owner.
#[derive(Clone, Copy, Debug, Default)]
pub struct ProgressGate {
    started_us: Option<u64>,
    last: Option<(u64, (u64, u64, bool))>,
    preview: Option<(u64, u64)>,
}

impl ProgressGate {
    /// 📨️ Takes the newest state at `now_us`; `true` asks for one repaint.
    pub fn offer(&mut self, now_us: u64, shown: Shown<'_>) -> bool {
        let started = *self.started_us.get_or_insert(now_us);
        if now_us.saturating_sub(started) < SHOW_AFTER_US { return false; }
        let painted = shown.painted();
        if let Some((at, last)) = self.last {
            let urgent = painted.2 && !last.2;
            if last == painted || (!urgent && now_us.saturating_sub(at) < INTERVAL_US) { return false; }
        }
        self.last = Some((now_us, painted));
        true
    }

    /// 🫧️ Takes the number of the newest preview geometry; the first is painted at once, without the grace period.
    pub fn offer_preview(&mut self, now_us: u64, sequence: u64) -> bool {
        if self.preview.is_some_and(|(at, last)| last == sequence || now_us.saturating_sub(at) < INTERVAL_US) { return false; }
        self.preview = Some((now_us, sequence));
        true
    }

    /// 👁️ Whether the progress display was ever painted.
    pub fn visible(&self) -> bool {
        self.last.is_some()
    }

    /// 🖌️ Whether progress or preview was painted: then the end needs one repaint.
    pub fn painted(&self) -> bool {
        self.visible() || self.preview.is_some()
    }
}

#[derive(Debug)]
struct Tracked {
    label: String,
    cancelling: bool,
    spoken_us: u64,
}

/// 📣️ Turns the shown operations and their completions into announcements: the start, again after a long pause, and the end.
#[derive(Debug, Default)]
pub struct Announcer {
    tracked: std::collections::BTreeMap<u64, Tracked>,
}

impl Announcer {
    /// 👁️ A display of operation `id` is there; also called by a timer while it stays.
    pub fn seen(&mut self, now_us: u64, id: u64, label: &str, cancelling: bool) -> Option<(Announcement, String)> {
        let Some(tracked) = self.tracked.get_mut(&id) else {
            self.tracked.insert(id, Tracked { label: label.to_string(), cancelling, spoken_us: now_us });
            return Some((Announcement::Started, label.to_string()));
        };
        tracked.cancelling = cancelling;
        if now_us.saturating_sub(tracked.spoken_us) < LONG_PAUSE_US { return None; }
        tracked.spoken_us = now_us;
        Some((Announcement::Running, tracked.label.clone()))
    }

    /// 🫥️ The display went away: a cancelled operation is said at once, any other waits for its completion.
    pub fn gone(&mut self, id: u64) -> Option<(Announcement, String)> {
        if !self.tracked.get(&id)?.cancelling { return None; }
        self.tracked.remove(&id).map(|tracked| (Announcement::Cancelled, tracked.label))
    }

    /// 🔚️ The operation completed; one that was never shown says nothing.
    pub fn completed(&mut self, id: u64, failed: bool) -> Option<(Announcement, String)> {
        let tracked = self.tracked.remove(&id)?;
        let said = if tracked.cancelling { Announcement::Cancelled } else if failed { Announcement::Failed } else { Announcement::Finished };
        Some((said, tracked.label))
    }
}

/// ⌨️ What holds the keyboard when Escape is pressed.
#[derive(Clone, Copy, Debug, Default)]
pub struct EscapeState {
    pub control: bool,
    pub job: bool,
    pub preview: bool,
}

/// 🪜️ Who takes one press of Escape; only that one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EscapeStep { Control, Job, Tool }

/// ⎋️ A focused field, menu or dialog first, then a job or its preview, then the tool.
pub fn escape_step(state: EscapeState) -> EscapeStep {
    if state.control { EscapeStep::Control } else if state.job || state.preview { EscapeStep::Job } else { EscapeStep::Tool }
}

/// ⎋️ One live operation as Escape sees it.
#[derive(Clone, Debug)]
pub struct Target {
    pub operation_id: u64,
    pub window: Option<String>,
    pub visible: bool,
    pub cancelling: bool,
}

/// 🎯️ The newest visible operation of `window` that is not already being cancelled.
pub fn escape_target(targets: &[Target], window: Option<&str>) -> Option<u64> {
    let window = window?;
    targets.iter().filter(|target| target.visible && !target.cancelling && target.window.as_deref() == Some(window)).map(|target| target.operation_id).max()
}

/// ✂️ Whether the person may cancel an operation: it then is a row with a Cancel button and a target of Escape, both or neither. Released gestures and typed values waiting to be published are not.
pub fn cancellable(input_only: bool, shown: bool) -> bool {
    shown && !input_only
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
