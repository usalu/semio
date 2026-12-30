"""🛟️ Step 1: what the Go coordinator alone has and a request can reach today (bounded waits), without the claims that nothing records; after `faults.py` and the ports of its tests.

Usage / Aufruf: python3 -B coordinator.py [--check | --apply | --overlay DIR]"""
from patch import MODULES, Patch

patch = Patch()
C = MODULES + "🖥️server/🎛️coordinator/"

encoding = C + "🔢️event-encoding/🦀️.rs"
patch.edit(encoding, "    pub max_log_bytes: u64,\n", """    pub max_log_bytes: u64,
    /// ⏳️ How long one operation waits for the store lock before the store is unavailable.
    pub lock_wait: Duration,
""")
patch.edit(encoding, "            max_log_bytes: 1 << 30,\n", """            max_log_bytes: 1 << 30,
            lock_wait: Duration::from_secs(15),
""")

append = C + "🔐️store-append/🦀️.rs"
patch.edit(append, """        let mut held = holders.lock().expect("locks");
        while !held.insert(absolute.clone()) {
            held = condition.wait(held).expect("locks");
        }
        drop(held);""", """        let started = std::time::Instant::now();
        let mut held = holders.lock().expect("locks");
        while !held.insert(absolute.clone()) {
            let Some(left) = self.limits.lock_wait.checked_sub(started.elapsed()).filter(|left| !left.is_zero()) else {
                return Err(lock_wait_elapsed());
            };
            held = condition.wait_timeout(held, left).expect("locks").0;
        }
        drop(held);""")
patch.edit(append, """                    std::thread::sleep(Duration::from_millis(2));
                }""", """                    if started.elapsed() >= self.limits.lock_wait {
                        let (holders, condition) = process_locks();
                        holders.lock().expect("locks").remove(&absolute);
                        condition.notify_all();
                        return Err(lock_wait_elapsed());
                    }
                    std::thread::sleep(Duration::from_millis(2));
                }""")
patch.edit(append, "//#region 🗄️EventStore\n", """/// ⌛️ The append lock stayed taken for the whole wait limit.
fn lock_wait_elapsed() -> StoreError {
    let voice = semio_framework_repo_outcome::Voice::of_process(&std::env::args().collect::<Vec<_>>());
    StoreError::Unavailable(voice.say("the lock of the event store stayed taken beyond the wait limit", "Die Sperre des Ereignisspeichers blieb länger belegt als die Wartezeit erlaubt"))
}

//#region 🗄️EventStore
""")

config = C + "⏱️config/🦀️.rs"
patch.edit(config, "    pub request_body_limit: u64,\n}", """    pub request_body_limit: u64,
    /// ⏳️ How long one read from or write to a client may take.
    pub request_deadline: Duration,
}""")
patch.edit(config, """            request_body_limit: 10 * 1024 * 1024,
        }
    }
}""", """            request_body_limit: 10 * 1024 * 1024,
            request_deadline: Duration::from_secs(15),
        }
    }
}""")
patch.edit(config, """                .unwrap_or(10 * 1024 * 1024),
""", """                .unwrap_or(10 * 1024 * 1024),
            ..Self::default()
""")
patch.edit(config, "//#region ⏱️Config\n", "use std::time::Duration;\n\n//#region ⏱️Config\n")
patch.edit(C + "🧵️service-loop/🦀️.rs", """    let response = match read_request(&mut stream, server.config.request_body_limit) {""", """    let _ = stream.set_read_timeout(Some(server.config.request_deadline));
    let _ = stream.set_write_timeout(Some(server.config.request_deadline));
    let response = match read_request(&mut stream, server.config.request_body_limit) {""")

root = C + "🦀️.rs"
modules = "".join(f'\n\n#[cfg(test)]\n#[path = "./🧪️tests/{folder}/🦀️.rs"]\nmod {module};' for folder, module in (
    ("📏️bounds", "bounds_tests"),
    ("🗄️event-store", "event_store_tests"),
    ("🛟️recovery", "recovery_tests"),
    ("🧠️repository-projection", "repository_projection_tests"),
    ("📨️owner-contract", "owner_contract_tests"),
    ("🔮️shared-case-oracle", "shared_case_oracle_tests"),
))
patch.edit(root, "mod tests;", "mod tests;" + modules)
for name, pattern in (
    ("🧠️projection/🦀️.rs", r"            EVENT_SCOPES_RECORDED => \{.*?(?=            EVENT_CLAIM_RECORDED)"),
    ("🧠️projection/🦀️.rs", r"    pub scopes: [^\n]*\n"),
    ("✍️repository-records/🦀️.rs", r"    /// 📖️ Records the scopes of one file\..*?(?=    /// )"),
    ("🔭️repository-projections/🦀️.rs", r"    /// [^\n]*\n    pub fn project_scopes_by_file.*?\n    }\n\n?"),
    ("📡️event-routes/🦀️.rs", r"    pub\(super\) fn scopes\(.*?\n    }\n\n"),
    ("🧾️projection-records/🦀️.rs", r"^pub\(super\) const EVENT_SCOPES_RECORDED[^\n]*\n"),
    ("✍️repository-records/🦀️.rs", r"    /// 🗡️ Records one ticket's claim on one scope\..*?(?=    /// 🧑️ Records that a contributor)"),
    ("🔭️repository-projections/🦀️.rs", r"    /// 🗡️ Every scope one ticket has claimed.*?(?=    /// ⚠️ Every warning)"),
    ("🔭️repository-projections/🦀️.rs", r"    /// 💥️ Every scope claimed by more than one.*?(?=    /// 🧑️ Every contributor working)"),
    ("🧠️projection/🦀️.rs", r"            EVENT_CLAIM_RECORDED => \{.*?(?=            EVENT_WARNINGS_RECORDED)"),
    ("🧠️projection/🦀️.rs", r"    pub claims: [^\n]*\n"),
    ("🎫️ticket-routes/🦀️.rs", r'        if let Some\(ticket_id\) = rest\.strip_suffix\("/claims"\) \{.*?\n        \}\n'),
):
    patch.cut(C + name, pattern)
