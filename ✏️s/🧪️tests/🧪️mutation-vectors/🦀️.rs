//! 🧫️ The committed mutation vectors of an artifact subset as one data-driven law table, shared by every artifact family.
//!
//! Source of truth is every bundle under a subset's `🧫️fixtures/🧬️mutations/<leaf>/<case>/`: the flat role files
//! `🔣️.before.json`, `🔣️.after.json`, `🔣️.mutation.json`, `🔣️.outcome.json` and `🔣️.diff.json` (no diff file means no diff; a
//! rejected vector commits none). The flat tree keeps every path short: the longest one is `<leaf>` plus 29 bytes, where the
//! nested `📸️snapshot/⬅️before/🔣️.json` tree cost 51. A bundle holds nothing else; a `🧾️wire-witness`
//! case carries the mutation only. The bundles are read at test runtime, so no fixture byte enters a compilation unit, and
//! the subset's independent Python engine replays the same bytes. Every vector lands on its committed after-snapshot under
//! exactly its committed messages: an `applied` one moves the document by exactly the committed diff, its own inverse
//! restores the before-snapshot and the inverse diffs sum to the negative diff; a `no-op` one keeps the document under the
//! committed diff; a `rejected` one is refused at error or fatal level and keeps it. Every mutation crosses the JSON wire
//! and the binary op codec unchanged, every kind is covered by an applied vector or a wire witness, and every leaf
//! descriptor declares exactly the outcome classes production dispatch reaches from its vectors.

use semio_os_kernel::{apply_diff_cold, ColdMutation, Mutation, OpBinary, SemanticMutation};
use semio_framework_value::{FromValue, ToValue};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::path::{Path, PathBuf};

//#region 📂️Bundles
const BEFORE: &str = "🔣️.before.json";
const AFTER: &str = "🔣️.after.json";
const MUTATION: &str = "🔣️.mutation.json";
const OUTCOME: &str = "🔣️.outcome.json";
const DIFF: &str = "🔣️.diff.json";
const ROLES: [&str; 5] = [BEFORE, AFTER, MUTATION, OUTCOME, DIFF];

/// 🧹️ A bundle holds only the five flat role files; a nested folder or a foreign file is a breach.
fn layout_breaches(bundle: &Path) -> Vec<String> {
    let mut foreign: Vec<String> = std::fs::read_dir(bundle).unwrap_or_else(|error| panic!("bundle {} is readable: {error}", bundle.display())).map(|entry| entry.expect("bundle entry").file_name().to_string_lossy().into_owned()).filter(|name| !ROLES.contains(&name.as_str())).collect();
    foreign.sort();
    foreign.into_iter().map(|name| format!("{}: {name:?} is not a role file of the flat bundle layout", bundle.display())).collect()
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("committed vector file {} is readable: {error}", path.display()))
}

fn json(text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap_or_else(|error| panic!("committed JSON: {error}\n{text}"))
}

fn directories(path: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(path).unwrap_or_else(|error| panic!("fixture directory {} is readable: {error}", path.display())).map(|entry| entry.expect("fixture directory entry").path()).filter(|path| path.is_dir()).collect();
    found.sort();
    found
}

