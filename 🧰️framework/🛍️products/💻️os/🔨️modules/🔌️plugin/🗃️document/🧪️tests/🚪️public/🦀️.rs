//! 🚪️ Document archive and store replacement laws over the public media API.

#[path = "../../🗄️document-archive-load/🧪️tests/⏳️stall-wait/🦀️.rs"]
mod stall_wait_laws;

#[path = "../../🧾️store-replacement-vocabulary/🧪️tests/🪜️stages/🦀️.rs"]
mod stage_laws;

#[path = "../../🧾️store-replacement-vocabulary/🧪️tests/🚫️refusal-load-fault/🦀️.rs"]
mod refusal_load_fault_laws;

#[path = "🔀️intent.rs"]
mod intent_laws;

#[path = "🪪️missing-pages.rs"]
mod missing_pages_laws;

#[path = "archive-retirement-cause.rs"]
mod archive_retirement_cause_laws;

#[path = "head-refusal.rs"]
mod head_refusal_laws;

#[test]
fn media_commit_requires_full_document_and_window_identity() {
    use semio_plugin_decl_app::media_contract::WindowConfigAuthorityIdentity;
    use semio_plugin_document_media::media_export::{MediaExportCommitWitness, MediaExportWindowStamp};
    let authority = WindowConfigAuthorityIdentity::issue().unwrap();
    let stamp = MediaExportWindowStamp { kind: "view", generation: 7, revision: [2; 32], authority };
    let scoped = MediaExportCommitWitness { revision: [1; 32], generation: 3, window: Some(stamp) };
    let unscoped = MediaExportCommitWitness { window: None, ..scoped };
    let other_authority = WindowConfigAuthorityIdentity::issue().unwrap();
    let cases: serde_json::Value = serde_json::from_str(include_str!("media-commit.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let id = row["case"].as_str().unwrap();
        let result = match id {
            "unscoped" => unscoped.matches([1; 32], 3, None, None),
            "same-window" => scoped.matches([1; 32], 3, Some("window"), Some(("window", stamp))),
            "document-revision" => scoped.matches([9; 32], 3, Some("window"), Some(("window", stamp))),
            "document-generation" => scoped.matches([1; 32], 4, Some("window"), Some(("window", stamp))),
            "window-id" => scoped.matches([1; 32], 3, Some("window"), Some(("other", stamp))),
            "window-kind" => scoped.matches([1; 32], 3, Some("window"), Some(("window", MediaExportWindowStamp { kind: "other", ..stamp }))),
            "window-generation" => scoped.matches([1; 32], 3, Some("window"), Some(("window", MediaExportWindowStamp { generation: 8, ..stamp }))),
            "window-revision" => scoped.matches([1; 32], 3, Some("window"), Some(("window", MediaExportWindowStamp { revision: [9; 32], ..stamp }))),
            "window-authority" => scoped.matches([1; 32], 3, Some("window"), Some(("window", MediaExportWindowStamp { authority: other_authority, ..stamp }))),
            "missing-window" => scoped.matches([1; 32], 3, Some("window"), None),
            "unexpected-window" => unscoped.matches([1; 32], 3, None, Some(("window", stamp))),
            "missing-address" => scoped.matches([1; 32], 3, None, None),
            _ => panic!("unknown case {id}"),
        };
        assert_eq!(result, row["expected"].as_bool().unwrap(), "{id}");
    }
}

#[test]
fn media_download_completion_retains_cancelled_or_unacknowledged_output() {
    use semio_plugin_document_media::media_export::MediaDownloadCompletion as State;
    let cases: serde_json::Value = serde_json::from_str(include_str!("media-download.json")).unwrap();
    let state = |name: &str| match name {
        "idle" => State::Idle,
        "pending" => State::Pending,
        "cancelled" => State::Cancelled,
        _ => panic!("unknown completion state"),
    };
    for row in cases.as_array().unwrap() {
        let mut current = state(row["state"].as_str().unwrap());
        assert_eq!(current.cancel_pending(row["exactHandle"].as_bool().unwrap()), row["cancelled"].as_bool().unwrap());
        assert!(current == state(row["next"].as_str().unwrap()));
        assert_eq!(current.awaits_original_poll(), row["wait"].as_bool().unwrap());
        assert_eq!(current.refuses_publication(row["posted"].as_bool().unwrap(), row["exactRecipient"].as_bool().unwrap()), row["refuse"].as_bool().unwrap());
    }
}
