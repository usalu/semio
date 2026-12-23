//! 🧪️ The outbox against its language-agnostic fixture: exact bytes (also derived by `🐍️.py`), a cut at every byte, damage, bounds, several holders and SQLite as an independent model.

use super::*;
use rusqlite::{params, Connection};
use semio_os_spr::{ActorId, ArtifactDiff, ArtifactId, CausalPayload, HybridLogicalTimestamp, InverseMutation, MutationId, SchemaId, TransactionRef};
use serde_json::Value;
use std::sync::atomic::{AtomicUsize, Ordering};

static FIXTURE: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("outbox fixture"));

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len()).step_by(2).map(|at| u8::from_str_radix(&text[at..at + 2], 16).unwrap()).collect()
}

fn texts(value: &Value) -> Vec<String> {
    value.as_array().map_or_else(Vec::new, |values| values.iter().map(|value| value.as_str().unwrap().to_owned()).collect())
}

fn envelope(name: &str) -> MutationEnvelope {
    let row = &FIXTURE["envelopes"][name];
    let text = |field: &str| row[field].as_str().unwrap().to_owned();
    let payload = |field: &str| CausalPayload::try_from_slice(&unhex(row[field].as_str().unwrap())).unwrap();
    let clock = |at: usize| row["timestamp"][at].as_u64().unwrap();
    MutationEnvelope {
        mutation_id: MutationId(text("mutationId")),
        document_id: ArtifactId(text("documentId")),
        actor: ActorId(text("actor").into()),
        dependencies: texts(&row["dependencies"]).into_iter().map(MutationId).collect(),
        observed: row["observed"].as_str().map(|id| MutationId(id.to_owned())),
        target: texts(&row["target"]),
        diff: ArtifactDiff { schema: SchemaId(text("schema")), payload: payload("diffHex") },
        inverse: InverseMutation { schema: SchemaId(text("schema")), payload: payload("inverseHex") },
        timestamp: HybridLogicalTimestamp { actor: clock(0), physical_ms: clock(1), logical: clock(2) },
        transaction: row["transaction"]["id"].as_str().map(|id| TransactionRef { id: id.to_owned(), tool: row["transaction"]["tool"].as_str().unwrap().to_owned() }),
        verb: row["verb"].as_str().map(str::to_owned),
        line: row["line"].as_str().map(str::to_owned),
    }
}

fn steps() -> &'static [Value] {
    FIXTURE["steps"].as_array().unwrap()
}

fn scope() -> OutboxScope {
    OutboxScope { space_id: FIXTURE["scope"]["spaceId"].as_str().unwrap().into(), document_id: FIXTURE["scope"]["documentId"].as_str().unwrap().into() }
}

