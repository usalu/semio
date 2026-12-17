//! 🧿️ Companion tests of the scheduler: the lifecycle tick, the event store, the lock queue and the native status.
//!
//! 🧭️ The tests are mounted unchanged from the production tree and reach the repo CLI through its explicit test seam only.
#![cfg(test)]

#[path = "../.."]
mod tick {
    use semio_framework_repo_scheduler_command::seam::tick::{apply, due, Owner};
    use semio_framework_repo_scheduler_command::seam::{number, policy, store, text};
    use semio_framework_warden_pause as warden_pause;
    use serde_json::{json, Value};
    use std::collections::BTreeSet;

    #[path = "🧪️tests/⏱️tick/🦀️.rs"]
    mod pause_tests;
}

#[path = "../.."]
mod store {
    use semio_framework_repo_scheduler_command::seam::policy;
    use semio_framework_repo_scheduler_command::seam::store::apply;
    use serde_json::{json, Value};

    #[path = "🧪️tests/💾️store/🦀️.rs"]
    mod pause_tests;
}

#[path = "../.."]
mod queue {
    use semio_framework_repo_scheduler_command::seam::queue::{decide, now_ms, own_start, owner_alive, plan_queue, queued_ticket_owners, ticket_owner, Entry, Holder};
    use semio_framework_repo_scheduler_command::seam::tick::Owner;
    use semio_framework_repo_scheduler_command::seam::{number, policy, snapshot, store_protocol};
    use semio_framework_warden_pause as warden_pause;
    use serde_json::{json, Value};
    use std::{fs, process::Command};

    #[path = "🧪️tests/🚦️queue/🦀️.rs"]
    mod tests;
}

#[path = "../.."]
mod status {
    use semio_framework_repo_scheduler_command::seam::{number, policy, snapshot, store, store_protocol};
    use semio_framework_repo_scheduler_command::seam::tick::{expire, Owner};
    use serde_json::Value;

    #[path = "🧪️tests/⌨️command/🦀️.rs"]
    mod tests;
}

#[path = "../.."]
mod ticket {
    #[path = "🎟️ticket/🧪️tests/physical.rs"]
    mod physical;
}

#[path = "../.."]
mod position {
    use semio_framework_repo_scheduler_command::seam::snapshot::ticket_position;
    use serde_json::Value;

    #[path = "🧪️tests/📍️queue-position/🦀️.rs"]
    mod tests;
}