fn decode<T: FromValue>(path: &Path) -> T {
    semio_framework_pack_json::from_json_str(&read(path), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_else(|error| panic!("{} decodes: {error}", path.display()))
}
//#endregion 📂️Bundles

//#region ⚖️Laws
/// 🏷️ Production dispatch's `<Level>:<code>` spelling of a committed outcome's messages.
fn committed_messages(outcome: &serde_json::Value) -> Vec<String> {
    let spelled = |message: &serde_json::Value| {
        let level = message["level"].as_str().unwrap_or_default();
        format!("{}{}:{}", level.get(..1).unwrap_or_default().to_uppercase(), level.get(1..).unwrap_or_default(), message["code"].as_str().unwrap_or_default())
    };
    outcome["messages"].as_array().map(|messages| messages.iter().map(spelled).collect()).unwrap_or_default()
}

fn refused(messages: &[String]) -> bool {
    messages.iter().any(|message| message.starts_with("Error:") || message.starts_with("Fatal:"))
}

/// 🌉️ One mutation through the central applier: the next snapshot and the raised `<Level>:<code>` messages.
fn apply<S: Clone, M>(base: &S, mutation: &M) -> Result<(S, Vec<String>), String>
where
    M: Mutation<S> + ColdMutation<S>,
{
    let (diff, messages) = mutation.diff(base).into_parts();
    let messages = messages.iter().map(|message| format!("{:?}:{}", message.level, message.code.0)).collect();
    let applied = apply_diff_cold(&diff, base);
    <M::ReferenceDiff as semio_os_kernel::MutationDiff<S>>::retire_cold(diff);
    Ok((applied.map_err(|error| format!("{error:?}"))?, messages))
}

/// 🎯️ The mutation addressing a target no document holds, or `None` when its payload addresses nothing.
fn stray<S, M: Mutation<S>>(mutation: &M) -> Option<M> {
    let mut payload = serde_json::Value::from(mutation.payload_value());
    let mut addressed = false;
    for (name, value) in payload.as_object_mut()? {
        if (name == "index" || name.ends_with("Index")) && value.is_u64() {
            *value = serde_json::Value::from(u64::from(u32::MAX));
            addressed = true;
        } else if (name == "id" || name.ends_with("Id")) && value.is_string() {
            *value = serde_json::Value::from("∅");
            addressed = true;
        }
    }
    addressed.then(|| mutation.with_payload_value(semio_framework_value::DslValue::from(&payload)).ok()).flatten()
}

/// 🧾️ The committed mutation JSON is the canonical wire of the decoded operation.
fn wire_breaches<M: FromValue + ToValue>(bundle: &Path) -> Vec<String> {
    let text = read(&bundle.join(MUTATION));
    let committed = json(&text);
    match M::from_value(committed.clone().into()) {
        Ok(operation) if serde_json::Value::from(operation.to_value()) == committed => Vec::new(),
        Ok(_) => vec![format!("{}: the committed mutation is not the canonical Rust wire", bundle.display())],
        Err(error) => vec![format!("{}: the committed mutation does not decode: {error}", bundle.display())],
    }
}

/// 💾️ The committed mutation crosses the binary op codec unchanged.
fn binary_breaches<M: OpBinary + PartialEq + Debug>(bundle: &Path, mutation: &M) -> Vec<String> {
    let bytes = match mutation.encode_op() {
        Ok(bytes) => bytes,
        Err(error) => return vec![format!("{}: the binary op encoding failed: {error}", bundle.display())],
    };
    match M::decode_op(&bytes) {
        Ok(decoded) if &decoded == mutation => Vec::new(),
        Ok(decoded) => vec![format!("{}: the binary op decodes to {decoded:?}", bundle.display())],
        Err(error) => vec![format!("{}: the binary op does not decode: {error}", bundle.display())],
    }
}

/// 🔢️ The installed encoded wire writes exactly the authored `encode_op` bytes of the committed mutation, and its funded frame returns on close.
fn wire_binary_breaches<M: OpBinary + Sync>(bundle: &Path, mutation: &M) -> Vec<String> {
    let name = bundle.display();
    let Ok(expected) = mutation.encode_op() else { return Vec::new() };
    let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 8 };
    let mut cursor = semio_os_kernel::os_store::ArtifactPreparedOperationCursor::default();
    let (mut written, mut retained, mut released) = (Vec::new(), 0, 0);
    for _ in 0..expected.len() + 16 {
        let mut chunk = [0u8; 64];
        let Some(source) = semio_os_kernel::os_store::encoded_operation_source(mutation) else { return vec![format!("{name}: the encoded wire has no source for the committed mutation")] };
        match semio_framework_value::testing::fx(grant, |effect| cursor.advance(source, &mut chunk, effect)) {
            Ok(step) => {
                written.extend_from_slice(&chunk[..step.written_bytes]);
                retained += step.retained_capacity_bytes;
                if step.complete {
                    break;
                }
            }
            Err(error) => return vec![format!("{name}: the encoded wire refused its source: {:?}", error.reason)],
        }
    }
    match semio_framework_value::testing::fx(grant, |effect| cursor.close(effect)) {
        Ok(step) if step.complete => released += step.released_bytes,
        _ => return vec![format!("{name}: the encoded wire did not close")],
    }
    let mut breaches = Vec::new();
    if written != expected {
        breaches.push(format!("{name}: the installed wire writes {written:?}, the authored binary op is {expected:?}"));
    }
    if retained != released {
        breaches.push(format!("{name}: the encoded wire retained {retained} capacity bytes and released {released}"));
    }
    breaches
}

/// 🔁️ The committed diff alone, never the produced one, turns the committed before-snapshot into the committed after-snapshot, and its inverse turns the after-snapshot back.
fn committed_diff_breaches<S, M>(name: &str, committed: &M::ReferenceDiff, before: &S, after: &S) -> Vec<String>
where
    S: Clone + PartialEq,
    M: ColdMutation<S>,
    M::ReferenceDiff: semio_os_kernel::ColdDiffAlgebra<S>,
{
    use semio_os_kernel::ColdDiffAlgebra;
    let mut breaches = Vec::new();
    if apply_diff_cold(committed, before).ok().as_ref() != Some(after) {
        breaches.push(format!("{name}: the committed diff does not turn the committed before-snapshot into the committed after-snapshot"));
    }
    let inverse = committed.inverse(before);
    if apply_diff_cold(&inverse, after).ok().as_ref() != Some(before) {
        breaches.push(format!("{name}: the inverse of the committed diff does not turn the committed after-snapshot into the committed before-snapshot"));
    }
    breaches
}