server = C + "🌐️http-server-core/🦀️.rs"
for route in ("/diff/ingest", "/repo/reindex", "/repo/index-file", "/scopes"):
    patch.cut(server, rf'^            "{route}" => [^\n]*\n')
patch.edit(C + "🦀️.rs", '#[path = "📥️diff-ingest/🦀️.rs"]\nmod diff_ingest;\npub use diff_ingest::*;\n', "")
for name in ("scopes-without-file", "scopes-unknown-file", "index-file", "index-file-without-path", "diff-ingest", "diff-ingest-without-patch"):
    patch.cut(C + "🧪️tests/🧫️fixtures/🌐️http-route-contract/🌐️requests.json", rf'^    \{{ "name": "{name}",[^\n]*\n')
patch.edit(C + "README.md", "The CLI sends unified diffs or file snapshots; the coordinator parses them, reindexes affected files, updates claims, and emits conflict warnings and precommit blockers.\n", "")
patch.edit(C + "README.md", "ticket lifecycle commands, diff ingestion, indexing, event ingestion", "ticket lifecycle commands, event ingestion")
patch.cut(C + "🧪️tests/🧫️fixtures/🌐️http-route-contract/🌐️requests.json", r'^    \{ "name": "ticket-claims",[^\n]*\n')
for name, pattern in (
    ("🧾️projection-records/🦀️.rs", r"^pub\(super\) const EVENT_CLAIM_RECORDED[^\n]*\n"),
):
    patch.cut(C + name, pattern)

for name, old in (
    ("🌐️http-route-contract/🦀️.rs", "    differing: Vec<String>,\n"),
):
    patch.edit(C + "🧪️tests/" + name, old, "")
rust = C + "🧪️tests/🌐️http-route-contract/🦀️.rs"
patch.cut(rust, r"        differing: parsed\.get[^\n]*\n")
patch.cut(rust, r'                if entries\.contains_key\("github_issue"\) && differing\.contains\(key\) \{\n                    continue;\n                \}\n')
for old, new in (
    ("fn normalize_body(raw: &str, volatile: &[String], differing: &[String]) -> Json {", "fn normalize_body(raw: &str, volatile: &[String]) -> Json {"),
    ("json_of(&scrub(&value, volatile, differing))", "json_of(&scrub(&value, volatile))"),
    ("fn scrub(value: &SerdeJson, volatile: &[String], differing: &[String]) -> SerdeJson {", "fn scrub(value: &SerdeJson, volatile: &[String]) -> SerdeJson {"),
    ("scrub(item, volatile, differing));", "scrub(item, volatile));"),
    (".map(|item| scrub(item, volatile, differing)).collect()", ".map(|item| scrub(item, volatile)).collect()"),
    ("normalize_body(&body, &fixture.volatile, &fixture.differing)", "normalize_body(&body, &fixture.volatile)"),
):
    patch.edit(rust, old, new)
patch.cut(C + "🧪️tests/🧫️fixtures/🌐️http-route-contract/🌐️requests.json", r'^  "differingTicketKeys"[^\n]*\n')

for name, pattern in (
    ("🧠️projection/🦀️.rs", r"            EVENT_WARNINGS_RECORDED => \{.*?(?=            EVENT_CONTRIBUTOR_RECORDED)"),
    ("🧠️projection/🦀️.rs", r"    pub warnings: [^\n]*\n"),
    ("🔭️repository-projections/🦀️.rs", r"    /// ⚠️ Every warning, optionally filtered.*?(?=    /// 🔷️ Breaches)"),
    ("🧾️projection-records/🦀️.rs", r"^pub\(super\) const EVENT_WARNINGS_RECORDED[^\n]*\n"),
):
    patch.cut(C + name, pattern)
patch.edit(C + "📡️event-routes/🦀️.rs", "self.repository.project_warnings(&ticket).iter().chain(&refused).map(Warning::to_value)", "refused.iter().map(Warning::to_value)")

shapes = C + "🧾️projection-records/🦀️.rs"
patch.cut(shapes, r"(?:^///[^\n]*\n)+(?:^#\[[^\n]*\n)*^pub struct Scope \{.*?^\}\n\n(?:^impl Scope \{.*?^\}\n\n)")
patch.edit(C + "README.md", "read-only queries for warnings, breachs and scopes", "read-only queries for warnings and breachs")

patch.files("coordinator")
patch.finish()
