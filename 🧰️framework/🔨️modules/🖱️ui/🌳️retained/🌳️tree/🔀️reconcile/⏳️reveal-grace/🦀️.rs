//! ⏳️ Reveal grace: the hold-back clock of the document reconcile. A record whose key the host names is kept out of the arena until it has been present for the grace period, so work that ends inside it never paints. See [`super`].

/// ⏳️ One held-back key: not yet revealed, stamped with the host clock on its first clock step.
#[derive(Clone, Debug, PartialEq)]
struct RevealEntry {
    key: String,
    stamped_us: Option<u64>,
    revealed: bool,
    seen: bool,
}

/// ⏳️ The reveal grace a reconcile cursor consults while it plans: which keys are graced, for how long, and which of them the clock has already released.
///
/// ⏱️ Time enters only through [`Self::advance`], the host monotonic seconds the window clock already carries, counted in whole microseconds so a period never drifts. A key is stamped by the first clock step after its first plan and released by the step at or after `stamp + delay`; [`Self::next_deadline`] names that instant, so the host sleeps until it instead of polling. A changed period re-times every key still waiting from the next clock step, as React's effect restarts its timer.
#[derive(Clone, Debug, Default)]
pub struct UiRevealGrace {
    delay_us: u64,
    graced: Option<fn(&str) -> bool>,
    entries: Vec<RevealEntry>,
    reconcile_owed: bool,
}

fn microseconds(seconds: f64) -> u64 {
    (seconds * 1_000_000.0).round().max(0.0) as u64
}

impl UiRevealGrace {
    /// 🔧️ Installs the grace: `graced` names the held-back keys, `delay_ms` how long they wait (`0` disables the grace). `true` when waiting keys were released and the arena owes a reconcile.
    pub fn configure(&mut self, delay_ms: u32, graced: fn(&str) -> bool) -> bool {
        self.graced = Some(graced);
        let delay_us = u64::from(delay_ms) * 1_000;
        if self.delay_us == delay_us {
            return false;
        }
        self.delay_us = delay_us;
        let waiting = self.entries.iter().any(|entry| !entry.revealed);
        if delay_us == 0 {
            self.entries.iter_mut().for_each(|entry| entry.revealed = true);
            self.reconcile_owed |= waiting;
            return waiting;
        }
        self.entries.iter_mut().filter(|entry| !entry.revealed).for_each(|entry| entry.stamped_us = None);
        false
    }

    /// 🔧️ The grace period in milliseconds, `0` while disabled.
    pub fn delay_ms(&self) -> u32 {
        (self.delay_us / 1_000) as u32
    }

    /// 🧭️ A pass starts: every entry is unseen until the plan meets its key again.
    pub fn begin_pass(&mut self) {
        self.entries.iter_mut().for_each(|entry| entry.seen = false);
    }

    /// 🧭️ A pass ends: keys the document no longer carries are forgotten, so a finished operation leaves nothing behind.
    pub fn end_pass(&mut self) {
        self.entries.retain(|entry| entry.seen);
    }

    /// 🙈️ Whether the plan must skip `key`'s record (and its subtree) this pass. A key the arena already shows is never hidden again.
    pub fn holds(&mut self, key: &str, mounted: bool) -> bool {
        let Some(graced) = self.graced.filter(|_| self.delay_us > 0) else { return false };
        if let Some(entry) = self.entries.iter_mut().find(|entry| entry.key == key) {
            entry.seen = true;
            return !entry.revealed;
        }
        if !graced(key) {
            return false;
        }
        self.entries.push(RevealEntry { key: key.to_owned(), stamped_us: None, revealed: mounted, seen: true });
        !mounted
    }

    /// ⏱️ Feeds one host clock step: stamps newly planned keys, releases the keys whose period elapsed. `true` while the arena owes a reconcile.
    pub fn advance(&mut self, seconds: f64) -> bool {
        if !seconds.is_finite() {
            return self.reconcile_owed;
        }
        let now_us = microseconds(seconds);
        let delay_us = self.delay_us;
        for entry in self.entries.iter_mut().filter(|entry| !entry.revealed) {
            let stamped_us = *entry.stamped_us.get_or_insert(now_us);
            if now_us >= stamped_us.saturating_add(delay_us) {
                entry.revealed = true;
                self.reconcile_owed = true;
            }
        }
        self.reconcile_owed
    }

    /// ✅️ The owed reconcile was admitted.
    pub fn settle(&mut self) {
        self.reconcile_owed = false;
    }

    /// ⏰️ The earliest instant the clock must be stepped again: at once for an unstamped key or an owed reconcile, else the earliest release.
    pub fn next_deadline(&self) -> Option<f64> {
        let waiting = self.entries.iter().filter(|entry| !entry.revealed).map(|entry| entry.stamped_us.map_or(0, |stamped_us| stamped_us.saturating_add(self.delay_us)));
        let earliest = waiting.chain(self.reconcile_owed.then_some(0)).min();
        earliest.map(|due_us| due_us as f64 / 1_000_000.0)
    }
}
