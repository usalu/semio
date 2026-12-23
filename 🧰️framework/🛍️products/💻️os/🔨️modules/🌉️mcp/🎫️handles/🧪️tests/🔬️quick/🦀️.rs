//! 🧱️ Handles_quick of the foundation crate: Gateway vocabulary: errors, handles, audit lane, reports, local session files and delegated credentials.

use crate::errors::{GatewayError, GatewayErrorCode};
use crate::handles::{Attachment, HANDLE_CAPACITY, HandleKind, HandleTable, IDEMPOTENCY_CAPACITY, IdempotencyStore, SessionHandle, request_fingerprint};

fn session(id: &str) -> SessionHandle {
    SessionHandle::new(id.to_string())
}

//#region 🔖️MintResolve

#[test]
fn mint_then_resolve_by_the_owning_session_succeeds() {
    let table = HandleTable::new();
    let owner = session("sess_a");
    let id = table.mint(HandleKind::Prepared, owner.clone(), Attachment::Capability { capability_id: "cad.viewport.translateSelection".into() }, serde_json::json!({"dx": 1.0}), 1_000);
    assert!(id.starts_with("prep_"));
    let record = table.resolve(&id, &owner, 1_500).unwrap();
    assert_eq!(record.kind, HandleKind::Prepared);
    assert_eq!(record.payload["dx"], 1.0);
}

#[test]
fn every_kind_mints_with_its_frozen_prefix() {
    let table = HandleTable::new();
    let owner = session("sess_a");
    let expectations = [(HandleKind::Session, "sess_"), (HandleKind::Prepared, "prep_"), (HandleKind::Transaction, "txn_"), (HandleKind::Undo, "undo_"), (HandleKind::Job, "job_"), (HandleKind::Approval, "appr_"), (HandleKind::Continuation, "cont_")];
    for (kind, prefix) in expectations {
        let id = table.mint(kind, owner.clone(), Attachment::None, serde_json::Value::Null, 0);
        assert!(id.starts_with(prefix), "{kind:?} minted `{id}`, expected prefix `{prefix}`");
    }
}

//#endregion 🔖️MintResolve

//#region 🔖️AuthorizationSecurity

/// 🔐️ THE security property: possession of the handle string is not enough — a session that never
/// minted/owns it must be refused even though the handle is real and unexpired.
#[test]
fn cross_session_resolve_is_permission_denied_not_a_leak() {
    let table = HandleTable::new();
    let owner = session("sess_owner");
    let thief = session("sess_thief");
    let id = table.mint(HandleKind::Transaction, owner, Attachment::None, serde_json::Value::Null, 0);
    let error = table.resolve(&id, &thief, 100).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::PermissionDenied);
}

#[test]
fn resolving_an_unknown_handle_is_not_found() {
    let table = HandleTable::new();
    let error = table.resolve("prep_does_not_exist", &session("sess_a"), 0).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::NotFound);
}

//#endregion 🔖️AuthorizationSecurity

//#region 🔖️Expiry

#[test]
fn a_handle_past_its_ttl_is_not_found_and_removed() {
    let table = HandleTable::new();
    let owner = session("sess_a");
    let id = table.mint(HandleKind::Continuation, owner.clone(), Attachment::None, serde_json::Value::Null, 0);
    let past_expiry = HandleKind::Continuation.default_ttl_ms() + 1;
    let error = table.resolve(&id, &owner, past_expiry).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::NotFound);
    assert_eq!(table.len(), 0, "lazily-discovered expiry must remove the record");
}

/// ⏱️ Had the TTL not slid forward on the resolve above, this would now be past the original expiry
#[test]
fn session_handle_ttl_slides_forward_on_every_resolve() {
    let table = HandleTable::new();
    let owner = session("sess_a");
    let id = table.mint(HandleKind::Session, owner.clone(), Attachment::None, serde_json::Value::Null, 0);
    let almost_expired = HandleKind::Session.default_ttl_ms() - 1;
    table.resolve(&id, &owner, almost_expired).unwrap();
    let would_have_been_expired = HandleKind::Session.default_ttl_ms() + 1;
    table.resolve(&id, &owner, would_have_been_expired).unwrap();
}