/// 🔑️ Every object key of a JSON text in document order, the order the schema and the TypeScript twin fix for the wire.
fn key_order(text: &str) -> Vec<String> {
    let (mut keys, mut chars) = (Vec::new(), text.chars().peekable());
    while let Some(character) = chars.next() {
        if character != '"' {
            continue;
        }
        let mut token = String::new();
        while let Some(next) = chars.next() {
            match next {
                '\\' => {
                    token.push(next);
                    token.extend(chars.next());
                }
                '"' => break,
                other => token.push(other),
            }
        }
        while chars.next_if(|next| next.is_whitespace()).is_some() {}
        if chars.peek() == Some(&':') {
            keys.push(token);
        }
    }
    keys
}

/// 🖨️ When `SEMIO_MUTATION_VECTORS_PRODUCED_DIR` is set, a diff that differs from its committed twin in content or key order lands there as `<leaf>__<case>.json`, the input of the vector regeneration.
fn record_produced(bundle: &Path, produced: &str) {
    let Ok(dir) = std::env::var("SEMIO_MUTATION_VECTORS_PRODUCED_DIR") else { return };
    let part = |path: Option<&Path>| path.and_then(Path::file_name).map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    std::fs::write(Path::new(&dir).join(format!("{}__{}.json", part(bundle.parent()), part(Some(bundle)))), produced).unwrap_or_else(|error| panic!("produced diff directory {dir} is writable: {error}"));
}

/// ⚖️ One bundle's breaches and the outcome classes it shows production dispatch reaching.
fn vector_breaches<S, M>(bundle: &Path, mutation: &M, reached: &mut BTreeSet<String>) -> Vec<String>
where
    S: Clone + PartialEq + Debug + FromValue,
    M: Mutation<S> + ColdMutation<S>,
    M::ReferenceDiff: ToValue + semio_os_kernel::ColdDiffAlgebra<S> + FromValue,
{
    let name = bundle.display();
    let step = |document: &S, operation: &M| apply(document, operation).unwrap_or_else(|error| panic!("{name}: {error}"));
    let before: S = decode(&bundle.join(BEFORE));
    let after: S = decode(&bundle.join(AFTER));
    let outcome = json(&read(&bundle.join(OUTCOME)));
    let status = outcome["status"].as_str().unwrap_or_default().to_string();
    let (applied, messages) = step(&before, mutation);
    let mut breaches = Vec::new();
    if applied != after {
        breaches.push(format!("{name}: the applied document is not the committed after-snapshot"));
    }
    if messages != committed_messages(&outcome) {
        breaches.push(format!("{name}: production dispatch raises {messages:?}, the committed outcome {:?}", committed_messages(&outcome)));
    }
    if (status == "applied") == (applied == before) || refused(&messages) != (status == "rejected") {
        breaches.push(format!("{name}: a {status:?} vector must move the document exactly when applied and be refused exactly when rejected"));
    }
    let diff = bundle.join(DIFF);
    if diff.is_file() {
        breaches.extend(committed_diff_breaches::<S, M>(&name.to_string(), &decode::<M::ReferenceDiff>(&diff), &before, &after));
        let raised = mutation.diff(&before);
        let produced = semio_framework_pack_json::to_json_string(raised.diff());
        let committed = read(&diff);
        let matches = json(&produced) == json(&committed);
        let (owned, _) = raised.into_parts();
        <M::ReferenceDiff as semio_os_kernel::MutationDiff<S>>::retire_cold(owned);
        if !matches {
            record_produced(bundle, &produced);
            breaches.push(format!("{name}: the produced diff is not the committed diff"));
        } else if key_order(&produced) != key_order(&committed) {
            record_produced(bundle, &produced);
            breaches.push(format!("{name}: the produced diff writes its keys in another order than the committed diff, whose order the TypeScript twin holds to the schema order"));
        }
    } else if status != "rejected" {
        breaches.push(format!("{name}: a {status:?} vector commits no diff"));
    }
    if status == "applied" {
        let steps = mutation.inverse(&before).unwrap_or_else(|error| panic!("{name}: valid retained mutation inverse fixture: {error}"));
        let restored = steps.iter().rev().fold(applied, |document, operation| step(&document, operation).0);
        if steps.is_empty() || restored != before {
            breaches.push(format!("{name}: the mutation's own inverse ({} step(s)) does not restore the before-snapshot", steps.len()));
        }
    }
    let again = step(&after, mutation).1;
    if again.iter().any(|message| message == "Warning:mutation.no-op") {
        reached.insert("no-op".to_string());
    }
    if refused(&again) || stray::<S, M>(mutation).is_some_and(|target| refused(&step(&before, &target).1)) {
        reached.insert("rejected".to_string());
    }
    reached.insert(status);
    breaches
}
//#endregion ⚖️Laws

