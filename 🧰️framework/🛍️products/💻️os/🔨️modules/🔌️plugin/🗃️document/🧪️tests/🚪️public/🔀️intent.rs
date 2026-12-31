//! 🔀️ Archive restore, merge, and copy retain distinct intent and identity.

use semio_plugin_document_media::{ArchiveCopyRoot, ArchiveLoadIntent};

#[test]
fn merge_flag_selects_only_restore_or_merge() {
    assert_eq!(ArchiveLoadIntent::from_merge(false), ArchiveLoadIntent::Restore);
    assert_eq!(ArchiveLoadIntent::from_merge(true), ArchiveLoadIntent::Merge);
    assert_ne!(ArchiveLoadIntent::Copy, ArchiveLoadIntent::from_merge(false));
    assert_ne!(ArchiveLoadIntent::Copy, ArchiveLoadIntent::from_merge(true));
}

#[test]
fn archive_copy_only_remaps_the_selected_root_to_a_fresh_identity() {
    assert!(ArchiveCopyRoot::new("", "copy", 9, 2).is_none());
    assert!(ArchiveCopyRoot::new("source", "", 9, 2).is_none());
    assert!(ArchiveCopyRoot::new("source", "source", 9, 2).is_none());

    let mut pending = ArchiveCopyRoot::capture("copy", 9, 2).expect("target witness");
    assert_eq!(pending.destination_for(""), None);
    assert_eq!(pending.destination_for("source"), None);
    assert!(!pending.can_bind_source("copy"));
    assert!(!pending.bind_source("copy"));
    assert!(pending.can_bind_source("source"));
    assert!(pending.bind_source("source"));
    assert!(!pending.can_bind_source("other"));
    assert!(!pending.bind_source("other"));
    assert_eq!(pending.destination_for("source"), Some("copy"));

    let root = ArchiveCopyRoot::new("source", "copy", 9, 2).expect("fresh root identity");
    assert_eq!(root.destination_for("source"), Some("copy"));
    assert_eq!(root.destination_for("source/child"), None);
    assert_eq!(root.destination_for("copy"), None);
    assert!(root.matches_destination("copy", 9, 2));
    assert!(!root.matches_destination("copy", 8, 2));
    assert!(!root.matches_destination("source", 9, 2));
    assert!(!root.matches_destination("copy", 9, 3));
    let rows: serde_json::Value = serde_json::from_str(include_str!("copy-incarnation.json")).unwrap();
    let witness = ArchiveCopyRoot::new("source", "target", 7, 2).unwrap();
    for row in rows.as_array().unwrap() {
        assert_eq!(witness.matches_destination(row["id"].as_str().unwrap(), row["generation"].as_u64().unwrap(), row["incarnation"].as_u64().unwrap()), row["allowed"].as_bool().unwrap());
    }
}

#[test]
fn paged_history_checks_the_declared_source_before_hydration() {
    use semio_plugin_document_media::PagedArchiveParent;
    use semio_os_kernel::channel::archive_ingress::{DocumentArchiveParentPages, FolderDocumentIdentity};
    let rows: serde_json::Value = serde_json::from_str(include_str!("folder-history.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let text = |name| row[name].as_str().unwrap();
        let pages = DocumentArchiveParentPages::default();
        let parent = if text("backing") == "command" {
            PagedArchiveParent::<()>::from_command(pages)
        } else {
            PagedArchiveParent::<()>::new(pages, FolderDocumentIdentity::from_label(text("label"), (1, 2)))
        };
        assert_eq!(parent.history_matches(text("history"), text("schema"), text("expectedSchema")), row["allowed"].as_bool().unwrap());
    }
}