fn scratch(name: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let directory = base.join(format!("hub-outbox-{}-{}-{name}", std::process::id(), COUNTER.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(&directory).unwrap();
    directory
}

fn open(directory: &Path) -> HubOutbox {
    HubOutbox::open(directory, &scope(), OutboxLimits::default(), &Control::NONE).unwrap()
}

fn apply(outbox: &HubOutbox, step: &Value) {
    if step.get("hold").is_some() {
        let group: Vec<MutationEnvelope> = texts(&step["hold"]).iter().map(|name| envelope(name)).collect();
        outbox.hold(&group, &Control::NONE).unwrap();
    } else if step.get("release").is_some() {
        let ids = texts(&step["release"]);
        outbox.release(ids.iter().map(String::as_str), &Control::NONE).unwrap();
    } else {
        outbox.discard(&Control::NONE).unwrap();
    }
}

fn ids(outbox: &HubOutbox) -> Vec<String> {
    outbox.pending(&Control::NONE).unwrap().into_iter().map(|envelope| envelope.mutation_id.0).collect()
}

fn recorded() -> (Vec<u8>, Vec<(usize, Vec<String>)>) {
    let mut bytes = unhex(FIXTURE["headerHex"].as_str().unwrap());
    bytes.extend(unhex(FIXTURE["openFrameHex"].as_str().unwrap()));
    let mut boundaries = vec![(bytes.len(), Vec::new())];
    for step in steps() {
        bytes.extend(unhex(step["frameHex"].as_str().unwrap()));
        boundaries.push((bytes.len(), texts(&step["pending"])));
    }
    (bytes, boundaries)
}

#[test]
fn the_written_bytes_and_the_pending_mutations_match_the_independent_oracle() {
    let directory = scratch("bytes");
    let outbox = open(&directory);
    assert_eq!(outbox.path().file_name().unwrap().to_str(), FIXTURE["fileName"].as_str());
    let (bytes, boundaries) = recorded();
    for (step, (end, pending)) in steps().iter().zip(&boundaries[1..]) {
        apply(&outbox, step);
        assert_eq!(std::fs::read(outbox.path()).unwrap(), bytes[..*end], "{step}");
        assert_eq!(&ids(&outbox), pending, "{step}");
    }
    apply(&outbox, &steps()[1]);
    assert_eq!(open(&directory).pending(&Control::NONE).unwrap(), vec![envelope("groupOne"), envelope("groupTwo")]);
}

#[test]
fn a_cut_at_every_byte_recovers_the_last_whole_frame_and_stays_writable() {
    let (bytes, boundaries) = recorded();
    let directory = scratch("cuts");
    let path = directory.join(scope().file_name());
    for cut in 0..=bytes.len() {
        std::fs::write(&path, &bytes[..cut]).unwrap();
        let mut expected = boundaries.iter().rev().find(|(end, _)| *end <= cut).map(|(_, pending)| pending.clone()).unwrap_or_default();
        let outbox = open(&directory);
        assert_eq!(ids(&outbox), expected, "cut at byte {cut}");
        let mut probe = envelope("last");
        probe.mutation_id = MutationId("probe#0".into());
        outbox.hold(std::slice::from_ref(&probe), &Control::NONE).unwrap();
        expected.push("probe#0".into());
        drop(outbox);
        assert_eq!(ids(&open(&directory)), expected, "written again after a cut at byte {cut}");
    }
}

#[test]
fn damage_in_the_last_frame_drops_it_and_damage_before_it_is_reported_and_set_aside() {
    let (bytes, boundaries) = recorded();
    let directory = scratch("damage");
    let path = directory.join(scope().file_name());
    let two_frames = &bytes[..boundaries[2].0];
    let mut last = two_frames.to_vec();
    *last.last_mut().unwrap() ^= 1;
    std::fs::write(&path, &last).unwrap();
    assert_eq!(ids(&open(&directory)), boundaries[1].1);
    let mut earlier = two_frames.to_vec();
    earlier[boundaries[1].0 - 1] ^= 1;
    std::fs::write(&path, &earlier).unwrap();
    assert!(matches!(HubOutbox::open(&directory, &scope(), OutboxLimits::default(), &Control::NONE), Err(OutboxError::Log(LogError::Corrupt(_)))));
    let aside = HubOutbox::set_aside(&directory, &scope()).unwrap();
    assert_eq!(std::fs::read(aside).unwrap(), earlier);
    assert!(ids(&open(&directory)).is_empty());
}

#[test]
fn a_group_over_a_bound_is_refused_whole_and_the_refusal_speaks_both_languages() {
    let directory = scratch("bounds");
    let limits = OutboxLimits { operations: 2, ..OutboxLimits::default() };
    let outbox = HubOutbox::open(&directory, &scope(), limits, &Control::NONE).unwrap();
    assert_eq!(outbox.hold(&[envelope("first")], &Control::NONE).unwrap(), 1);
    let refused = outbox.hold(&[envelope("groupOne"), envelope("groupTwo")], &Control::NONE).unwrap_err();
    let held = outbox.usage(&Control::NONE).unwrap();
    assert_eq!(refused, OutboxError::Full(held));
    assert_eq!(ids(&outbox), ["edit-a#0"]);
    assert_ne!(refused.message(Language::En), refused.message(Language::De));
    assert_eq!(outbox.hold(&[envelope("first")], &Control::NONE).unwrap(), 0, "a repeated hold at the bound is no refusal");
    let mut unreadable = envelope("last");
    unreadable.mutation_id = MutationId("x".repeat(257));
    assert!(matches!(outbox.hold(&[unreadable], &Control::NONE), Err(OutboxError::Unreadable { .. })));
    let narrow = HubOutbox::open(&directory, &scope(), OutboxLimits { bytes: held.bytes, ..OutboxLimits::default() }, &Control::NONE).unwrap();
    assert!(matches!(narrow.hold(&[envelope("last")], &Control::NONE), Err(OutboxError::Full(_))));
}

#[test]
fn several_holders_share_one_file_and_only_one_resends() {
    let directory = scratch("holders");
    let (one, two) = (open(&directory), open(&directory));
    one.hold(&[envelope("first")], &Control::NONE).unwrap();
    two.hold(&[envelope("last")], &Control::NONE).unwrap();
    assert_eq!(ids(&one), ["edit-a#0", "edit-c#0"]);
    let claim = one.claim_replay().unwrap().expect("the first claim");
    assert!(two.claim_replay().unwrap().is_none());
    drop(claim);
    assert!(two.claim_replay().unwrap().is_some());
    assert_eq!(two.discard(&Control::NONE).unwrap(), ["edit-a#0", "edit-c#0"]);
    assert!(ids(&one).is_empty());
}

#[test]
fn a_file_of_another_document_is_refused() {
    let directory = scratch("scope");
    let outbox = open(&directory);
    let other = OutboxScope { space_id: "space-a".into(), document_id: "doc-2".into() };
    std::fs::copy(outbox.path(), directory.join(other.file_name())).unwrap();
    assert!(matches!(HubOutbox::open(&directory, &other, OutboxLimits::default(), &Control::NONE), Err(OutboxError::ForeignScope)));
}

#[test]
fn released_mutations_are_compacted_away_and_the_rest_survive() {
    let directory = scratch("compaction");
    let outbox = open(&directory);
    let group: Vec<MutationEnvelope> = (0..8)
        .map(|number| {
            let mut large = envelope("last");
            large.mutation_id = MutationId(format!("large#{number}"));
            large.diff.payload = CausalPayload::try_from_slice(&vec![number; 200_000]).unwrap();
            large
        })
        .collect();
    outbox.hold(&group, &Control::NONE).unwrap();
    outbox.release(group[..7].iter().map(|envelope| envelope.mutation_id.0.as_str()), &Control::NONE).unwrap();
    assert!(std::fs::metadata(outbox.path()).unwrap().len() < 400_000);
    assert_eq!(open(&directory).pending(&Control::NONE).unwrap(), group[7..]);
}

#[test]
fn sqlite_orders_and_keeps_the_same_mutations() {
    let outbox = open(&scratch("oracle"));
    let model = Connection::open_in_memory().unwrap();
    model.execute_batch("CREATE TABLE pending (sequence INTEGER PRIMARY KEY AUTOINCREMENT, id TEXT NOT NULL UNIQUE)").unwrap();
    for step in steps() {
        apply(&outbox, step);
        if step.get("hold").is_some() {
            for name in texts(&step["hold"]) {
                model.execute("INSERT OR IGNORE INTO pending (id) VALUES (?1)", params![envelope(&name).mutation_id.0]).unwrap();
            }
        } else if step.get("release").is_some() {
            for id in texts(&step["release"]) {
                model.execute("DELETE FROM pending WHERE id = ?1", params![id]).unwrap();
            }
        } else {
            model.execute("DELETE FROM pending", []).unwrap();
        }
        let mut statement = model.prepare("SELECT id FROM pending ORDER BY sequence").unwrap();
        let expected: Vec<String> = statement.query_map([], |row| row.get(0)).unwrap().map(Result::unwrap).collect();
        assert_eq!(ids(&outbox), expected, "{step}");
    }
}