//#region 🧫️Table
/// 🧫️ Replays every committed bundle below `root` (a subset's `🧫️fixtures/🧬️mutations`) and asserts the law table;
/// `prepare` installs whatever process state the artifact's documents decode against (catalogs, registries).
pub async fn assert_committed_vectors<S, M>(root: &Path, prepare: fn())
where
    S: Clone + PartialEq + Debug + FromValue,
    M: Mutation<S> + ColdMutation<S> + SemanticMutation<S> + OpBinary + Sync + PartialEq + Debug + FromValue + ToValue,
    M::ReferenceDiff: ToValue + semio_os_kernel::ColdDiffAlgebra<S>,
{
    prepare();
    assert!(root.is_dir(), "the fixture mirror {} must exist", root.display());
    let (mut covered, mut breaches, mut classes) = (BTreeSet::new(), Vec::new(), BTreeMap::new());
    let mut applied_vectors = Vec::new();
    for bundle in directories(root).iter().flat_map(|leaf| directories(leaf)) {
        breaches.extend(layout_breaches(&bundle));
        breaches.extend(wire_breaches::<M>(&bundle));
        let mutation: M = decode(&bundle.join(MUTATION));
        let descriptor = mutation.descriptor();
        breaches.extend(binary_breaches(&bundle, &mutation));
        breaches.extend(wire_binary_breaches(&bundle, &mutation));
        if bundle.ends_with("🧾️wire-witness") {
            covered.insert(descriptor.semantic_kind);
            continue;
        }
        let declared: BTreeSet<String> = descriptor.outcome_classes.iter().map(|class| class.as_str().to_string()).collect();
        let (canonical, reached, _) = classes.entry(descriptor.semantic_kind).or_insert_with(|| (false, BTreeSet::new(), declared));
        let found = vector_breaches::<S, M>(&bundle, &mutation, reached);
        let applied = json(&read(&bundle.join(OUTCOME)))["status"] == "applied";
        if found.is_empty() && applied {
            covered.insert(descriptor.semantic_kind);
            applied_vectors.push(bundle.clone());
        }
        *canonical |= applied;
        breaches.extend(found);
    }
    for (kind, (canonical, reached, declared)) in &classes {
        if (*canonical && reached != declared) || !reached.is_subset(declared) {
            breaches.push(format!("{kind}: the descriptor declares {declared:?}, production dispatch reaches {reached:?} from the committed vectors"));
        }
    }
    assert!(breaches.is_empty(), "{}", breaches.join("\n"));
    let missing: Vec<&str> = <M as SemanticMutation<S>>::kinds().iter().map(|descriptor| descriptor.kind).filter(|kind| !covered.contains(kind)).collect();
    assert!(missing.is_empty(), "kinds without a committed applied vector or wire witness: {missing:?}");
    for bundle in applied_vectors {
        let mutation: M = decode(&bundle.join(MUTATION));
        let before: S = decode(&bundle.join(BEFORE));
        semio_os_kernel::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &before).await;
    }
}
//#endregion 🧫️Table

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bundle_holds_only_the_flat_role_files() {
        let bundle = std::env::temp_dir().join(format!("semio-mutation-vectors-{}", std::process::id()));
        std::fs::create_dir_all(bundle.join("📸️snapshot")).expect("nested folder");
        std::fs::write(bundle.join(BEFORE), "{}").expect("role file");
        let breaches = layout_breaches(&bundle);
        std::fs::remove_dir_all(&bundle).expect("clean up");
        assert_eq!(breaches.len(), 1);
        assert!(breaches[0].contains("📸️snapshot"));
    }

    #[test]
    fn the_role_files_are_distinct_json_files_of_the_five_roles() {
        let distinct: BTreeSet<&str> = ROLES.iter().copied().collect();
        assert_eq!(distinct.len(), 5);
        assert!(ROLES.iter().all(|name| name.starts_with("🔣️.") && name.ends_with(".json")));
    }

    #[test]
    fn the_key_order_reads_every_object_key_and_no_string_value() {
        assert_eq!(key_order("{\"b\": 1, \"a\": {\"c\": \"v\", \"d\" : [\"x\"]}}"), ["b", "a", "c", "d"]);
        assert_ne!(key_order("{\"a\":1,\"b\":2}"), key_order("{\"b\":2,\"a\":1}"));
        assert_eq!(key_order("{\"k\\\"q\":0}"), ["k\\\"q"]);
    }
}

#[path="🔮️catalogue/🦀️.rs"]
mod catalogue;
pub use catalogue::*;
