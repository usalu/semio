//! 👀️ The self-check of the publish path: the replica compares the file of every path it was asked to publish and did not (a hold, a retry, a queued apply, a blocked publish) with the winner of its manifest, and a file that differs from the winner and was written after it, but stays unpublished for the bound of the policy, becomes one line of the log that the blocker reporter turns into a fleet blocker (g1-server 2026-12-18, `nx@23.2.0.patch`: the fix waited 36 hours while the fleet kept the malformed version, and nothing named it).
//! @see ../../🎣️tiers/🧬️schema/🔣️.json `UnpublishedEditPolicy`
//! @see ../../📣️unpublished-report/🧬️schema/🔣️.json

use std::collections::HashMap;

/// 👀️ The paths that wait: `(first seen waiting, file stamp)` per path, and the digest and time of the last line logged per path.
#[derive(Default)]
pub struct Watch { #[doc(hidden)] pub waiting: HashMap<String, (u64, u64)>, #[doc(hidden)] pub logged: HashMap<String, (String, u64)> }

impl Watch {
    /// 🔢️ How many paths wait for their publication.
    pub fn waiting(&self) -> usize { self.waiting.len() }
}