#[test]
fn gc_expired_removes_only_expired_records_and_reports_the_count() {
    let table = HandleTable::new();
    let owner = session("sess_a");
    table.mint(HandleKind::Continuation, owner.clone(), Attachment::None, serde_json::Value::Null, 0);
    table.mint(HandleKind::Undo, owner, Attachment::None, serde_json::Value::Null, 0);
    let removed = table.gc_expired(HandleKind::Continuation.default_ttl_ms() + 1);
    assert_eq!(removed, 1);
    assert_eq!(table.len(), 1);
}

#[test]
fn mark_terminal_extends_a_job_handle_by_one_hour_from_now() {
    let table = HandleTable::new();
    let owner = session("sess_a");
    let id = table.mint(HandleKind::Job, owner.clone(), Attachment::None, serde_json::Value::Null, 0);
    table.mark_terminal(&id, 10_000_000).unwrap();
    let record = table.resolve(&id, &owner, 10_000_000 + HandleKind::Job.default_ttl_ms() - 1).unwrap();
    assert_eq!(record.kind, HandleKind::Job);
}

#[test]
fn mark_terminal_rejects_a_non_job_handle() {
    let table = HandleTable::new();
    let id = table.mint(HandleKind::Prepared, session("sess_a"), Attachment::None, serde_json::Value::Null, 0);
    let error = table.mark_terminal(&id, 0).unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::InputInvalid);
}

//#endregion 🔖️Expiry

//#region 🔖️Idempotency

/// 🧾️ Every step of the shared corpus: what runs, what replays and what is refused.
#[test]
fn idempotency_keys_follow_the_shared_corpus() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("🧾️idempotency.json")).unwrap();
    for case in corpus.as_array().unwrap() {
        let store = IdempotencyStore::new();
        let mut runs = 0u64;
        for step in case["steps"].as_array().unwrap() {
            let fingerprint = request_fingerprint(step["tool"].as_str().unwrap(), &step["arguments"]);
            let now_ms = step["atMs"].as_u64().unwrap();
            let outcome = store.run("agent:local", step["arguments"]["idempotencyKey"].as_str().unwrap(), &fingerprint, now_ms, &|| false, || {
                runs += 1;
                match step["fails"].as_str() {
                    None => Ok(serde_json::json!(runs)),
                    Some(code) => Err(GatewayError::new(serde_json::from_value(serde_json::json!(code)).unwrap(), "refused").with_details(step["details"].clone())),
                }
            });
            let answered = match outcome {
                Ok((value, replayed)) => serde_json::json!({ "value": value, "replayed": replayed }),
                Err(error) => serde_json::json!({ "error": error.code, "reason": error.details["reason"] }),
            };
            assert_eq!((&answered, runs), (&step["answers"], step["runs"].as_u64().unwrap()), "{} at {now_ms}", case["name"]);
        }
    }
}

#[test]
fn concurrent_calls_with_one_key_run_once_and_share_the_outcome() {
    let store = std::sync::Arc::new(IdempotencyStore::new());
    let runs = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let callers: Vec<_> = (0..8)
        .map(|_| {
            let (store, runs) = (store.clone(), runs.clone());
            std::thread::spawn(move || {
                store.run("agent:local", "key", "print", 0, &|| false, || {
                    std::thread::sleep(std::time::Duration::from_millis(100));
                    Ok(serde_json::json!(runs.fetch_add(1, std::sync::atomic::Ordering::SeqCst)))
                })
            })
        })
        .collect();
    let answers: Vec<(serde_json::Value, bool)> = callers.into_iter().map(|caller| caller.join().unwrap().unwrap()).collect();
    assert_eq!(runs.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert!(answers.iter().all(|(value, _)| *value == 0));
    assert_eq!(answers.iter().filter(|(_, replayed)| !replayed).count(), 1);
}

#[test]
fn retained_outcomes_are_bounded() {
    let store = IdempotencyStore::new();
    for index in 0..IDEMPOTENCY_CAPACITY as u64 + 5 {
        store.run("agent:local", &index.to_string(), "print", index, &|| false, || Ok(serde_json::Value::Null)).unwrap();
    }
    assert_eq!(store.len(), IDEMPOTENCY_CAPACITY);
}

#[test]
fn a_full_table_evicts_the_handle_that_expires_first_and_tells_its_owner() {
    let table = HandleTable::new();
    let owner = session("sess_a");
    let first = table.mint(HandleKind::Continuation, owner.clone(), Attachment::None, serde_json::Value::Null, 0);
    for index in 0..HANDLE_CAPACITY as u64 {
        table.mint(HandleKind::Undo, owner.clone(), Attachment::None, serde_json::Value::Null, index);
    }
    assert_eq!(table.len(), HANDLE_CAPACITY);
    assert_eq!(table.resolve(&first, &owner, 1).unwrap_err().details["reason"], "handleExpired");
    let foreign = table.resolve(&first, &session("sess_b"), 1).unwrap_err();
    let unknown = table.resolve("cont_never_minted", &session("sess_b"), 1).unwrap_err();
    assert_eq!((foreign.code, &foreign.details), (unknown.code, &unknown.details), "another session learns nothing about an evicted handle");
}

#[test]
fn minting_sweeps_expired_handles_and_their_owner_hears_expired() {
    let table = HandleTable::new();
    let owner = session("sess_a");
    let short = table.mint(HandleKind::Continuation, owner.clone(), Attachment::None, serde_json::Value::Null, 0);
    table.mint(HandleKind::Undo, owner.clone(), Attachment::None, serde_json::Value::Null, HandleKind::Continuation.default_ttl_ms());
    assert_eq!(table.len(), 1);
    assert_eq!(table.resolve(&short, &owner, 1).unwrap_err().details["reason"], "handleExpired");
}

//#endregion 🔖️Idempotency


#[test]
fn job_handle_resolution_requires_the_live_owner_and_exact_kind() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧾️job-owner.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let table = HandleTable::new();
        let owner = session("owner");
        let kind = if row["kind"] == "job" { HandleKind::Job } else { HandleKind::Prepared };
        let id = table.mint(kind, owner.clone(), Attachment::None, serde_json::json!({"jobId":"private"}), 0);
        let caller = if row["owner"] == true { owner } else { session("foreign") };
        let now = if row["expired"] == true { kind.default_ttl_ms() } else { 1 };
        let result = table.resolve_job(&id, &caller, now);
        match row["expected"].as_str().unwrap() {
            "ok" => assert_eq!(result.unwrap().payload["jobId"], "private"),
            "permission" => assert_eq!(result.unwrap_err().code, GatewayErrorCode::PermissionDenied),
            "invalid" => assert_eq!(result.unwrap_err().code, GatewayErrorCode::InputInvalid),
            "not-found" => assert_eq!(result.unwrap_err().code, GatewayErrorCode::NotFound),
            other => panic!("unknown case: {other}"),
        }
    }
    let owner = session("owner");
    let first = HandleTable::new();
    let second = HandleTable::new();
    let id = first.mint(HandleKind::Job, owner.clone(), Attachment::None, serde_json::Value::Null, 0);
    assert_eq!(second.resolve_job(&id, &owner, 1).unwrap_err().code, GatewayErrorCode::NotFound);
    assert_eq!(first.resolve_job("job_unissued", &owner, 1).unwrap_err().code, GatewayErrorCode::NotFound);
}
